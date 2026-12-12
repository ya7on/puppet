//! Parameter metadata shared by class resolution and argument validation.
use crate::{
    constraints::Constraint,
    types::{Type, Value},
};

#[derive(Clone, Copy, PartialEq)]
pub(crate) struct Parameter {
    pub name: &'static str,
    pub kind: Type,
    pub requirement: Requirement,
    pub constraints: &'static [Constraint],
}

#[derive(Clone, Copy, PartialEq)]
pub(crate) enum Requirement {
    Required,
    #[cfg_attr(
        not(test),
        expect(dead_code, reason = "no built-in has an optional slot yet")
    )]
    Optional,
    Default(Value),
}

impl Parameter {
    pub fn violation(&self, value: Value) -> Option<Constraint> {
        self.constraints
            .iter()
            .copied()
            .find(|rule| !rule.accepts(value))
    }

    pub fn has_valid_default(&self) -> bool {
        match self.requirement {
            Requirement::Default(value) => {
                value.valid_for(self.kind) && self.violation(value).is_none()
            }
            _ => true,
        }
    }
}
