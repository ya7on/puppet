//! Built-in declarations. All source spellings live here.
use crate::{
    constraints::Constraint,
    parameter::{Parameter, Requirement},
    registry::{Class, ClassKind},
    types::{Type, Value},
};

const OBJECT: Class = Class {
    name: "Object",
    parent: None,
    kind: ClassKind::Abstract,
    parameters: &[],
    children: &[],
};

pub(crate) const POSITION: Parameter = Parameter {
    name: "position",
    kind: Type::Vec3,
    requirement: Requirement::Default(Value::Vec3([0.; 3])),
    constraints: &[],
};

const SPATIAL: Class = Class {
    name: "Spatial",
    parent: Some(OBJECT.name),
    kind: ClassKind::Abstract,
    parameters: &[POSITION],
    children: &[],
};

const PRIMITIVE: Class = Class {
    name: "Primitive",
    parent: Some(SPATIAL.name),
    kind: ClassKind::Abstract,
    parameters: &[],
    children: &[],
};

const fn dimension(name: &'static str) -> Parameter {
    Parameter {
        name,
        kind: Type::Float,
        constraints: &[Constraint::Positive, Constraint::BoxHalfExtent],
        requirement: Requirement::Required,
    }
}

pub(crate) const WIDTH: Parameter = dimension("width");
pub(crate) const HEIGHT: Parameter = dimension("height");
pub(crate) const DEPTH: Parameter = dimension("depth");

pub(crate) const BOX: Class = Class {
    name: "Box",
    parent: Some(PRIMITIVE.name),
    kind: ClassKind::Concrete,
    parameters: &[WIDTH, HEIGHT, DEPTH],
    children: &[],
};

pub(crate) const BUILTINS: &[Class] = &[OBJECT, SPATIAL, PRIMITIVE, BOX];

pub(crate) mod box_help {
    pub const EMPTY: &str = "Add a top-level block such as Box { width: 1 height: 1 depth: 1 }.";
    pub const RENAME: &str = "Rename this box or omit its name.";
    pub const DUPLICATE: &str = "Keep only one declaration of this property in the box.";
    pub const NESTED: &str = "Move the inner block outside the box.";
    pub const PROPERTY: &str = "Use 'width', 'height', 'depth' or 'position' for a box.";
    pub const MISSING_DIMENSION: &str = "Give the missing dimension a positive value in meters.";
}
