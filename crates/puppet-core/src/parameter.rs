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
    PositiveNumber,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ParameterValue {
    Number(f32),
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
    fn value(&self) -> ParameterValue {
        match self {
            Self::Explicit { value, .. } | Self::Default(value) => *value,
        }
    }

    pub fn vec3(&self) -> [f32; 3] {
        let ParameterValue::Vec3(vector) = self.value() else {
            unreachable!("expected a vector slot")
        };
        vector
    }

    pub fn number(&self) -> f32 {
        let ParameterValue::Number(number) = self.value() else {
            unreachable!("expected a number slot")
        };
        number
    }
}

// The mesh extends half a dimension to either side of the center.
fn valid_dimension(value: f32) -> bool {
    value.is_finite() && value * 0.5 > 0.0
}

impl Parameter {
    pub fn has_valid_default(&self) -> bool {
        let Requirement::Optional(default) = self.requirement else {
            return true;
        };
        match (self.kind, default) {
            (ParameterType::Vec3, ParameterValue::Vec3(values)) => {
                values.into_iter().all(f32::is_finite)
            }
            (ParameterType::PositiveNumber, ParameterValue::Number(value)) => {
                valid_dimension(value)
            }
            _ => false,
        }
    }

    pub fn parse<'doc>(
        &self,
        value: &'doc Spanned<Value>,
        errors: &mut Vec<Diagnostic>,
    ) -> Option<Argument<'doc>> {
        let parsed = match self.kind {
            ParameterType::Vec3 => self.parse_vector(value, errors)?,
            ParameterType::PositiveNumber => self.parse_dimension(value, errors)?,
        };
        Some(Argument::Explicit {
            value: parsed,
            span: &value.span,
        })
    }

    fn parse_dimension(
        &self,
        value: &Spanned<Value>,
        errors: &mut Vec<Diagnostic>,
    ) -> Option<ParameterValue> {
        let number = coordinate(self.name, value, errors)?;
        if valid_dimension(number) {
            return Some(ParameterValue::Number(number));
        }
        let error = if number <= 0.0 {
            Diagnostic::new(
                DiagnosticCode::InvalidValue,
                value.span,
                format!("'{}' must be positive", self.name),
            )
            .with_label("expected a positive number")
            .with_help("Use a positive length in meters.")
        } else {
            Diagnostic::new(
                DiagnosticCode::InvalidValue,
                value.span,
                format!("'{}' is too small to halve", self.name),
            )
            .with_label("half of this dimension rounds to zero")
            .with_help("Increase this dimension or rescale the model.")
        };
        errors.push(error);
        None
    }

    fn parse_vector(
        &self,
        value: &Spanned<Value>,
        errors: &mut Vec<Diagnostic>,
    ) -> Option<ParameterValue> {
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
            if let Some(value) = coordinate(self.name, element, errors) {
                *component = value;
            }
        }
        (errors.len() == before).then_some(ParameterValue::Vec3(result))
    }
}

fn coordinate(name: &str, element: &Spanned<Value>, errors: &mut Vec<Diagnostic>) -> Option<f32> {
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
                    format!("Expected a number for '{name}'"),
                )
                .with_label("expected a number")
                .with_help("Replace the identifier or array with a number."),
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
