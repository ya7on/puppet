//! Parameter declarations, typed values and conversion from source literals.
use puppet_parser::{Diagnostic, ast::Value, span::Spanned};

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
    PositiveVec3 { message: &'static str },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum ParameterValue {
    Vec3([f32; 3]),
}

pub(crate) enum Argument {
    Explicit(Spanned<ParameterValue>),
    Default(ParameterValue),
}

impl Argument {
    pub fn vec3(&self) -> [f32; 3] {
        let ParameterValue::Vec3(vector) = match self {
            Self::Explicit(value) => value.inner,
            Self::Default(value) => *value,
        };
        vector
    }
}

impl ParameterType {
    fn check_component(self, component: f32) -> Result<(), &'static str> {
        match self {
            Self::PositiveVec3 { message } if component * 0.5 <= 0.0 => Err(message),
            Self::Vec3 | Self::PositiveVec3 { .. } => Ok(()),
        }
    }
}

impl Parameter {
    pub fn has_valid_default(&self) -> bool {
        match self.requirement {
            Requirement::Required => true,
            Requirement::Optional(ParameterValue::Vec3(values)) => values
                .into_iter()
                .all(|n| n.is_finite() && self.kind.check_component(n).is_ok()),
        }
    }

    pub fn parse(&self, value: &Spanned<Value>, errors: &mut Vec<Diagnostic>) -> Option<Argument> {
        let elements = match &value.inner {
            Value::Array(elements) if elements.len() == 3 => elements,
            _ => {
                errors.push(Diagnostic::new(
                    "P0406",
                    value.span,
                    format!("'{}' requires an array of three numbers", self.name),
                ));
                return None;
            }
        };
        let mut result = [0.0; 3];
        let before = errors.len();
        for (component, element) in result.iter_mut().zip(elements) {
            match coordinate(element) {
                Ok(value) => {
                    *component = value;
                    if let Err(message) = self.kind.check_component(value) {
                        errors.push(Diagnostic::new("P0409", element.span, message));
                    }
                }
                Err(error) => errors.push(error),
            }
        }
        (errors.len() == before).then_some(Argument::Explicit(Spanned {
            inner: ParameterValue::Vec3(result),
            span: value.span,
        }))
    }
}

fn coordinate(element: &Spanned<Value>) -> Result<f32, Diagnostic> {
    match element.inner {
        Value::Number(number) => {
            let component = number as f32;
            if component.is_finite() && (component != 0.0 || number == 0.0) {
                return Ok(component);
            }
        }
        Value::NumberUnderflow => {}
        _ => {
            return Err(Diagnostic::new(
                "P0407",
                element.span,
                "Expected a numeric component",
            ));
        }
    }
    Err(Diagnostic::new(
        "P0408",
        element.span,
        "Number is outside the GLB coordinate range",
    ))
}
