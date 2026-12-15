use puppet_parser::{Diagnostic, DiagnosticCode, ast::Operator, span::Span};

use crate::types::{self, Value};

#[derive(Clone, Copy)]
pub(crate) enum Number {
    Int(i64),
    Float(f32),
}

impl Number {
    pub(super) fn parse(
        name: &str,
        text: &str,
        span: Span,
        errors: &mut Vec<Diagnostic>,
    ) -> Option<Self> {
        if text.contains('.') {
            types::parse_float(name, text, span, errors).map(Self::Float)
        } else {
            types::parse_integer(name, text, span, errors).map(Self::Int)
        }
    }

    pub(crate) fn float(self) -> f32 {
        match self {
            Self::Int(value) => value as f32,
            Self::Float(value) => value,
        }
    }

    pub(crate) fn value(self) -> Value {
        match self {
            Self::Int(n) => Value::Int(n),
            Self::Float(n) => Value::Float(n),
        }
    }

    pub(super) fn negate(self, span: Span, errors: &mut Vec<Diagnostic>) -> Option<Self> {
        match self {
            Self::Int(n) => checked(n.checked_neg(), span, errors),
            Self::Float(n) => Some(Self::Float(-n)),
        }
    }

    pub(super) fn binary(
        self,
        op: Operator,
        right: Self,
        span: Span,
        errors: &mut Vec<Diagnostic>,
    ) -> Option<Self> {
        use Operator::*;
        if let (Self::Int(a), Self::Int(b)) = (self, right) {
            match op {
                Add => return checked(a.checked_add(b), span, errors),
                Subtract => return checked(a.checked_sub(b), span, errors),
                Multiply => return checked(a.checked_mul(b), span, errors),
                Divide => {}
            }
        }
        let (a, b) = (self.float(), right.float());
        let value = match op {
            Add => a + b,
            Subtract => a - b,
            Multiply => a * b,
            Divide if b == 0.0 => {
                errors.push(
                    Diagnostic::new(DiagnosticCode::InvalidValue, span, "Division by zero")
                        .with_label("the divisor is zero")
                        .with_help("Use a nonzero divisor."),
                );
                return None;
            }
            Divide => a / b,
        };
        if !value.is_finite() {
            errors.push(range_error(span, "Float overflow"));
        } else if value == 0. && a != 0. && b != 0. && matches!(op, Multiply | Divide) {
            errors.push(range_error(span, "Float underflow"));
        } else {
            return Some(Self::Float(value));
        }
        None
    }
}

fn checked(value: Option<i64>, span: Span, errors: &mut Vec<Diagnostic>) -> Option<Number> {
    if value.is_none() {
        errors.push(range_error(span, "Integer overflow"));
    }
    value.map(Number::Int)
}

fn range_error(span: Span, message: &str) -> Diagnostic {
    Diagnostic::new(DiagnosticCode::InvalidValue, span, message)
        .with_label("result outside the numeric range")
        .with_help("Rescale the operands to keep intermediate results in range.")
}
