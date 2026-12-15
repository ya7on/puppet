//! Resolve syntax into an object tree without interpreting geometry.
use std::collections::{HashMap, VecDeque, hash_map::Entry};

use puppet_parser::{
    Diagnostic, DiagnosticCode,
    ast::{Block, Declaration as TopLevel, Document, Item, Property, Value as Literal},
    span::{Span, Spanned},
};

use crate::{
    constants::{Constants, Number},
    diagnostics::{self, Declaration},
    hir::{Argument, ObjectTree},
    ids::InstanceId,
    parameter::Requirement,
    registry::{ClassRegistry, ResolvedClass},
    symbols::{Symbols, Target},
    types::{self, Type, Value},
};

pub(crate) fn validate<'doc>(
    document: &'doc Document,
    registry: &'doc ClassRegistry,
    check_argument: impl Fn(&ResolvedClass, usize, Spanned<Value>, &ObjectTree) -> Option<Diagnostic>,
    check_instance: impl Fn(&ResolvedClass, &[Slot], &mut Vec<Diagnostic>),
) -> Result<ObjectTree<'doc>, Vec<Diagnostic>> {
    let mut validator = Validator {
        check_argument,
        check_instance,
        tree: ObjectTree::new(registry, document.blocks().count()),
        symbols: Symbols::default(),
        constants: Constants::default(),
        declarations: VecDeque::new(),
        slots: Vec::new(),
        errors: Vec::new(),
    };
    let mut constants = Vec::new();
    for declaration in &document.declarations {
        match declaration {
            TopLevel::Block(block) => validator.declare(block),
            TopLevel::Constant(constant) => {
                validator.symbols.declare(
                    &constant.name,
                    Some(Target::Constant(constants.len())),
                    &mut validator.errors,
                );
                constants.push(&constant.inner);
            }
        }
    }
    validator.constants = Constants::resolve(&constants, &validator.symbols, &mut validator.errors);
    for block in document.blocks() {
        if let Some(id) = validator.block(block) {
            validator.tree.roots.push(id);
        }
    }
    if validator.errors.is_empty() {
        Ok(validator.tree)
    } else {
        Err(validator.errors)
    }
}

fn check_unique<'a>(
    seen: &mut HashMap<&'a str, Span>,
    name: &'a Spanned<String>,
    kind: Declaration,
    errors: &mut Vec<Diagnostic>,
) -> bool {
    match seen.entry(name.inner.as_str()) {
        Entry::Vacant(slot) => {
            slot.insert(name.span);
            true
        }
        Entry::Occupied(first) => {
            errors.push(kind.duplicate(name, *first.get()));
            false
        }
    }
}

#[derive(Default)]
pub(crate) struct Slot<'doc> {
    first: Option<Span>,
    pub value: Option<Argument<'doc>>,
}

struct Validator<'doc, F, G> {
    check_argument: F,
    check_instance: G,
    tree: ObjectTree<'doc>,
    symbols: Symbols<'doc>,
    constants: Constants,
    // Both passes visit blocks in source order, including anonymous and unknown blocks.
    declarations: VecDeque<Option<(InstanceId, &'doc ResolvedClass)>>,
    // Reuse storage across siblings. Each active block has its own range.
    slots: Vec<Slot<'doc>>,
    errors: Vec<Diagnostic>,
}

