use std::collections::{HashMap, hash_map::Entry};

use puppet_parser::{
    Diagnostic, DiagnosticCode,
    ast::{Block, Document, Item, Value},
    span::{Span, Spanned},
};

use crate::{
    Node, Primitive, Scene,
    schema::{BOX, Parameter, ValueType},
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
        return Err(vec![
            Diagnostic::new(
                DiagnosticCode::MissingDeclaration,
                span,
                "Expected at least one box",
            )
            .with_label("no blocks found")
            .with_help("Add a top-level box such as box { size: [1, 1, 1] }."),
        ]);
    }
    collect_names(document, &mut errors);
    let nodes = document
        .blocks
        .iter()
        .filter_map(|block| {
            if block.kind.inner != BOX.name {
                errors.push(
                    Diagnostic::new(
                        DiagnosticCode::InvalidStructure,
                        block.kind.span,
                        format!("Unknown block type '{}'", block.kind.inner),
                    )
                    .with_label("unknown block")
                    .with_help("Use the lowercase block type 'box'."),
                );
                return None;
            }
            let BoxParameters { size, position } = validate_box(block, &mut errors)?;
            Some(Node {
                name: block.name.as_ref().map(|name| name.inner.clone()),
                position,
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
        check_unique(
            &mut names,
            name,
            "name",
            "Rename this box or omit its name.",
            errors,
        );
    }
}

fn check_unique<'a>(
    seen: &mut HashMap<&'a str, Span>,
    name: &'a Spanned<String>,
    kind: &str,
    help: &'static str,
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
                    DiagnosticCode::DuplicateDeclaration,
                    name.span,
                    format!("Duplicate {kind} '{}'", name.inner),
                )
                .with_label("declared again here")
                .with_help(help)
                .with_previous(*first.get()),
            );
            false
        }
    }
}

struct BoxParameters {
    size: [f32; 3],
    position: [f32; 3],
}

fn validate_box(block: &Block, errors: &mut Vec<Diagnostic>) -> Option<BoxParameters> {
    let mut seen = HashMap::new();
    let mut size = None;
    let mut position = Some([0.0; 3]);
    for item in &block.body {
        match &item.inner {
            Item::Block(child) => {
                if !BOX.children.contains(&child.kind.inner.as_str()) {
                    errors.push(
                        Diagnostic::new(
                            DiagnosticCode::InvalidStructure,
                            child.kind.span,
                            format!(
                                "'{}' cannot contain a '{}' block",
                                BOX.name, child.kind.inner
                            ),
                        )
                        .with_label("nested block")
                        .with_help("Move the inner block outside the box."),
                    );
                }
            }
            Item::Property(prop) => {
                if !check_unique(
                    &mut seen,
                    &prop.name,
                    "property",
                    "Keep only one declaration of this property in the box.",
                    errors,
                ) {
                    continue;
                }
                if prop.name.inner == BOX.size.name {
                    size = vector(&BOX.size, &prop.value, errors);
                } else if prop.name.inner == BOX.position.name {
                    position = vector(&BOX.position, &prop.value, errors);
                } else {
                    errors.push(
                        Diagnostic::new(
                            DiagnosticCode::InvalidStructure,
                            prop.name.span,
                            format!("Unknown property '{}' for '{}'", prop.name.inner, BOX.name),
                        )
                        .with_label("unknown property")
                        .with_help("Use 'size' or 'position' for a box."),
                    );
                }
            }
        }
    }
    if !seen.contains_key(BOX.size.name) {
        errors.push(
            Diagnostic::new(
                DiagnosticCode::MissingDeclaration,
                block.kind.span,
                format!(
                    "Missing required property '{}' for '{}'",
                    BOX.size.name, BOX.name
                ),
            )
            .with_label("missing size")
            .with_help("Add a size such as size: [1, 1, 1] inside this box."),
        );
    }
    Some(BoxParameters {
        size: size?,
        position: position?,
    })
}

fn vector(
    parameter: &Parameter,
    value: &Spanned<Value>,
    errors: &mut Vec<Diagnostic>,
) -> Option<[f32; 3]> {
    let elements = match &value.inner {
        Value::Array(elements) if elements.len() == 3 => elements,
        other => {
            let label = match other {
                Value::Array(items) => format!("expected 3 components, found {}", items.len()),
                _ => "expected an array".to_owned(),
            };
            errors.push(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    value.span,
                    format!("'{}' requires an array of three numbers", parameter.name),
                )
                .with_label(label)
                .with_help("Write three numbers in brackets, for example [1, 2, 3]."),
            );
            return None;
        }
    };
    let mut result = [0.0; 3];
    let before = errors.len();
    for (component, element) in result.iter_mut().zip(elements) {
        let Some(value) = coordinate(element, errors) else {
            continue;
        };
        *component = value;
        if matches!(parameter.kind, ValueType::PositiveVec3) && value * 0.5 <= 0.0 {
            let error = if value <= 0.0 {
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    element.span,
                    "Box dimensions must be positive",
                )
                .with_label("expected a positive number")
                .with_help("Use a positive size and change 'position' to move the box.")
            } else {
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    element.span,
                    "Box dimension is too small to halve",
                )
                .with_label("half of this dimension rounds to zero")
                .with_help("Increase this dimension or rescale the model.")
            };
            errors.push(error);
        }
    }
    (errors.len() == before).then_some(result)
}

fn coordinate(element: &Spanned<Value>, errors: &mut Vec<Diagnostic>) -> Option<f32> {
    let label = match element.inner {
        Value::Number(number) => {
            let component = number as f32;
            if component.is_finite() && (component != 0.0 || number == 0.0) {
                return Some(component);
            }
            if component == 0.0 {
                "rounds to zero"
            } else {
                "magnitude is too large"
            }
        }
        Value::NumberUnderflow => "rounds to zero",
        _ => {
            errors.push(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    element.span,
                    "Expected a numeric component",
                )
                .with_label("expected a number")
                .with_help("Replace the identifier or nested array with a number."),
            );
            return None;
        }
    };
    errors.push(
        Diagnostic::new(
            DiagnosticCode::InvalidValue,
            element.span,
            "Number is outside the GLB coordinate range",
        )
        .with_label(label)
        .with_help("Rescale the model to bring the coordinate into range.")
        .with_note("GLB coordinates use 32-bit floating-point numbers."),
    );
    None
}
