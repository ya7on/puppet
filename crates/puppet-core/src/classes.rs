//! Built-in declarations. All source spellings live here.
use crate::{
    Material,
    constraints::Constraint,
    parameter::{Parameter, Requirement},
    registry::Class,
    types::{Type, Value},
};

pub(crate) const OBJECT: Class = Class {
    is_abstract: false,
    name: "Object",
    parent: None,
    parameters: &[],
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
    is_abstract: false,
    name: "Spatial",
    parent: Some(OBJECT.name),
    parameters: [POSITION, ROTATION, SCALE].as_flattened(),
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

const fn texture(name: &'static str) -> Parameter {
    Parameter {
        name,
        kind: Type::String,
        requirement: Requirement::Optional,
        constraints: &[],
    }
}

pub(crate) const ALBEDO_TEXTURE: Parameter = texture("albedo_texture");
pub(crate) const METALLIC_TEXTURE: Parameter = texture("metallic_texture");
pub(crate) const ROUGHNESS_TEXTURE: Parameter = texture("roughness_texture");

pub(crate) const MATERIAL: Class = Class {
    is_abstract: false,
    name: "Material",
    parent: Some(OBJECT.name),
    parameters: &[
        ALBEDO_COLOR,
        METALLIC,
        ROUGHNESS,
        ALBEDO_TEXTURE,
        METALLIC_TEXTURE,
        ROUGHNESS_TEXTURE,
    ],
};

pub(crate) const MATERIAL_REF: Parameter = Parameter {
    name: "material",
    kind: Type::Ref(MATERIAL.name),
    requirement: Requirement::Optional,
    constraints: &[],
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
    is_abstract: false,
    name: "Box",
    parent: Some(SPATIAL.name),
    parameters: &[MATERIAL_REF, WIDTH, HEIGHT, DEPTH],
};

pub(crate) const LEFT_TO_RIGHT: Parameter = unit_float("left_to_right", 0.5);

pub(crate) const PRISM: Class = Class {
    is_abstract: false,
    name: "Prism",
    parent: Some(SPATIAL.name),
    parameters: &[MATERIAL_REF, WIDTH, HEIGHT, DEPTH, LEFT_TO_RIGHT],
};

pub(crate) const PLANE: Class = Class {
    is_abstract: false,
    name: "Plane",
    parent: Some(SPATIAL.name),
    parameters: &[MATERIAL_REF, WIDTH, DEPTH],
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
    is_abstract: false,
    name: "Cylinder",
    parent: Some(SPATIAL.name),
    parameters: &[MATERIAL_REF, RADIUS_TOP, RADIUS_BOTTOM, HEIGHT, SEGMENTS],
};

pub(crate) const RADIUS: Parameter = dimension("radius");

pub(crate) const SPHERE: Class = Class {
    is_abstract: false,
    name: "Sphere",
    parent: Some(SPATIAL.name),
    parameters: &[MATERIAL_REF, RADIUS, SEGMENTS],
};

pub(crate) const CAPSULE: Class = Class {
    is_abstract: false,
    name: "Capsule",
    parent: Some(SPATIAL.name),
    parameters: &[MATERIAL_REF, RADIUS, HEIGHT, SEGMENTS],
};

pub(crate) const RADIUS_INNER: Parameter = dimension("radius_inner");
pub(crate) const RADIUS_OUTER: Parameter = dimension("radius_outer");

pub(crate) const TORUS: Class = Class {
    is_abstract: false,
    name: "Torus",
    parent: Some(SPATIAL.name),
    parameters: &[MATERIAL_REF, RADIUS_INNER, RADIUS_OUTER, SEGMENTS],
};

pub(crate) const POINTS: Parameter = Parameter {
    name: "points",
    kind: Type::Array(&Type::Array(&Type::Float)),
    requirement: Requirement::Required,
    constraints: &[],
};

pub(crate) const EXTRUDED_POLYGON: Class = Class {
    is_abstract: false,
    name: "ExtrudedPolygon",
    parent: Some(SPATIAL.name),
    parameters: &[MATERIAL_REF, POINTS, HEIGHT],
};

const fn required(name: &'static str, kind: Type) -> Parameter {
    Parameter {
        name,
        kind,
        requirement: Requirement::Required,
        constraints: &[],
    }
}

pub(crate) const TARGET: Parameter = required("target", Type::Ref(OBJECT.name));
pub(crate) const PARAMETER: Parameter = required("parameter", Type::String);
pub(crate) const KEYS: Parameter = required("keys", Type::Array(&Type::Array(&Type::Any)));
pub(crate) const TRACK: Class = Class {
    is_abstract: false,
    name: "Track",
    parent: Some(OBJECT.name),
    parameters: &[TARGET, PARAMETER, KEYS],
};

pub(crate) const TRACKS: Parameter = required("tracks", Type::Array(&Type::Ref(TRACK.name)));
pub(crate) const ANIMATION: Class = Class {
    is_abstract: false,
    name: "Animation",
    parent: Some(OBJECT.name),
    parameters: &[TRACKS],
};

pub(crate) const OUTPUT: Parameter = required("output", Type::String);
pub(crate) const RESOURCE: Class = Class {
    is_abstract: true,
    name: "Resource",
    parent: Some(OBJECT.name),
    parameters: &[OUTPUT],
};

pub(crate) const MODEL_INPUT: Parameter = required("input", Type::Ref(SPATIAL.name));
pub(crate) const ANIMATIONS: Parameter = Parameter {
    name: "animations",
    kind: Type::Array(&Type::Ref(ANIMATION.name)),
    requirement: Requirement::Optional,
    constraints: &[],
};
pub(crate) const MODEL: Class = Class {
    is_abstract: false,
    name: "Model",
    parent: Some(RESOURCE.name),
    parameters: &[MODEL_INPUT, ANIMATIONS],
};

pub(crate) const TEXTURE_NODE: Class = Class {
    is_abstract: true,
    name: "TextureNode",
    parent: Some(OBJECT.name),
    parameters: &[],
};

pub(crate) const SEED: Parameter = Parameter {
    name: "seed",
    kind: Type::Int,
    requirement: Requirement::Default(Value::Int(0)),
    constraints: &[],
};
pub(crate) const NOISE: Class = Class {
    is_abstract: true,
    name: "Noise",
    parent: Some(TEXTURE_NODE.name),
    parameters: &[SEED],
};

pub(crate) const CELL_SCALE: Parameter = Parameter {
    name: "scale",
    requirement: Requirement::Default(Value::Int(256)),
    constraints: &[
        Constraint::Gt(Value::Int(0)),
        Constraint::Lte(Value::Int(puppet_texture::MAX_SCALE)),
    ],
    kind: Type::Int,
};
pub(crate) const WHITE_NOISE: Class = Class {
    is_abstract: false,
    name: "WhiteNoise",
    parent: Some(NOISE.name),
    parameters: &[CELL_SCALE],
};

pub(crate) const TEXTURE_INPUT: Parameter = required("input", Type::Ref(TEXTURE_NODE.name));
pub(crate) const PIXEL_WIDTH: Parameter = Parameter {
    name: "width",
    kind: Type::Int,
    requirement: Requirement::Default(Value::Int(512)),
    constraints: &[
        Constraint::Gt(Value::Int(0)),
        Constraint::Lte(Value::Int(puppet_texture::MAX_DIMENSION)),
    ],
};
pub(crate) const PIXEL_HEIGHT: Parameter = Parameter {
    name: "height",
    ..PIXEL_WIDTH
};
pub(crate) const TEXTURE: Class = Class {
    is_abstract: false,
    name: "Texture",
    parent: Some(RESOURCE.name),
    parameters: &[TEXTURE_INPUT, PIXEL_WIDTH, PIXEL_HEIGHT],
};

pub(crate) const BLEND_A: Parameter = required("a", Type::Ref(TEXTURE_NODE.name));
pub(crate) const BLEND_B: Parameter = required("b", Type::Ref(TEXTURE_NODE.name));
pub(crate) const BLEND: Class = Class {
    is_abstract: true,
    name: "Blend",
    parent: Some(TEXTURE_NODE.name),
    parameters: &[BLEND_A, BLEND_B],
};

pub(crate) const FACTOR: Parameter = unit_float("factor", 0.5);
pub(crate) const MIX: Class = Class {
    is_abstract: false,
    name: "Mix",
    parent: Some(BLEND.name),
    parameters: &[FACTOR],
};

pub(crate) const BUILTINS: &[Class] = &[
    OBJECT,
    SPATIAL,
    BOX,
    PLANE,
    CYLINDER,
    SPHERE,
    CAPSULE,
    TORUS,
    PRISM,
    EXTRUDED_POLYGON,
    MATERIAL,
    ANIMATION,
    TRACK,
    RESOURCE,
    MODEL,
    TEXTURE_NODE,
    NOISE,
    WHITE_NOISE,
    TEXTURE,
    BLEND,
    MIX,
];

pub(crate) mod box_help {
    pub const EMPTY: &str = "Add a shape such as Box { width: 1 height: 1 depth: 1 }.";
    pub const DUPLICATE: &str = "Keep only one declaration of this property in the box.";
    pub const MISSING_DIMENSION: &str = "Give the missing dimension a positive value in meters.";
}
