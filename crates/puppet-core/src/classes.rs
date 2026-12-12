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

const fn coordinate(name: &'static str) -> Parameter {
    Parameter {
        name,
        kind: Type::Float,
        requirement: Requirement::Default(Value::Float(0.)),
        constraints: &[],
    }
}

pub(crate) const X: Parameter = coordinate("x");
pub(crate) const Y: Parameter = coordinate("y");
pub(crate) const Z: Parameter = coordinate("z");

const SPATIAL: Class = Class {
    name: "Spatial",
    parent: Some(OBJECT.name),
    kind: ClassKind::Abstract,
    parameters: &[X, Y, Z],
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
        constraints: &[Constraint::Gt(Value::Float(0.))],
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

const fn radius(name: &'static str) -> Parameter {
    Parameter {
        constraints: &[Constraint::Gte(Value::Float(0.))],
        ..dimension(name)
    }
}

pub(crate) const RADIUS_TOP: Parameter = radius("radius_top");
pub(crate) const RADIUS_BOTTOM: Parameter = radius("radius_bottom");
pub(crate) const MIN_SEGMENTS: i64 = 3;
pub(crate) const MAX_SEGMENTS: i64 = 256;
pub(crate) const SEGMENTS: Parameter = Parameter {
    name: "segments",
    kind: Type::Int,
    requirement: Requirement::Default(Value::Int(32)),
    constraints: &[
        Constraint::Gte(Value::Int(MIN_SEGMENTS)),
        Constraint::Lte(Value::Int(MAX_SEGMENTS)),
    ],
};

pub(crate) const CYLINDER: Class = Class {
    name: "Cylinder",
    parent: Some(PRIMITIVE.name),
    kind: ClassKind::Concrete,
    parameters: &[RADIUS_TOP, RADIUS_BOTTOM, HEIGHT, SEGMENTS],
    children: &[],
};

pub(crate) const BUILTINS: &[Class] = &[OBJECT, SPATIAL, PRIMITIVE, BOX, CYLINDER];

pub(crate) mod box_help {
    pub const EMPTY: &str = "Add a top-level block such as Box { width: 1 height: 1 depth: 1 }.";
    pub const RENAME: &str = "Rename this box or omit its name.";
    pub const DUPLICATE: &str = "Keep only one declaration of this property in the box.";
    pub const NESTED: &str = "Move the inner block outside the box.";
    pub const PROPERTY: &str = "Use 'width', 'height', 'depth', 'x', 'y' or 'z' for a box.";
    pub const MISSING_DIMENSION: &str = "Give the missing dimension a positive value in meters.";
}
