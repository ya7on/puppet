//! Built-in declarations. All source spellings live here.
use crate::{
    parameter::{Parameter, ParameterType, ParameterValue, Requirement},
    registry::{Class, ClassKind},
};

const OBJECT: Class = Class {
    name: "object",
    parent: None,
    kind: ClassKind::Abstract,
    parameters: &[],
    children: &[],
};

pub(crate) const POSITION: Parameter = Parameter {
    name: "position",
    kind: ParameterType::Vec3,
    requirement: Requirement::Optional(ParameterValue::Vec3([0.; 3])),
};

const SPATIAL: Class = Class {
    name: "spatial",
    parent: Some(OBJECT.name),
    kind: ClassKind::Abstract,
    parameters: &[POSITION],
    children: &[],
};

const PRIMITIVE: Class = Class {
    name: "primitive",
    parent: Some(SPATIAL.name),
    kind: ClassKind::Abstract,
    parameters: &[],
    children: &[],
};

pub(crate) const SIZE: Parameter = Parameter {
    name: "size",
    kind: ParameterType::PositiveVec3 {
        message: "Box dimensions must be positive",
        help: "Use a positive size and change 'position' to move the box.",
        too_small: "Box dimension is too small to halve",
    },
    requirement: Requirement::Required,
};

pub(crate) const BOX: Class = Class {
    name: "box",
    parent: Some(PRIMITIVE.name),
    kind: ClassKind::Concrete,
    parameters: &[SIZE],
    children: &[],
};

pub(crate) const BUILTINS: &[Class] = &[OBJECT, SPATIAL, PRIMITIVE, BOX];
