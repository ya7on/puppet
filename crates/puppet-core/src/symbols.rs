//! File-wide names for typed references at any nesting depth.
use std::collections::{HashMap, hash_map::Entry};

use puppet_parser::{
    Diagnostic, DiagnosticCode,
    ast::Value as Literal,
    span::{Span, Spanned},
};

use crate::{diagnostics::Declaration, ids::InstanceId, registry::ResolvedClass};

struct Symbol<'a> {
    span: Span,
    // Unknown and abstract classes already have a diagnostic. Keep their names for duplicate checks.
    target: Option<(InstanceId, &'a ResolvedClass)>,
}

#[derive(Default)]
pub(crate) struct Symbols<'a>(HashMap<&'a str, Symbol<'a>>);

impl<'a> Symbols<'a> {
    pub fn declare(
        &mut self,
        name: &'a Spanned<String>,
        target: Option<(InstanceId, &'a ResolvedClass)>,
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
                errors.push(Declaration::Name.duplicate(name, slot.get().span));
                // An ambiguous name has no reliable type.
                slot.get_mut().target = None;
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
        let (id, actual) = symbol.target?;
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
