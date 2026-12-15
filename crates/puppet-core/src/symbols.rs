//! File-wide names for typed references at any nesting depth.
use std::collections::{HashMap, hash_map::Entry};

use puppet_parser::{
    Diagnostic, DiagnosticCode,
    ast::Value as Literal,
    span::{Span, Spanned},
};

use crate::{diagnostics::Declaration, ids::InstanceId, registry::ResolvedClass};

#[derive(Clone, Copy)]
pub(super) enum Target<'a> {
    Object(InstanceId, &'a ResolvedClass),
    Constant(usize),
}

struct Symbol<'a> {
    span: Span,
    // Unknown classes already have a diagnostic. Keep their names for duplicate checks.
    target: Option<Target<'a>>,
}

#[derive(Default)]
pub(crate) struct Symbols<'a>(HashMap<&'a str, Symbol<'a>>);

impl<'a> Symbols<'a> {
    pub fn declare(
        &mut self,
        name: &'a Spanned<String>,
        target: Option<Target<'a>>,
        errors: &mut Vec<Diagnostic>,
    ) {
        match self.0.entry(&name.inner) {
            Entry::Vacant(slot) => {
                slot.insert(Symbol {
                    span: name.span,
                    target,
                });
            }
            Entry::Occupied(mut slot) => {
                let mut error = Declaration::Name.duplicate(name, slot.get().span);
                if matches!(target, Some(Target::Constant(_))) {
                    error = error.with_help("Give the constant a unique name in this file.");
                }
                errors.push(error);
                // An ambiguous name has no reliable type.
                slot.get_mut().target = None;
            }
        }
    }

    pub fn constant(&self, name: &str) -> Option<usize> {
        match self.0.get(name)?.target? {
            Target::Constant(index) => Some(index),
            Target::Object(..) => None,
        }
    }

    pub fn contains(&self, name: &str) -> bool {
        self.0.contains_key(name)
    }

    pub fn resolve_constant(
        &self,
        name: &str,
        span: Span,
        errors: &mut Vec<Diagnostic>,
    ) -> Option<usize> {
        let Some(symbol) = self.0.get(name) else {
            errors.push(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    span,
                    format!("Unknown numeric constant '{name}'"),
                )
                .with_label("expected a numeric constant")
                .with_help("Check the spelling or declare a constant with const name = value."),
            );
            return None;
        };
        match symbol.target? {
            Target::Constant(index) => Some(index),
            Target::Object(_, class) => {
                errors.push(
                    Diagnostic::new(
                        DiagnosticCode::InvalidValue,
                        span,
                        format!("Expected a number, found {} '{name}'", class.name),
                    )
                    .with_label("expected a numeric constant")
                    .with_related(symbol.span, format!("{} declared here", class.name))
                    .with_help("Use a number or a numeric constant."),
                );
                None
            }
        }
    }

    pub fn resolve(
        &self,
        property: &str,
        expected: &str,
        input: &Spanned<Literal>,
        errors: &mut Vec<Diagnostic>,
    ) -> Option<InstanceId> {
        let invalid = |message| {
            Diagnostic::new(DiagnosticCode::InvalidValue, input.span, message)
                .with_label(format!("expected a reference to {expected}"))
        };
        let Literal::Identifier(name) = &input.inner else {
            errors.push(
                invalid(format!("'{property}' requires a {expected} name"))
                    .with_help("Use the name of a block in this file."),
            );
            return None;
        };
        let Some(symbol) = self.0.get(name.as_str()) else {
            errors.push(
                invalid(format!("Unknown {expected} '{name}'"))
                    .with_help("Check the spelling or declare the missing object."),
            );
            return None;
        };
        let Target::Object(id, actual) = symbol.target? else {
            errors.push(
                invalid(format!(
                    "Expected {expected} for '{property}', found constant '{name}'"
                ))
                .with_related(symbol.span, "constant declared here")
                .with_help("Use the name of a block in this file."),
            );
            return None;
        };
        if !actual.is_a(expected) {
            errors.push(
                invalid(format!(
                    "Expected {expected} for '{property}', found {} '{name}'",
                    actual.name
                ))
                .with_related(symbol.span, format!("{} declared here", actual.name))
                .with_help("Use an object of the expected class."),
            );
            return None;
        }
        Some(id)
    }
}
