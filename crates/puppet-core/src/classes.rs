//! Built-in declarations. All source spellings live here.
use crate::{
    Material,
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

const fn zero_default(name: &'static str) -> Parameter {
    Parameter {
        name,
        kind: Type::Float,
        requirement: Requirement::Default(Value::Float(0.)),
        constraints: &[],
    }
}

const fn scale(name: &'static str) -> Parameter {
    Parameter {
        requirement: Requirement::Default(Value::Float(1.)),
        ..dimension(name)
    }
}

pub(crate) const POSITION: [Parameter; 3] = [
    zero_default("position_x"),
    zero_default("position_y"),
    zero_default("position_z"),
];
pub(crate) const ROTATION: [Parameter; 3] = [
    zero_default("rotation_x"),
    zero_default("rotation_y"),
    zero_default("rotation_z"),
];
pub(crate) const SCALE: [Parameter; 3] = [scale("scale_x"), scale("scale_y"), scale("scale_z")];

pub(crate) const SPATIAL: Class = Class {
    name: "Spatial",
    parent: Some(OBJECT.name),
    kind: ClassKind::Abstract,
    parameters: [POSITION, ROTATION, SCALE].as_flattened(),
    children: &[],
};

pub(crate) const ALBEDO_COLOR: Parameter = Parameter {
    name: "albedo_color",
    kind: Type::Color,
    requirement: Requirement::Default(Value::Color(Material::DEFAULT.albedo_color)),
    constraints: &[],
};

const fn unit_float(name: &'static str, default: f32) -> Parameter {
    Parameter {
        name,
        kind: Type::Float,
        requirement: Requirement::Default(Value::Float(default)),
        constraints: &[
            Constraint::Gte(Value::Float(0.)),
            Constraint::Lte(Value::Float(1.)),
        ],
    }
}

pub(crate) const METALLIC: Parameter = unit_float("metallic", Material::DEFAULT.metallic);
pub(crate) const ROUGHNESS: Parameter = unit_float("roughness", Material::DEFAULT.roughness);

pub(crate) const MATERIAL: Class = Class {
    name: "Material",
    parent: Some(OBJECT.name),
    kind: ClassKind::Concrete,
    parameters: &[ALBEDO_COLOR, METALLIC, ROUGHNESS],
    children: &[],
};

pub(crate) const MATERIAL_REF: Parameter = Parameter {
    name: "material",
    kind: Type::Ref(MATERIAL.name),
    requirement: Requirement::Optional,
    constraints: &[],
};

pub(crate) const PRIMITIVE: Class = Class {
    name: "Primitive",
    parent: Some(SPATIAL.name),
    kind: ClassKind::Abstract,
    parameters: &[MATERIAL_REF],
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

pub(crate) const LEFT_TO_RIGHT: Parameter = unit_float("left_to_right", 0.5);

pub(crate) const PRISM: Class = Class {
    name: "Prism",
    parent: Some(PRIMITIVE.name),
    kind: ClassKind::Concrete,
    parameters: &[WIDTH, HEIGHT, DEPTH, LEFT_TO_RIGHT],
    children: &[],
};

pub(crate) const PLANE: Class = Class {
    name: "Plane",
    parent: Some(PRIMITIVE.name),
    kind: ClassKind::Concrete,
    parameters: &[WIDTH, DEPTH],
    children: &[],
};

const fn cylinder_radius(name: &'static str) -> Parameter {
    Parameter {
        constraints: &[Constraint::Gte(Value::Float(0.))],
        ..dimension(name)
    }
}

pub(crate) const RADIUS_TOP: Parameter = cylinder_radius("radius_top");
pub(crate) const RADIUS_BOTTOM: Parameter = cylinder_radius("radius_bottom");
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

pub(crate) const RADIUS: Parameter = dimension("radius");

pub(crate) const SPHERE: Class = Class {
    name: "Sphere",
    parent: Some(PRIMITIVE.name),
    kind: ClassKind::Concrete,
    parameters: &[RADIUS, SEGMENTS],
    children: &[],
};

pub(crate) const CAPSULE: Class = Class {
    name: "Capsule",
    parent: Some(PRIMITIVE.name),
    kind: ClassKind::Concrete,
    parameters: &[RADIUS, HEIGHT, SEGMENTS],
    children: &[],
};

pub(crate) const RADIUS_INNER: Parameter = dimension("radius_inner");
pub(crate) const RADIUS_OUTER: Parameter = dimension("radius_outer");

pub(crate) const TORUS: Class = Class {
    name: "Torus",
    parent: Some(PRIMITIVE.name),
    kind: ClassKind::Concrete,
    parameters: &[RADIUS_INNER, RADIUS_OUTER, SEGMENTS],
    children: &[],
};

pub(crate) const POINTS: Parameter = Parameter {
    name: "points",
    kind: Type::Array(&Type::Array(&Type::Float)),
    requirement: Requirement::Required,
    constraints: &[],
};

pub(crate) const EXTRUDED_POLYGON: Class = Class {
    name: "ExtrudedPolygon",
    parent: Some(PRIMITIVE.name),
    kind: ClassKind::Concrete,
    parameters: &[POINTS, HEIGHT],
    children: &[],
};

pub(crate) const BUILTINS: &[Class] = &[
    OBJECT,
    SPATIAL,
    PRIMITIVE,
    BOX,
    PLANE,
    CYLINDER,
    SPHERE,
    CAPSULE,
    TORUS,
    PRISM,
    EXTRUDED_POLYGON,
    MATERIAL,
];

pub(crate) mod box_help {
    pub const EMPTY: &str = "Add a top-level block such as Box { width: 1 height: 1 depth: 1 }.";
    pub const DUPLICATE: &str = "Keep only one declaration of this property in the box.";
    pub const NESTED: &str = "Move the inner block outside the box.";
    pub const MISSING_DIMENSION: &str = "Give the missing dimension a positive value in meters.";
}
