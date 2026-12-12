//! Resolve syntax into an object tree without interpreting geometry.
use std::collections::{HashMap, hash_map::Entry};

use puppet_parser::{
    Diagnostic, DiagnosticCode,
    ast::{Block, Document, Item, Property, Value as Literal},
    span::{Span, Spanned},
};

use crate::{
    diagnostics::{self, Declaration},
    hir::{Argument, ObjectTree},
    ids::InstanceId,
    parameter::Requirement,
    registry::{ClassRegistry, ResolvedClass},
    symbols::Symbols,
    types::{self, Type, Value},
};

pub(crate) fn validate<'doc>(
    document: &'doc Document,
    registry: &'doc ClassRegistry,
    check_argument: impl Fn(&ResolvedClass, usize, Spanned<Value>, &ObjectTree) -> Option<Diagnostic>,
    check_instance: impl Fn(&ResolvedClass, &[Slot], &mut Vec<Diagnostic>),
) -> Result<ObjectTree<'doc>, Vec<Diagnostic>> {
    if document.blocks.is_empty() {
        return Err(vec![diagnostics::missing_geometry(document, registry)]);
    }
    let mut validator = Validator {
        check_argument,
        check_instance,
        tree: ObjectTree::new(registry, document.blocks.len()),
        symbols: Symbols::default(),
        slots: Vec::new(),
        errors: Vec::new(),
    };
    // Declare all roots first. Preserve source order for body and class diagnostics.
    let mut roots = Vec::with_capacity(document.blocks.len());
    for block in &document.blocks {
        let target = registry.concrete(&block.kind.inner).map(|class| {
            let id = validator.tree.declare(class.id, block);
            validator.tree.roots.push(id);
            (id, class)
        });
        if let Some(name) = &block.name {
            validator
                .symbols
                .declare(name, target, &mut validator.errors);
        }
        roots.push((block, target));
    }
    for (block, target) in roots {
        if let Some((id, class)) = target {
            validator.block(block, id, class);
        } else {
            validator
                .errors
                .push(diagnostics::unknown_block(&block.kind, registry));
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
    // Reuse storage across siblings. Each active block has its own range.
    slots: Vec<Slot<'doc>>,
    errors: Vec<Diagnostic>,
}

impl<'doc, F, G> Validator<'doc, F, G>
where
    F: Fn(&ResolvedClass, usize, Spanned<Value>, &ObjectTree) -> Option<Diagnostic>,
    G: Fn(&ResolvedClass, &[Slot], &mut Vec<Diagnostic>),
{
    fn block(&mut self, block: &'doc Block, id: InstanceId, class: &'doc ResolvedClass) {
        let before = self.errors.len();
        let start = self.slots.len();
        self.slots
            .resize_with(start + class.parameters.len(), Slot::default);
        let mut unknown = HashMap::new();
        let mut children = Vec::new();
        for item in &block.body {
            match &item.inner {
                Item::Block(child) => {
                    let Some(kind) = self
                        .tree
                        .registry()
                        .concrete(&child.kind.inner)
                        .filter(|kind| class.allows_child(kind))
                    else {
                        self.errors
                            .push(diagnostics::forbidden_child(class.name, &child.kind));
                        continue;
                    };
                    let child_id = self.tree.declare(kind.id, child);
                    self.block(child, child_id, kind);
                    children.push(child_id);
                }
                Item::Property(prop) => self.property(class, start, prop, &mut unknown),
            }
        }
        self.apply_defaults(class, start, block.kind.span);
        (self.check_instance)(class, &self.slots[start..], &mut self.errors);
        let slots = self.slots.drain(start..);
        if self.errors.len() == before {
            self.tree.define(id, children, slots.map(|slot| slot.value));
        }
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

    fn convert(&mut self, name: &str, kind: Type, input: &Spanned<Literal>) -> Option<Value> {
        match kind {
            Type::Float => types::float(name, input, &mut self.errors).map(Value::Float),
            Type::Int => types::integer(name, input, &mut self.errors).map(Value::Int),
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
                    .with_help("Use square brackets and separate elements with whitespace.");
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
