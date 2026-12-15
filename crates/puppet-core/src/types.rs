//! Semantic types, runtime values and literal conversions.
use crate::{Color, ids::InstanceId};
use puppet_parser::{
    Diagnostic, DiagnosticCode,
    ast::Value as Literal,
    span::{Span, Spanned},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Type {
    String,
    Any,
    Float,
    Int,
    Bool,
    Color,
    Ref(&'static str),
    Array(&'static Type),
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Value {
    String(usize),
    Float(f32),
    Int(i64),
    Bool(bool),
    Color(Color),
    Ref(InstanceId),
    Array(usize),
}

impl Value {
    pub fn reference(self) -> InstanceId {
        let Self::Ref(id) = self else {
            unreachable!("bound reference")
        };
        id
    }

    pub fn float(self) -> f32 {
        let Self::Float(n) = self else {
            unreachable!("expected a float slot")
        };
        n
    }

    pub fn boolean(self) -> bool {
        let Self::Bool(b) = self else {
            unreachable!("expected a boolean slot")
        };
        b
    }

    pub fn valid_constant_for(self, kind: Type) -> bool {
        match self {
            Self::Float(n) => kind == Type::Float && n.is_finite(),
            Self::Int(_) => kind == Type::Int,
            Self::Bool(_) => kind == Type::Bool,
            Self::Color(_) => kind == Type::Color,
            // Document-local IDs cannot appear in registry defaults or bounds.
            Self::String(_) | Self::Ref(_) | Self::Array(_) => false,
        }
    }
}

pub(crate) fn boolean(
    name: &str,
    input: &Spanned<Literal>,
    errors: &mut Vec<Diagnostic>,
) -> Option<bool> {
    if let Literal::Identifier(text) = &input.inner
        && let Ok(value) = text.parse::<bool>()
    {
        return Some(value);
    }
    errors.push(
        Diagnostic::new(
            DiagnosticCode::InvalidValue,
            input.span,
            format!("Expected a boolean for '{name}'"),
        )
        .with_label("expected true or false (Bool)")
        .with_help("Write true or false without quotes."),
    );
    None
}

pub(crate) fn color(
    name: &str,
    input: &Spanned<Literal>,
    errors: &mut Vec<Diagnostic>,
) -> Option<Color> {
    if let Literal::Color(rgb) = input.inner {
        return Some(Color(rgb));
    }
    errors.push(
        Diagnostic::new(
            DiagnosticCode::InvalidValue,
            input.span,
            format!("Expected a color for '{name}'"),
        )
        .with_label("expected #RRGGBB")
        .with_help("Write a six-digit color such as #FF0000."),
    );
    None
}

pub(crate) fn integer(
    name: &str,
    input: &Spanned<Literal>,
    errors: &mut Vec<Diagnostic>,
) -> Option<i64> {
    if let Literal::Integer(text) = &input.inner {
        return parse_integer(name, text, input.span, errors);
    }
    errors.push(expected_integer(name, input.span));
    None
}

pub(super) fn expected_integer(name: &str, span: Span) -> Diagnostic {
    Diagnostic::new(
        DiagnosticCode::InvalidValue,
        span,
        format!("'{name}' requires an integer literal or Int expression"),
    )
    .with_label("expected an integer")
    .with_help("Use a whole number or an Int constant. Division produces a Float.")
}

pub(super) fn parse_integer(
    name: &str,
    text: &str,
    span: Span,
    errors: &mut Vec<Diagnostic>,
) -> Option<i64> {
    if let Ok(number) = text.parse() {
        return Some(number);
    }
    errors.push(
        Diagnostic::new(
            DiagnosticCode::InvalidValue,
            span,
            format!("Integer overflow for '{name}'"),
        )
        .with_label("outside the Int range")
        .with_help("Use an integer from -9223372036854775808 to 9223372036854775807."),
    );
    None
}

pub(crate) fn float(
    name: &str,
    input: &Spanned<Literal>,
    errors: &mut Vec<Diagnostic>,
) -> Option<f32> {
    let (Literal::Integer(text) | Literal::Float(text)) = &input.inner else {
        errors.push(
            Diagnostic::new(
                DiagnosticCode::InvalidValue,
                input.span,
                format!("Expected a number for '{name}'"),
            )
            .with_label("expected a number (Float)")
            .with_help("Use a number or check the spelling of the numeric constant."),
        );
        return None;
    };
    parse_float(name, text, input.span, errors)
}

pub(super) fn parse_float(
    name: &str,
    text: &str,
    span: Span,
    errors: &mut Vec<Diagnostic>,
) -> Option<f32> {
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
            span,
            format!("Float {problem} for '{name}'"),
        )
        .with_label(label)
        .with_help("Rescale the value to bring it into range.")
        .with_note("Float values use finite 32-bit floating-point numbers."),
    );
    None
}
