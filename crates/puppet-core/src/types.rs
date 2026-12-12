//! Convert syntax directly to the representation selected by the declaration.
use puppet_parser::{Diagnostic, DiagnosticCode, ast::Value as Literal, span::Spanned};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Type {
    Float,
    Int,
    Vec3,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Value {
    Float(f32),
    Int(i64),
    Vec3([f32; 3]),
}

impl Value {
    pub fn vec3(self) -> [f32; 3] {
        let Self::Vec3(v) = self else {
            unreachable!("expected a vector slot")
        };
        v
    }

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
            Self::Vec3(v) => kind == Type::Vec3 && v.into_iter().all(f32::is_finite),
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
            Self::Float => float(name, input, None, errors).map(Value::Float),
            Self::Int => integer(name, input, errors).map(Value::Int),
            Self::Vec3 => vector(name, input, errors).map(Value::Vec3),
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

fn float(
    name: &str,
    input: &Spanned<Literal>,
    component: Option<usize>,
    errors: &mut Vec<Diagnostic>,
) -> Option<f32> {
    let target = || match component {
        Some(index) => format!("component {} of '{name}'", index + 1),
        None => format!("'{name}'"),
    };
    let (Literal::Integer(text) | Literal::Float(text)) = &input.inner else {
        errors.push(
            Diagnostic::new(
                DiagnosticCode::InvalidValue,
                input.span,
                format!("Expected a number for {}", target()),
            )
            .with_label("expected a number (Float)")
            .with_help("Replace the identifier or array with a number."),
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
            format!("Float {problem} for {}", target()),
        )
        .with_label(label)
        .with_help("Rescale the value to bring it into range.")
        .with_note("Float values use finite 32-bit floating-point numbers."),
    );
    None
}

fn vector(name: &str, input: &Spanned<Literal>, errors: &mut Vec<Diagnostic>) -> Option<[f32; 3]> {
    let items = match &input.inner {
        Literal::Array(items) if items.len() == 3 => items,
        other => {
            let label = match other {
                Literal::Array(items) => format!("expected 3 components, found {}", items.len()),
                _ => "expected an array".to_owned(),
            };
            errors.push(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    input.span,
                    format!("'{name}' requires an array of three numbers"),
                )
                .with_label(label)
                .with_help("Write three numbers in brackets, for example [1, 2, 3]."),
            );
            return None;
        }
    };
    let mut result = [0.0; 3];
    let before = errors.len();
    for (index, item) in items.iter().enumerate() {
        if let Some(n) = float(name, item, Some(index), errors) {
            result[index] = n;
        }
    }
    (errors.len() == before).then_some(result)
}
