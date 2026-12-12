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

pub(crate) mod box_help {
    pub const EMPTY: &str = "Add a top-level box such as box { size: [1, 1, 1] }.";
    pub const RENAME: &str = "Rename this box or omit its name.";
    pub const DUPLICATE: &str = "Keep only one declaration of this property in the box.";
    pub const UNKNOWN_BLOCK: &str = "Use the lowercase block type 'box'.";
    pub const NESTED: &str = "Move the inner block outside the box.";
    pub const PROPERTY: &str = "Use 'size' or 'position' for a box.";
    pub const MISSING_SIZE: &str = "Add a size such as size: [1, 1, 1] inside this box.";
}
