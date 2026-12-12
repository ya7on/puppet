//! Resolve syntax into an object tree without interpreting geometry.
use std::collections::{HashMap, hash_map::Entry};

use puppet_parser::{
    Diagnostic,
    ast::{Block, Document, Item, Property},
    span::{Span, Spanned},
};

use crate::{
    hir::{InstanceId, ObjectTree},
    parameter::{Argument, Requirement},
    registry::{ClassRegistry, ResolvedClass},
};

pub(crate) fn validate<'doc>(
    document: &'doc Document,
    registry: &ClassRegistry,
) -> Result<ObjectTree<'doc>, Vec<Diagnostic>> {
    let mut validator = Validator {
        registry,
        tree: ObjectTree::new(document.blocks.len()),
        slots: Vec::new(),
        errors: Vec::new(),
    };
    collect_names(document, &mut validator.errors);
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

fn collect_names(document: &Document, errors: &mut Vec<Diagnostic>) {
    let mut names = HashMap::new();
    for name in document
        .blocks
        .iter()
        .filter_map(|block| block.name.as_ref())
    {
        check_unique(&mut names, name, "P0300", "name", errors);
    }
}

fn check_unique<'a>(
    seen: &mut HashMap<&'a str, Span>,
    name: &'a Spanned<String>,
    code: &'static str,
    kind: &str,
    errors: &mut Vec<Diagnostic>,
) -> bool {
    match seen.entry(name.inner.as_str()) {
        Entry::Vacant(slot) => {
            slot.insert(name.span);
            true
        }
        Entry::Occupied(first) => {
            errors.push(duplicate(name, *first.get(), code, kind));
            false
        }
    }
}

fn duplicate(name: &Spanned<String>, first: Span, code: &'static str, kind: &str) -> Diagnostic {
    Diagnostic::new(
        code,
        name.span,
        format!("Duplicate {kind} '{}'", name.inner),
    )
    .with_previous(first)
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
        errors.push(Diagnostic::new(
            "P0402",
            block.kind.span,
            format!("'{}' cannot contain a '{name}' block", parent.name),
        ));
        return None;
    }
    if resolved.is_none() {
        errors.push(Diagnostic::new(
            "P0401",
            block.kind.span,
            format!("Unknown block type '{name}'"),
        ));
    }
    resolved
}

#[derive(Default)]
struct Slot {
    first: Option<Span>,
    value: Option<Argument>,
}

struct Validator<'registry, 'doc> {
    registry: &'registry ClassRegistry,
    tree: ObjectTree<'doc>,
    // Reuse storage across siblings. Each active block has its own range.
    slots: Vec<Slot>,
    errors: Vec<Diagnostic>,
}

impl<'doc> Validator<'_, 'doc> {
    fn block(&mut self, block: &'doc Block, parent: Option<&ResolvedClass>) -> Option<InstanceId> {
        let class = resolve_class(block, self.registry, parent, &mut self.errors)?;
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
        let slots = self.slots.drain(start..);
        (self.errors.len() == before).then(|| {
            self.tree.insert(
                class.id,
                block.name.as_ref().map(|name| name.inner.as_str()),
                children,
                slots.map(|slot| slot.value.expect("validated property")),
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
            if check_unique(unknown, &prop.name, "P0403", "property", &mut self.errors) {
                self.errors.push(Diagnostic::new(
                    "P0404",
                    prop.name.span,
                    format!(
                        "Unknown property '{}' for '{}'",
                        prop.name.inner, class.name
                    ),
                ));
            }
            return;
        };
        let slot = &mut self.slots[start + index];
        if let Some(first) = slot.first {
            self.errors
                .push(duplicate(&prop.name, first, "P0403", "property"));
        } else {
            slot.first = Some(prop.name.span);
            slot.value = class.parameters[index].parse(&prop.value, &mut self.errors);
        }
    }

    fn apply_defaults(&mut self, class: &ResolvedClass, start: usize, span: Span) {
        for (slot, parameter) in self.slots[start..].iter_mut().zip(&class.parameters) {
            // Invalid explicit arguments still count as present.
            if slot.first.is_some() {
                continue;
            }
            match parameter.requirement {
                Requirement::Required => self.errors.push(Diagnostic::new(
                    "P0405",
                    span,
                    format!(
                        "Missing required property '{}' for '{}'",
                        parameter.name, class.name
                    ),
                )),
                Requirement::Optional(default) => slot.value = Some(Argument::Default(default)),
            }
        }
    }
}

#[cfg(test)]
mod tests;
