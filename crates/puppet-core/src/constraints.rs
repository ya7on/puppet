//! Constraints apply to converted values, including typed registry defaults.
use puppet_parser::{Diagnostic, DiagnosticCode, span::Span};

use crate::types::{Type, Value};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Constraint {
    Gt(Value),
    Gte(Value),
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "no built-in uses a strict upper bound")
    )]
    Lt(Value),
    Lte(Value),
}

impl Constraint {
    fn bound(self) -> Value {
        match self {
            Self::Gt(n) | Self::Gte(n) | Self::Lt(n) | Self::Lte(n) => n,
        }
    }

    pub fn accepts(self, value: Value) -> bool {
        let order = match (value, self.bound()) {
            (Value::Float(n), Value::Float(limit)) => n.partial_cmp(&limit).expect("finite values"),
            (Value::Int(n), Value::Int(limit)) => n.cmp(&limit),
            _ => unreachable!("registry checked constraint types"),
        };
        match self {
            Self::Gt(_) => order.is_gt(),
            Self::Gte(_) => order.is_ge(),
            Self::Lt(_) => order.is_lt(),
            Self::Lte(_) => order.is_le(),
        }
    }

    pub fn diagnostic(self, name: &str, span: Span) -> Diagnostic {
        let invalid = |message| Diagnostic::new(DiagnosticCode::InvalidValue, span, message);
        let relation = match self {
            Self::Gt(Value::Float(0.) | Value::Int(0)) => {
                return invalid(format!("'{name}' must be positive"))
                    .with_label("expected a positive number")
                    .with_help("Use a value greater than zero.");
            }
            Self::Gt(_) => "greater than",
            Self::Gte(_) => "at least",
            Self::Lt(_) => "less than",
            Self::Lte(_) => "at most",
        };
        let limit = match self.bound() {
            Value::Float(n) => n.to_string(),
            Value::Int(n) => n.to_string(),
            _ => unreachable!("bounds are numeric"),
        };
        invalid(format!("'{name}' must be {relation} {limit}"))
            .with_label(format!("expected {relation} {limit}"))
            .with_help("Choose a value within the allowed range.")
    }
}

/// The greatest representable value allowed by the upper bounds must pass
/// every lower bound. Otherwise the range is empty, even without a default.
pub(crate) fn maximum(kind: Type, rules: &[Constraint]) -> Option<Value> {
    let mut max = match kind {
        Type::Float => Value::Float(f32::MAX),
        Type::Int => Value::Int(i64::MAX),
        Type::Bool | Type::String | Type::Any | Type::Color | Type::Ref(_) | Type::Array(_) => {
            return None;
        }
    };
    for &rule in rules {
        if !rule.bound().valid_constant_for(kind) {
            return None;
        }
        if !rule.accepts(max) {
            max = match rule {
                Constraint::Lte(n) => n,
                Constraint::Lt(Value::Int(n)) => Value::Int(n.checked_sub(1)?),
                Constraint::Lt(Value::Float(n)) => Value::Float(n.next_down()),
                _ => return None,
            };
        }
    }
    (max.valid_constant_for(kind) && rules.iter().all(|rule| rule.accepts(max))).then_some(max)
}
