//! Constraints apply to converted values, including typed registry defaults.
use puppet_parser::{Diagnostic, DiagnosticCode, span::Span};

use crate::types::{Type, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Constraint {
    Positive,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "only synthetic classes declare bounds so far")
    )]
    Minimum(Value),
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "only synthetic classes declare bounds so far")
    )]
    Maximum(Value),
    /// Box vertices lie half a dimension from the local origin.
    BoxHalfExtent,
}

impl Constraint {
    fn compatible(self, kind: Type) -> bool {
        match self {
            Self::Positive => matches!(kind, Type::Float | Type::Int),
            Self::Minimum(bound) | Self::Maximum(bound) => {
                matches!(kind, Type::Float | Type::Int) && bound.valid_for(kind)
            }
            Self::BoxHalfExtent => kind == Type::Float,
        }
    }

    pub fn accepts(self, value: Value) -> bool {
        match (self, value) {
            (Self::Positive, Value::Float(n)) => n > 0.,
            (Self::Positive, Value::Int(n)) => n > 0,
            (Self::Minimum(Value::Float(min)), Value::Float(n)) => n >= min,
            (Self::Minimum(Value::Int(min)), Value::Int(n)) => n >= min,
            (Self::Maximum(Value::Float(max)), Value::Float(n)) => n <= max,
            (Self::Maximum(Value::Int(max)), Value::Int(n)) => n <= max,
            (Self::BoxHalfExtent, Value::Float(n)) => n * 0.5 > 0.,
            _ => unreachable!("registry checked constraint types"),
        }
    }

    pub fn diagnostic(self, name: &str, value: Value, span: Span) -> Diagnostic {
        let invalid = |message| Diagnostic::new(DiagnosticCode::InvalidValue, span, message);
        match self {
            Self::BoxHalfExtent if Self::Positive.accepts(value) => {
                invalid(format!("'{name}' is too small to halve"))
                    .with_label("half of this dimension rounds to zero")
                    .with_help("Increase this dimension or rescale the model.")
            }
            Self::Positive | Self::BoxHalfExtent => invalid(format!("'{name}' must be positive"))
                .with_label("expected a positive number")
                .with_help("Use a value greater than zero."),
            Self::Minimum(bound) | Self::Maximum(bound) => {
                let relation = if matches!(self, Self::Minimum(_)) {
                    "at least"
                } else {
                    "at most"
                };
                let limit = match bound {
                    Value::Float(n) => n.to_string(),
                    Value::Int(n) => n.to_string(),
                    Value::Vec3(_) => unreachable!("bounds are numeric"),
                };
                invalid(format!("'{name}' must be {relation} {limit}"))
                    .with_label(format!("expected {relation} {limit}"))
                    .with_help("Choose a value within the inclusive bounds.")
            }
        }
    }
}

pub(crate) fn compatible(kind: Type, rules: &[Constraint]) -> bool {
    if !rules.iter().all(|rule| rule.compatible(kind)) {
        return false;
    }
    // Every upper bound must satisfy every lower bound, even without a default.
    rules.iter().all(|rule| match *rule {
        Constraint::Maximum(max) => rules
            .iter()
            .all(|lower| matches!(lower, Constraint::Maximum(_)) || lower.accepts(max)),
        _ => true,
    })
}
