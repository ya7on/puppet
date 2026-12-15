//! Resolve property slots once for each class.
use crate::{
    classes::{
        ALBEDO_COLOR, ALBEDO_TEXTURE, ANIMATION, BOX, CAPSULE, CYLINDER, DEPTH, EXTRUDED_POLYGON,
        HEIGHT, KEYS, LEFT_TO_RIGHT, MATERIAL, MATERIAL_REF, MAX_SEGMENTS, METALLIC,
        METALLIC_TEXTURE, MIN_SEGMENTS, OBJECT, PARAMETER, PLANE, POINTS, POSITION, PRISM, RADIUS,
        RADIUS_BOTTOM, RADIUS_INNER, RADIUS_OUTER, RADIUS_TOP, ROTATION, ROUGHNESS,
        ROUGHNESS_TEXTURE, SCALE, SEGMENTS, SMOOTH_FACES, SPATIAL, SPHERE, TARGET, TORUS, TRACK,
        TRACKS, WIDTH,
    },
    classes::{
        ANIMATIONS, BLEND, BLEND_A, BLEND_B, CELL_SCALE, FACTOR, MIX, MODEL, MODEL_INPUT, NOISE,
        OUTPUT, PIXEL_HEIGHT, PIXEL_WIDTH, RESOURCE, SEED, TEXTURE, TEXTURE_INPUT, TEXTURE_NODE,
        WHITE_NOISE,
    },
    geometry,
    parameter::{Parameter, Requirement},
    registry::ResolvedClass,
    types::{Type, Value},
};

pub(super) struct PrimitiveSlots {
    pub transform: TransformSlots,
    pub material: Option<usize>,
}

pub(super) struct TransformSlots {
    pub position: [usize; 3],
    pub rotation: [usize; 3],
    pub scale: [usize; 3],
}

#[derive(Clone, Copy)]
pub(super) enum SourcePlan {
    Black,
    WhiteNoise {
        seed: usize,
        scale: usize,
    },
    Blend {
        a: usize,
        b: usize,
        factor: Option<usize>,
    },
}