impl<'doc, F, G> Validator<'doc, F, G>
where
    F: Fn(&ResolvedClass, usize, Spanned<Value>, &ObjectTree) -> Option<Diagnostic>,
    G: Fn(&ResolvedClass, &[Slot], &mut Vec<Diagnostic>),
{
    fn declare(&mut self, block: &'doc Block) {
        let target = self
            .tree
            .registry()
            .get(&block.kind.inner)
            .map(|class| (self.tree.declare(class.id, block), class));
        if let Some(name) = &block.name {
            self.symbols.declare(
                name,
                target.map(|(id, class)| Target::Object(id, class)),
                &mut self.errors,
            );
        }
        self.declarations.push_back(target);
        for item in &block.body {
            if let Item::Block(child) = &item.inner {
                self.declare(child);
            }
        }
    }

    fn block(&mut self, block: &'doc Block) -> Option<InstanceId> {
        let Some((id, class)) = self
            .declarations
            .pop_front()
            .expect("one declaration per block")
        else {
            self.errors.push(diagnostics::invalid_block(
                &block.kind,
                self.tree.registry(),
            ));
            for item in &block.body {
                if let Item::Block(child) = &item.inner {
                    self.block(child);
                }
            }
            return None;
        };
        let before = self.errors.len();
        let start = self.slots.len();
        self.slots
            .resize_with(start + class.parameters.len(), Slot::default);
        let mut unknown = HashMap::new();
        let mut children = Vec::new();
        for item in &block.body {
            match &item.inner {
                Item::Block(child) => children.extend(self.block(child)),
                Item::Property(prop) => self.property(class, start, prop, &mut unknown),
            }
        }
        self.apply_defaults(class, start, block.kind.span);
        (self.check_instance)(class, &self.slots[start..], &mut self.errors);
        let slots = self.slots.drain(start..);
        if self.errors.len() == before {
            self.tree.define(id, children, slots.map(|slot| slot.value));
        }
        Some(id)
    }

    fn property(
        &mut self,
        class: &ResolvedClass,
        start: usize,
        prop: &'doc Property,
        unknown: &mut HashMap<&'doc str, Span>,
    ) {
        let Some(index) = class.slot(&prop.name.inner) else {
            // Only unknown names need a separate map for duplicate diagnostics.
            if check_unique(
                unknown,
                &prop.name,
                Declaration::Property(class.name),
                &mut self.errors,
            ) {
                self.errors
                    .push(diagnostics::unknown_property(class, &prop.name));
            }
            return;
        };
        let slot = &mut self.slots[start + index];
        if let Some(first) = slot.first {
            self.errors
                .push(Declaration::Property(class.name).duplicate(&prop.name, first));
            return;
        }
        slot.first = Some(prop.name.span);
        let parameter = &class.parameters[index];
        let Some(value) = self.convert(parameter.name, parameter.kind, &prop.value) else {
            return;
        };
        if let Some(rule) = parameter.violation(value) {
            self.errors
                .push(rule.diagnostic(parameter.name, prop.value.span));
            return;
        }
        if let Some(error) = (self.check_argument)(
            class,
            index,
            Spanned {
                inner: value,
                span: prop.value.span,
            },
            &self.tree,
        ) {
            self.errors.push(error);
            return;
        }
        self.slots[start + index].value = Some(Argument::Explicit {
            value,
            span: &prop.value.span,
        });
    }

    fn numeric(&mut self, name: &str, kind: Type, input: &Spanned<Literal>) -> Option<Value> {
        let number = match &input.inner {
            Literal::Expression(expr) => {
                self.constants
                    .evaluate(name, expr, &self.symbols, &mut self.errors)?
            }
            Literal::Identifier(id) if self.symbols.contains(id) => {
                let index = self
                    .symbols
                    .resolve_constant(id, input.span, &mut self.errors)?;
                self.constants.get(index)?
            }
            _ if kind == Type::Float => {
                return types::float(name, input, &mut self.errors).map(Value::Float);
            }
            _ => return types::integer(name, input, &mut self.errors).map(Value::Int),
        };
        match (kind, number) {
            (Type::Float, _) => Some(Value::Float(number.float())),
            (Type::Int, Number::Float(_)) => {
                self.errors.push(types::expected_integer(name, input.span));
                None
            }
            _ => Some(number.value()),
        }
    }

    fn convert(&mut self, name: &str, kind: Type, input: &'doc Spanned<Literal>) -> Option<Value> {
        match kind {
            Type::String => {
                if let Literal::String(text) = &input.inner {
                    return Some(self.tree.store_string(text));
                }
                self.errors.push(
                    Diagnostic::new(
                        DiagnosticCode::InvalidValue,
                        input.span,
                        format!("Expected a string for '{name}'"),
                    )
                    .with_label("expected a quoted string")
                    .with_help("Enclose the text in double quotes."),
                );
                None
            }
            Type::Any => {
                let concrete = match &input.inner {
                    Literal::Integer(text) => match text.parse::<i64>() {
                        Ok(value) => return Some(Value::Int(value)),
                        Err(_) => Type::Float,
                    },
                    Literal::Float(_) => Type::Float,
                    Literal::Expression(_) => return self.numeric(name, kind, input),
                    Literal::Identifier(id) if self.symbols.constant(id).is_some() => {
                        return self.numeric(name, kind, input);
                    }
                    Literal::String(_) => Type::String,
                    Literal::Color(_) => Type::Color,
                    Literal::Identifier(_) => Type::Ref(crate::classes::OBJECT.name),
                    Literal::Array(_) => Type::Array(&Type::Any),
                };
                self.convert(name, concrete, input)
            }
            Type::Bool => types::boolean(name, input, &mut self.errors).map(Value::Bool),
            Type::Float | Type::Int => self.numeric(name, kind, input),
            Type::Color => types::color(name, input, &mut self.errors).map(Value::Color),
            Type::Ref(target) => self
                .symbols
                .resolve(name, target, input, &mut self.errors)
                .map(Value::Ref),
            Type::Array(element) => {
                let Literal::Array(items) = &input.inner else {
                    let error = Diagnostic::new(
                        DiagnosticCode::InvalidValue,
                        input.span,
                        format!("Expected an array for '{name}'"),
                    )
                    .with_label("expected an array")
                    .with_help("Use square brackets and separate elements with commas.");
                    self.errors.push(error);
                    return None;
                };
                let values: Vec<_> = items
                    .iter()
                    .filter_map(|item| {
                        self.convert(name, *element, item).map(|inner| Spanned {
                            inner,
                            span: item.span,
                        })
                    })
                    .collect();
                (values.len() == items.len()).then(|| self.tree.store_array(values))
            }
        }
    }

    fn apply_defaults(&mut self, class: &ResolvedClass, start: usize, span: Span) {
        for (slot, parameter) in self.slots[start..].iter_mut().zip(&class.parameters) {
            // Invalid explicit arguments still count as present.
            if slot.first.is_some() {
                continue;
            }
            match parameter.requirement {
                Requirement::Required => self.errors.push(diagnostics::missing_property(
                    class.name,
                    parameter.name,
                    span,
                )),
                Requirement::Optional => {}
                Requirement::Default(default) => slot.value = Some(Argument::Default(default)),
            }
        }
    }
}

#[cfg(test)]
mod tests;
