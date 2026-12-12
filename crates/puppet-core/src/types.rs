//! Convert syntax directly to the representation selected by the declaration.
use puppet_parser::{Diagnostic, DiagnosticCode, ast::Value as Literal, span::Spanned};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Type {
    Float,
    Int,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Value {
    Float(f32),
    Int(i64),
}

impl Value {
    pub fn float(self) -> f32 {
        let Self::Float(n) = self else {
            unreachable!("expected a float slot")
        };
        n
    }

    pub fn valid_for(self, kind: Type) -> bool {
        match self {
            Self::Float(n) => kind == Type::Float && n.is_finite(),
            Self::Int(_) => kind == Type::Int,
        }
    }
}

impl Type {
    pub fn convert(
        self,
        name: &str,
        input: &Spanned<Literal>,
        errors: &mut Vec<Diagnostic>,
    ) -> Option<Value> {
        match self {
            Self::Float => float(name, input, errors).map(Value::Float),
            Self::Int => integer(name, input, errors).map(Value::Int),
        }
    }
}

fn integer(name: &str, input: &Spanned<Literal>, errors: &mut Vec<Diagnostic>) -> Option<i64> {
    let error = if let Literal::Integer(text) = &input.inner {
        if let Ok(number) = text.parse() {
            return Some(number);
        }
        Diagnostic::new(
            DiagnosticCode::InvalidValue,
            input.span,
            format!("Integer overflow for '{name}'"),
        )
        .with_label("outside the Int range")
        .with_help("Use an integer from -9223372036854775808 to 9223372036854775807.")
    } else {
        Diagnostic::new(
            DiagnosticCode::InvalidValue,
            input.span,
            format!("'{name}' requires an integer literal (Int)"),
        )
        .with_label("expected an integer")
        .with_help("Write a whole number without a decimal point.")
    };
    errors.push(error);
    None
}

fn float(name: &str, input: &Spanned<Literal>, errors: &mut Vec<Diagnostic>) -> Option<f32> {
    let (Literal::Integer(text) | Literal::Float(text)) = &input.inner else {
        errors.push(
            Diagnostic::new(
                DiagnosticCode::InvalidValue,
                input.span,
                format!("Expected a number for '{name}'"),
            )
            .with_label("expected a number (Float)")
            .with_help("Replace the identifier with a number."),
        );
        return None;
    };
    // Parsing via f64 would round some values twice, including near underflow.
    let (problem, label) = match text.parse::<f32>() {
        Ok(0.0) if text.bytes().any(|b| matches!(b, b'1'..=b'9')) => {
            ("underflow", "rounds to zero")
        }
        Ok(n) if n.is_finite() => return Some(n),
        _ => ("overflow", "magnitude is too large"),
    };
    errors.push(
        Diagnostic::new(
            DiagnosticCode::InvalidValue,
            input.span,
            format!("Float {problem} for '{name}'"),
        )
        .with_label(label)
        .with_help("Rescale the value to bring it into range.")
        .with_note("Float values use finite 32-bit floating-point numbers."),
    );
    None
}
