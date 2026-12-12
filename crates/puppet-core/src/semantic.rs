use std::collections::{HashMap, hash_map::Entry};

use puppet_parser::{
    Diagnostic,
    ast::{Block, Document, Item},
    span::{Span, Spanned},
};

use crate::{
    Scene,
    classes::{self, BUILTINS, ConcreteClass},
    parameter::{Argument, Requirement},
    registry::{ClassRegistry, ResolvedClass},
};

pub(crate) struct Instance {
    pub class: ConcreteClass,
    pub name: Option<String>,
    pub parameters: HashMap<&'static str, Argument>,
    pub children: Vec<Instance>,
}

/// Resolve declarations first, then validate each block. No partial scene escapes on error.
pub fn analyze(document: &Document) -> Result<Scene, Vec<Diagnostic>> {
    if document.blocks.is_empty() {
        let span = Span {
            context: document.source,
            start: 0,
            end: 0,
        };
        return Err(vec![Diagnostic::new(
            "P0400",
            span,
            classes::EMPTY_DOCUMENT,
        )]);
    }
    let mut errors = Vec::new();
    collect_names(document, &mut errors);
    let instances: Vec<_> = document
        .blocks
        .iter()
        .filter_map(|block| validate(block, &BUILTINS, None, &mut errors))
        .collect();
    if !errors.is_empty() {
        return Err(errors);
    }
    Ok(Scene {
        nodes: instances.into_iter().map(classes::lower).collect(),
    })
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
            errors.push(
                Diagnostic::new(
                    code,
                    name.span,
                    format!("Duplicate {kind} '{}'", name.inner),
                )
                .with_previous(*first.get()),
            );
            false
        }
    }
}

fn resolve_class<'a>(
    block: &Block,
    registry: &'a ClassRegistry,
    parent: Option<&ResolvedClass>,
    errors: &mut Vec<Diagnostic>,
) -> Option<(&'a ResolvedClass, ConcreteClass)> {
    let name = block.kind.inner.as_str();
    let resolved = registry.concrete(name);
    // A forbidden child gets one containment error, even if its class is unknown.
    if let Some(parent) = parent
        && !resolved.is_some_and(|(child, _)| parent.allows_child(child))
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

fn validate(
    block: &Block,
    registry: &ClassRegistry,
    parent: Option<&ResolvedClass>,
    errors: &mut Vec<Diagnostic>,
) -> Option<Instance> {
    let (class, kind) = resolve_class(block, registry, parent, errors)?;
    let name = class.name;
    let before = errors.len();
    let mut seen = HashMap::new();
    let mut parameters = HashMap::new();
    let mut children = Vec::new();
    for item in &block.body {
        match &item.inner {
            Item::Block(child) => {
                children.extend(validate(child, registry, Some(class), errors));
            }
            Item::Property(prop) => {
                if !check_unique(&mut seen, &prop.name, "P0403", "property", errors) {
                    continue;
                }
                let Some(parameter) = class.parameter(&prop.name.inner) else {
                    errors.push(Diagnostic::new(
                        "P0404",
                        prop.name.span,
                        format!("Unknown property '{}' for '{name}'", prop.name.inner),
                    ));
                    continue;
                };
                if let Some(argument) = parameter.parse(&prop.value, errors) {
                    parameters.insert(parameter.name, argument);
                }
            }
        }
    }
    // An invalid explicit argument is neither missing nor eligible for a default.
    for parameter in &class.parameters {
        if seen.contains_key(parameter.name) {
            continue;
        }
        match parameter.requirement {
            Requirement::Required => errors.push(Diagnostic::new(
                "P0405",
                block.kind.span,
                format!(
                    "Missing required property '{}' for '{name}'",
                    parameter.name
                ),
            )),
            Requirement::Optional(default) => {
                parameters.insert(parameter.name, Argument::Default(default));
            }
        }
    }
    (errors.len() == before).then(|| Instance {
        class: kind,
        name: block.name.as_ref().map(|name| name.inner.clone()),
        parameters,
        children,
    })
}

#[cfg(test)]
mod tests;
