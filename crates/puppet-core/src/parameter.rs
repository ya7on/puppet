//! Parameter declarations, typed values and conversion from source literals.
use puppet_parser::{
    Diagnostic, DiagnosticCode,
    ast::Value,
    span::{Span, Spanned},
};

#[derive(Clone, Copy)]
pub(crate) struct Parameter {
    pub name: &'static str,
    pub kind: ParameterType,
    pub requirement: Requirement,
}

#[derive(Clone, Copy)]
pub(crate) enum Requirement {
    Required,
    Optional(ParameterValue),
}

#[derive(Clone, Copy)]
pub(crate) enum ParameterType {
    Vec3,
    PositiveVec3 {
        message: &'static str,
        help: &'static str,
        too_small: &'static str,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ParameterValue {
    Vec3([f32; 3]),
}

#[derive(Debug, PartialEq)]
pub(crate) enum Argument<'doc> {
    Explicit {
        value: ParameterValue,
        span: &'doc Span,
    },
    Default(ParameterValue),
}

impl Argument<'_> {
    pub fn vec3(&self) -> [f32; 3] {
        let ParameterValue::Vec3(vector) = match self {
            Self::Explicit { value, .. } => *value,
            Self::Default(value) => *value,
        };
        vector
    }
}

impl ParameterType {
    fn accepts(self, component: f32) -> bool {
        match self {
            Self::Vec3 => true,
            Self::PositiveVec3 { .. } => component * 0.5 > 0.0,
        }
    }
}

impl Parameter {
    pub fn has_valid_default(&self) -> bool {
        match self.requirement {
            Requirement::Required => true,
            Requirement::Optional(ParameterValue::Vec3(values)) => values
                .into_iter()
                .all(|n| n.is_finite() && self.kind.accepts(n)),
        }
    }

    pub fn parse<'doc>(
        &self,
        value: &'doc Spanned<Value>,
        errors: &mut Vec<Diagnostic>,
    ) -> Option<Argument<'doc>> {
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
                        format!("'{}' requires an array of three numbers", self.name),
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
            if let ParameterType::PositiveVec3 {
                message,
                help,
                too_small,
            } = self.kind
                && !self.kind.accepts(value)
            {
                let error = if value <= 0.0 {
                    Diagnostic::new(DiagnosticCode::InvalidValue, element.span, message)
                        .with_label("expected a positive number")
                        .with_help(help)
                } else {
                    Diagnostic::new(DiagnosticCode::InvalidValue, element.span, too_small)
                        .with_label("half of this dimension rounds to zero")
                        .with_help("Increase this dimension or rescale the model.")
                };
                errors.push(error);
            }
        }
        (errors.len() == before).then_some(Argument::Explicit {
            value: ParameterValue::Vec3(result),
            span: &value.span,
        })
    }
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
