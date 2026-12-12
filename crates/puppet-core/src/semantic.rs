//! Resolve syntax into an object tree without interpreting geometry.
use std::collections::{HashMap, hash_map::Entry};

use puppet_parser::{
    Diagnostic,
    ast::{Block, Document, Item, Property},
    span::{Span, Spanned},
};

use crate::{
    diagnostics::{self, Declaration},
    hir::{Argument, InstanceId, ObjectTree},
    parameter::Requirement,
    registry::{ClassRegistry, ResolvedClass},
    types::Value,
};

pub(crate) fn validate<'doc>(
    document: &'doc Document,
    registry: &'doc ClassRegistry,
    check_argument: impl Fn(&ResolvedClass, usize, Value, Span) -> Option<Diagnostic>,
    check_instance: impl Fn(&ResolvedClass, &[Slot]) -> Option<Diagnostic>,
) -> Result<ObjectTree<'doc>, Vec<Diagnostic>> {
    if document.blocks.is_empty() {
        return Err(vec![diagnostics::empty_document(document.source, registry)]);
    }
    let mut validator = Validator {
        check_argument,
        check_instance,
        tree: ObjectTree::new(registry, document.blocks.len()),
        slots: Vec::new(),
        errors: Vec::new(),
    };
    collect_names(document, registry, &mut validator.errors);
    for block in &document.blocks {
        if let Some(id) = validator.block(block, None) {
            validator.tree.roots.push(id);
        }
    }
    if validator.errors.is_empty() {
        Ok(validator.tree)
    } else {
        Err(validator.errors)
    }
}

fn collect_names(document: &Document, registry: &ClassRegistry, errors: &mut Vec<Diagnostic>) {
    let mut names = HashMap::new();
    for name in document
        .blocks
        .iter()
        .filter_map(|block| block.name.as_ref())
    {
        check_unique(&mut names, name, Declaration::Name(registry), errors);
    }
}

fn check_unique<'a>(
    seen: &mut HashMap<&'a str, Span>,
    name: &'a Spanned<String>,
    kind: Declaration<'_>,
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

fn resolve_class<'a>(
    block: &Block,
    registry: &'a ClassRegistry,
    parent: Option<&ResolvedClass>,
    errors: &mut Vec<Diagnostic>,
) -> Option<&'a ResolvedClass> {
    let name = block.kind.inner.as_str();
    let resolved = registry.concrete(name);
    // A forbidden child gets one containment error, even if its class is unknown.
    if let Some(parent) = parent
        && !resolved.is_some_and(|child| parent.allows_child(child))
    {
        errors.push(diagnostics::forbidden_child(parent.name, &block.kind));
        return None;
    }
    if resolved.is_none() {
        errors.push(diagnostics::unknown_block(&block.kind, registry));
    }
    resolved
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
    // Reuse storage across siblings. Each active block has its own range.
    slots: Vec<Slot<'doc>>,
    errors: Vec<Diagnostic>,
}

impl<'doc, F, G> Validator<'doc, F, G>
where
    F: Fn(&ResolvedClass, usize, Value, Span) -> Option<Diagnostic>,
    G: Fn(&ResolvedClass, &[Slot]) -> Option<Diagnostic>,
{
    fn block(&mut self, block: &'doc Block, parent: Option<&ResolvedClass>) -> Option<InstanceId> {
        let class = resolve_class(block, self.tree.registry(), parent, &mut self.errors)?;
        let before = self.errors.len();
        let start = self.slots.len();
        self.slots
            .resize_with(start + class.parameters.len(), Slot::default);
        let mut unknown = HashMap::new();
        let mut children = Vec::new();
        for item in &block.body {
            match &item.inner {
                Item::Block(child) => children.extend(self.block(child, Some(class))),
                Item::Property(prop) => self.property(class, start, prop, &mut unknown),
            }
        }
        self.apply_defaults(class, start, block.kind.span);
        if let Some(error) = (self.check_instance)(class, &self.slots[start..]) {
            self.errors.push(error);
        }
        let slots = self.slots.drain(start..);
        (self.errors.len() == before).then(|| {
            self.tree.insert(
                class.id,
                block.name.as_ref().map(|name| name.inner.as_str()),
                children,
                slots.map(|slot| slot.value),
            )
        })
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
                    .push(diagnostics::unknown_property(class.name, &prop.name));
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
        let Some(value) = parameter
            .kind
            .convert(parameter.name, &prop.value, &mut self.errors)
        else {
            return;
        };
        if let Some(rule) = parameter.violation(value) {
            self.errors
                .push(rule.diagnostic(parameter.name, prop.value.span));
            return;
        }
        if let Some(error) = (self.check_argument)(class, index, value, prop.value.span) {
            self.errors.push(error);
            return;
        }
        slot.value = Some(Argument::Explicit {
            value,
            span: &prop.value.span,
        });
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
