//! Geometry-specific checks on typed, constrained arguments before HIR insertion.
use puppet_parser::{Diagnostic, DiagnosticCode, span::Span};

use crate::{
    constraints::{self, Constraint},
    types::{Type, Value},
};

/// Resolved property slots shared by class validation and lowering.
pub(crate) enum Plan {
    Box {
        coordinates: [usize; 3],
        dimensions: [usize; 3],
    },
}

impl Plan {
    pub fn validate_argument(
        &self,
        slot: usize,
        name: &str,
        value: Value,
        span: Span,
    ) -> Option<Diagnostic> {
        match self {
            Self::Box { dimensions, .. } => {
                if dimensions.contains(&slot) {
                    return validate_box_dimension(name, value.float(), span);
                }
                None
            }
        }
    }
}

/// The mesh places opposite faces this far from the local origin.
pub(crate) fn box_half_extent(length: f32) -> f32 {
    length * 0.5
}

/// A dimension must exclude zero and allow at least one usable half-extent.
pub(crate) fn allows_box_extent(rules: &[Constraint]) -> bool {
    rules.iter().any(|rule| !rule.accepts(Value::Float(0.)))
        && constraints::maximum(Type::Float, rules)
            .is_some_and(|max| box_half_extent(max.float()) > 0.)
}

fn validate_box_dimension(name: &str, length: f32, span: Span) -> Option<Diagnostic> {
    debug_assert!(length > 0.);
    (box_half_extent(length) == 0.).then(|| {
        Diagnostic::new(
            DiagnosticCode::InvalidValue,
            span,
            format!("'{name}' is too small to halve"),
        )
        .with_label("half of this dimension rounds to zero")
        .with_help("Increase this dimension or rescale the model.")
    })
}