pub(super) enum Plan {
    Resource {
        output: usize,
    },
    Texture {
        output: usize,
        input: usize,
        width: usize,
        height: usize,
    },
    Source(SourcePlan),
    Model {
        output: usize,
        input: usize,
        animations: usize,
    },
    Object,
    Spatial(TransformSlots),
    Animation {
        tracks: usize,
    },
    Track {
        target: usize,
        parameter: usize,
        keys: usize,
    },
    Material {
        albedo: usize,
        metallic: usize,
        roughness: usize,
        textures: [usize; 3],
    },
    Primitive {
        slots: PrimitiveSlots,
        geometry: geometry::Plan,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BindingError {
    UnsupportedClass(&'static str),
    UnhandledProperty {
        class: &'static str,
        property: &'static str,
    },
    IncompatibleGroup(&'static str),
    IncompatibleMaterial,
    IncompatibleResource(&'static str),
    IncompatibleAnimation(&'static str),
    IncompatiblePrimitive(&'static str),
}

impl SourcePlan {
    fn bind(class: &ResolvedClass) -> Result<Self, BindingError> {
        let invalid = BindingError::IncompatibleResource(class.name);
        if class.name == TEXTURE_NODE.name {
            bind_exact(class, [], invalid)?;
            return Ok(Self::Black);
        }
        if class.name == NOISE.name {
            bind_exact(class, [SEED], invalid)?;
            return Ok(Self::Black);
        }
        if class.name == WHITE_NOISE.name {
            let [seed, scale] = bind_exact(class, [SEED, CELL_SCALE], invalid)?;
            return Ok(Self::WhiteNoise { seed, scale });
        }
        if class.name == BLEND.name {
            let [a, b] = bind_exact(class, [BLEND_A, BLEND_B], invalid)?;
            return Ok(Self::Blend { a, b, factor: None });
        }
        if class.name == MIX.name {
            let [a, b, factor] = bind_exact(class, [BLEND_A, BLEND_B, FACTOR], invalid)?;
            return Ok(Self::Blend {
                a,
                b,
                factor: Some(factor),
            });
        }
        Err(BindingError::UnsupportedClass(class.name))
    }
}

impl Plan {
    pub(super) fn has_geometry(&self) -> bool {
        matches!(self, Self::Primitive { .. })
    }

    pub(super) fn bind(class: &ResolvedClass) -> Result<Self, BindingError> {
        if class.is_a(TEXTURE_NODE.name) {
            return SourcePlan::bind(class).map(Self::Source);
        }
        let resource = BindingError::IncompatibleResource(class.name);
        if class.name == RESOURCE.name {
            let [output] = bind_exact(class, [OUTPUT], resource)?;
            return Ok(Self::Resource { output });
        }
        if class.name == TEXTURE.name {
            let [output, input, width, height] = bind_exact(
                class,
                [OUTPUT, TEXTURE_INPUT, PIXEL_WIDTH, PIXEL_HEIGHT],
                resource,
            )?;
            return Ok(Self::Texture {
                output,
                input,
                width,
                height,
            });
        }
        if class.name == MODEL.name {
            let [output, input, animations] =
                bind_exact(class, [OUTPUT, MODEL_INPUT, ANIMATIONS], resource)?;
            return Ok(Self::Model {
                output,
                input,
                animations,
            });
        }
        let invalid = BindingError::IncompatibleAnimation(class.name);
        if class.name == ANIMATION.name {
            let [tracks] = bind_exact(class, [TRACKS], invalid)?;
            return Ok(Self::Animation { tracks });
        }
        if class.name == TRACK.name {
            let [target, parameter, keys] = bind_exact(class, [TARGET, PARAMETER, KEYS], invalid)?;
            return Ok(Self::Track {
                target,
                parameter,
                keys,
            });
        }
        if class.name == OBJECT.name {
            ensure_handled(class, |_| false)?;
            return Ok(Self::Object);
        }
        if class.name == SPATIAL.name {
            let transform =
                TransformSlots::bind(class, BindingError::IncompatibleGroup(class.name))?;
            ensure_handled(class, |index| transform.contains(index))?;
            return Ok(Self::Spatial(transform));
        }
        // Sharing a base class does not imply sharing its geometry.
        if class.name == BOX.name {
            return Self::bind_box(class);
        }
        if class.name == PRISM.name {
            return Self::bind_prism(class);
        }
        if class.name == PLANE.name {
            return Self::bind_plane(class);
        }
        if class.name == EXTRUDED_POLYGON.name {
            return Self::bind_extruded_polygon(class);
        }
        if class.name == CYLINDER.name {
            return Self::bind_cylinder(class);
        }
        if class.name == SPHERE.name || class.name == CAPSULE.name {
            return Self::bind_round(class);
        }
        if class.name == TORUS.name {
            return Self::bind_torus(class);
        }
        if class.name == MATERIAL.name {
            return Self::bind_material(class);
        }
        Err(BindingError::UnsupportedClass(class.name))
    }

    fn bind_plane(class: &ResolvedClass) -> Result<Self, BindingError> {
        let (slots, dimensions) = bind_dimensions(class, [WIDTH.name, DEPTH.name])?;
        Ok(Self::Primitive {
            slots,
            geometry: geometry::Plan::Plane { dimensions },
        })
    }

    fn bind_extruded_polygon(class: &ResolvedClass) -> Result<Self, BindingError> {
        let (slots, [points, height]) = bind_slots(class, [POINTS.name, HEIGHT.name])?;
        if class.parameters[points] != POINTS || !is_length(&class.parameters[height]) {
            return Err(BindingError::IncompatiblePrimitive(class.name));
        }
        Ok(Self::Primitive {
            slots,
            geometry: geometry::Plan::ExtrudedPolygon { points, height },
        })
    }

    fn bind_material(class: &ResolvedClass) -> Result<Self, BindingError> {
        let invalid = BindingError::IncompatibleMaterial;
        let parameters = [
            ALBEDO_COLOR,
            METALLIC,
            ROUGHNESS,
            ALBEDO_TEXTURE,
            METALLIC_TEXTURE,
            ROUGHNESS_TEXTURE,
        ];
        let [albedo, metallic, roughness, base_map, metal_map, rough_map] =
            bind_exact(class, parameters, invalid)?;
        Ok(Self::Material {
            albedo,
            metallic,
            roughness,
            textures: [base_map, metal_map, rough_map],
        })
    }

    pub(super) fn bind_box(class: &ResolvedClass) -> Result<Self, BindingError> {
        let (slots, dimensions) = bind_dimensions(class, [WIDTH.name, HEIGHT.name, DEPTH.name])?;
        Ok(Self::Primitive {
            slots,
            geometry: geometry::Plan::Box { dimensions },
        })
    }

    fn bind_prism(class: &ResolvedClass) -> Result<Self, BindingError> {
        let (slots, [width, height, depth, left_to_right]) = bind_slots(
            class,
            [WIDTH.name, HEIGHT.name, DEPTH.name, LEFT_TO_RIGHT.name],
        )?;
        let dimensions = [width, height, depth];
        if !dimensions.iter().all(|&i| is_length(&class.parameters[i]))
            || class.parameters[left_to_right] != LEFT_TO_RIGHT
        {
            return Err(BindingError::IncompatiblePrimitive(class.name));
        }
        Ok(Self::Primitive {
            slots,
            geometry: geometry::Plan::Prism {
                dimensions,
                left_to_right,
            },
        })
    }

    fn bind_round(class: &ResolvedClass) -> Result<Self, BindingError> {
        let (slots, radius, height, segments, smooth_faces) = if class.name == CAPSULE.name {
            let (slots, [radius, height, segments, smooth_faces]) = bind_slots(
                class,
                [RADIUS.name, HEIGHT.name, SEGMENTS.name, SMOOTH_FACES.name],
            )?;
            (slots, radius, Some(height), segments, smooth_faces)
        } else {
            let (slots, [radius, segments, smooth_faces]) =
                bind_slots(class, [RADIUS.name, SEGMENTS.name, SMOOTH_FACES.name])?;
            (slots, radius, None, segments, smooth_faces)
        };
        if !is_radius(&class.parameters[radius], 0.0_f32.next_up())
            || height.is_some_and(|index| !is_length(&class.parameters[index]))
            || !is_segment_count(&class.parameters[segments])
            || class.parameters[smooth_faces] != SMOOTH_FACES
        {
            return Err(BindingError::IncompatiblePrimitive(class.name));
        }
        Ok(Self::Primitive {
            slots,
            geometry: geometry::Plan::Round {
                radius,
                height,
                segments,
                smooth_faces,
            },
        })
    }

    fn bind_torus(class: &ResolvedClass) -> Result<Self, BindingError> {
        let (slots, [radius_inner, radius_outer, segments, smooth_faces]) = bind_slots(
            class,
            [
                RADIUS_INNER.name,
                RADIUS_OUTER.name,
                SEGMENTS.name,
                SMOOTH_FACES.name,
            ],
        )?;
        if ![radius_inner, radius_outer]
            .into_iter()
            .all(|i| is_radius(&class.parameters[i], 0.0_f32.next_up()))
            || !is_segment_count(&class.parameters[segments])
            || class.parameters[smooth_faces] != SMOOTH_FACES
        {
            return Err(BindingError::IncompatiblePrimitive(class.name));
        }
        Ok(Self::Primitive {
            slots,
            geometry: geometry::Plan::Torus {
                radius_inner,
                radius_outer,
                segments,
                smooth_faces,
            },
        })
    }

    fn bind_cylinder(class: &ResolvedClass) -> Result<Self, BindingError> {
        let (slots, [radius_top, radius_bottom, height, segments, smooth_faces]) = bind_slots(
            class,
            [
                RADIUS_TOP.name,
                RADIUS_BOTTOM.name,
                HEIGHT.name,
                SEGMENTS.name,
                SMOOTH_FACES.name,
            ],
        )?;
        if !is_length(&class.parameters[height])
            || !is_radius(&class.parameters[radius_top], 0.)
            || !is_radius(&class.parameters[radius_bottom], 0.)
            || !is_segment_count(&class.parameters[segments])
            || class.parameters[smooth_faces] != SMOOTH_FACES
        {
            return Err(BindingError::IncompatiblePrimitive(class.name));
        }
        Ok(Self::Primitive {
            slots,
            geometry: geometry::Plan::Cylinder {
                radius_top,
                radius_bottom,
                height,
                segments,
                smooth_faces,
            },
        })
    }
}

fn bind_dimensions<const N: usize>(
    class: &ResolvedClass,
    names: [&str; N],
) -> Result<(PrimitiveSlots, [usize; N]), BindingError> {
    let (slots, dimensions) = bind_slots(class, names)?;
    if !dimensions
        .iter()
        .all(|&index| is_length(&class.parameters[index]))
    {
        return Err(BindingError::IncompatiblePrimitive(class.name));
    }
    Ok((slots, dimensions))
}

fn is_length(parameter: &Parameter) -> bool {
    parameter.kind == Type::Float
        && matches!(parameter.requirement, Requirement::Required)
        && geometry::allows_extent(parameter.constraints)
}

// Numeric bounds describe a single interval. Check its endpoints and the
// adjacent values so equivalent strict and inclusive bounds bind alike.
fn is_radius(parameter: &Parameter, minimum: f32) -> bool {
    let accepts = |r| parameter.violation(Value::Float(r)).is_none();
    parameter.kind == Type::Float
        && matches!(parameter.requirement, Requirement::Required)
        && accepts(minimum)
        && accepts(f32::MAX)
        && !accepts(minimum.next_down())
}

fn is_segment_count(parameter: &Parameter) -> bool {
    let accepts = |n| parameter.violation(Value::Int(n)).is_none();
    parameter.kind == Type::Int
        && parameter.requirement == SEGMENTS.requirement
        && accepts(MIN_SEGMENTS)
        && accepts(MAX_SEGMENTS)
        && !accepts(MIN_SEGMENTS - 1)
        && !accepts(MAX_SEGMENTS + 1)
}

impl PrimitiveSlots {
    fn bind(class: &ResolvedClass) -> Result<Self, BindingError> {
        let invalid = BindingError::IncompatiblePrimitive(class.name);
        let material = class.slot(MATERIAL_REF.name);
        if let Some(index) = material
            && class.parameters[index] != MATERIAL_REF
        {
            return Err(invalid);
        }
        Ok(Self {
            transform: TransformSlots::bind(class, invalid)?,
            material,
        })
    }
}

impl TransformSlots {
    fn contains(&self, index: usize) -> bool {
        self.position.contains(&index)
            || self.rotation.contains(&index)
            || self.scale.contains(&index)
    }

    fn bind(class: &ResolvedClass, invalid: BindingError) -> Result<Self, BindingError> {
        Ok(Self {
            position: bind_parameters(class, POSITION, invalid)?,
            rotation: bind_parameters(class, ROTATION, invalid)?,
            scale: bind_parameters(class, SCALE, invalid)?,
        })
    }
}

fn bind_parameters<const N: usize>(
    class: &ResolvedClass,
    parameters: [Parameter; N],
    invalid: BindingError,
) -> Result<[usize; N], BindingError> {
    let mut indices = [0; N];
    for (index, expected) in indices.iter_mut().zip(parameters) {
        *index = class.slot(expected.name).ok_or(invalid)?;
        if class.parameters[*index] != expected {
            return Err(invalid);
        }
    }
    Ok(indices)
}

/// Resolve by name so inherited properties and reordered declarations work alike.
fn bind_slots<const N: usize>(
    class: &ResolvedClass,
    names: [&str; N],
) -> Result<(PrimitiveSlots, [usize; N]), BindingError> {
    let invalid = BindingError::IncompatiblePrimitive(class.name);
    let common = PrimitiveSlots::bind(class)?;
    let mut geometry = [0; N];
    for (slot, name) in geometry.iter_mut().zip(names) {
        *slot = class.slot(name).ok_or(invalid)?;
    }
    ensure_handled(class, |index| {
        common.material == Some(index)
            || common.transform.contains(index)
            || geometry.contains(&index)
    })?;
    Ok((common, geometry))
}

fn bind_exact<const N: usize>(
    class: &ResolvedClass,
    parameters: [Parameter; N],
    invalid: BindingError,
) -> Result<[usize; N], BindingError> {
    let indices = bind_parameters(class, parameters, invalid)?;
    ensure_handled(class, |index| indices.contains(&index))?;
    Ok(indices)
}

fn ensure_handled(
    class: &ResolvedClass,
    handles: impl Fn(usize) -> bool,
) -> Result<(), BindingError> {
    for (index, parameter) in class.parameters.iter().enumerate() {
        if !handles(index) {
            return Err(BindingError::UnhandledProperty {
                class: class.name,
                property: parameter.name,
            });
        }
    }
    Ok(())
}
