use std::collections::{HashMap, hash_map::Entry};

use puppet_parser::{
    Diagnostic,
    ast::{Block, Document, Item, Value},
    span::{Span, Spanned},
};

use crate::{
    Node, Primitive, Scene,
    schema::{BOX, BlockSchema, Parameter, ValueType},
};

/// Resolve declarations first, then validate each block. No partial scene escapes on error.
pub fn analyze(document: &Document) -> Result<Scene, Vec<Diagnostic>> {
    let mut errors = Vec::new();
    if document.blocks.is_empty() {
        let span = Span {
            context: document.source,
            start: 0,
            end: 0,
        };
        return Err(vec![Diagnostic::new(
            "P0400",
            span,
            "Expected at least one box",
        )]);
    }
    collect_names(document, &mut errors);
    let nodes = document
        .blocks
        .iter()
        .filter_map(|block| {
            if block.kind.inner != BOX.name {
                errors.push(Diagnostic::new(
                    "P0401",
                    block.kind.span,
                    format!("Unknown block type '{}'", block.kind.inner),
                ));
                return None;
            }
            let parameters = validate(block, &BOX, &mut errors);
            let size = *parameters.get("size")?;
            Some(Node {
                name: block.name.as_ref().map(|name| name.inner.clone()),
                position: parameters.get("position").copied().unwrap_or_default(),
                geometry: Primitive::Box { size },
            })
        })
        .collect();
    if errors.is_empty() {
        Ok(Scene { nodes })
    } else {
        Err(errors)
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

fn validate(
    block: &Block,
    schema: &BlockSchema,
    errors: &mut Vec<Diagnostic>,
) -> HashMap<&'static str, [f32; 3]> {
    let mut seen = HashMap::new();
    let mut values = HashMap::new();
    for item in &block.body {
        match &item.inner {
            Item::Block(child) => {
                if !schema.children.contains(&child.kind.inner.as_str()) {
                    errors.push(Diagnostic::new(
                        "P0402",
                        child.kind.span,
                        format!(
                            "'{}' cannot contain a '{}' block",
                            schema.name, child.kind.inner
                        ),
                    ));
                }
            }
            Item::Property(prop) => {
                if !check_unique(&mut seen, &prop.name, "P0403", "property", errors) {
                    continue;
                }
                let Some(parameter) = schema.parameters.iter().find(|p| p.name == prop.name.inner)
                else {
                    errors.push(Diagnostic::new(
                        "P0404",
                        prop.name.span,
                        format!(
                            "Unknown property '{}' for '{}'",
                            prop.name.inner, schema.name
                        ),
                    ));
                    continue;
                };
                if let Some(vector) = vector(parameter, &prop.value, errors) {
                    values.insert(parameter.name, vector);
                }
            }
        }
    }
    for parameter in schema.parameters {
        if parameter.required && !seen.contains_key(parameter.name) {
            errors.push(Diagnostic::new(
                "P0405",
                block.kind.span,
                format!(
                    "Missing required property '{}' for '{}'",
                    parameter.name, schema.name
                ),
            ));
        }
    }
    values
}

fn vector(
    parameter: &Parameter,
    value: &Spanned<Value>,
    errors: &mut Vec<Diagnostic>,
) -> Option<[f32; 3]> {
    let elements = match &value.inner {
        Value::Array(elements) if elements.len() == 3 => elements,
        _ => {
            errors.push(Diagnostic::new(
                "P0406",
                value.span,
                format!("'{}' requires an array of three numbers", parameter.name),
            ));
            return None;
        }
    };
    let mut result = [0.0; 3];
    let before = errors.len();
    for (component, element) in result.iter_mut().zip(elements) {
        match coordinate(element) {
            Ok(value) => *component = value,
            Err(error) => {
                errors.push(error);
                continue;
            }
        }
        if matches!(parameter.kind, ValueType::PositiveVec3) && *component * 0.5 <= 0.0 {
            errors.push(Diagnostic::new(
                "P0409",
                element.span,
                "Box dimensions must be positive and large enough to halve",
            ));
        }
    }
    (errors.len() == before).then_some(result)
}

fn coordinate(element: &Spanned<Value>) -> Result<f32, Diagnostic> {
    match element.inner {
        Value::Number(number) => {
            let component = number as f32;
            if component.is_finite() && (component != 0.0 || number == 0.0) {
                return Ok(component);
            }
        }
        Value::NumberUnderflow => {}
        _ => {
            return Err(Diagnostic::new(
                "P0407",
                element.span,
                "Expected a numeric component",
            ));
        }
    }
    Err(Diagnostic::new(
        "P0408",
        element.span,
        "Number is outside the GLB coordinate range",
    ))
}
