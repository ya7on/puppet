//! Bind geometry requirements once, then lower object trees using property slots.
use puppet_parser::{Diagnostic, Document};

use crate::{
    Node, Primitive, Scene,
    classes::{
        BOX, CYLINDER, DEPTH, HEIGHT, MAX_SEGMENTS, MIN_SEGMENTS, RADIUS_BOTTOM, RADIUS_TOP,
        SEGMENTS, WIDTH, X, Y, Z,
    },
    geometry::{self, Plan},
    hir::ObjectTree,
    parameter::{Parameter, Requirement},
    registry::{ClassId, ClassKind, ClassRegistry, ResolvedClass},
    semantic,
    types::{Type, Value},
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BindingError {
    UnsupportedClass(&'static str),
    UnhandledProperty {
        class: &'static str,
        property: &'static str,
    },
    IncompatiblePrimitive(&'static str),
}

impl Plan {
    fn bind(class: &ResolvedClass) -> Result<Self, BindingError> {
        // Sharing a base class does not imply sharing its geometry.
        if class.name == BOX.name {
            return Self::bind_box(class);
        }
        if class.name == CYLINDER.name {
            return Self::bind_cylinder(class);
        }
        Err(BindingError::UnsupportedClass(class.name))
    }

    fn bind_box(class: &ResolvedClass) -> Result<Self, BindingError> {
        let (coordinates, dimensions) = bind_slots(class, [WIDTH.name, HEIGHT.name, DEPTH.name])?;
        if !dimensions
            .iter()
            .all(|&index| is_length(&class.parameters[index]))
        {
            return Err(BindingError::IncompatiblePrimitive(class.name));
        }
        Ok(Self::Box {
            coordinates,
            dimensions,
        })
    }

    fn bind_cylinder(class: &ResolvedClass) -> Result<Self, BindingError> {
        let (coordinates, [radius_top, radius_bottom, height, segments]) = bind_slots(
            class,
            [
                RADIUS_TOP.name,
                RADIUS_BOTTOM.name,
                HEIGHT.name,
                SEGMENTS.name,
            ],
        )?;
        if !is_length(&class.parameters[height])
            || !is_radius(&class.parameters[radius_top])
            || !is_radius(&class.parameters[radius_bottom])
            || !is_segment_count(&class.parameters[segments])
        {
            return Err(BindingError::IncompatiblePrimitive(class.name));
        }
        Ok(Self::Cylinder {
            coordinates,
            radius_top,
            radius_bottom,
            height,
            segments,
        })
    }
}

fn is_length(parameter: &Parameter) -> bool {
    parameter.kind == Type::Float
        && matches!(parameter.requirement, Requirement::Required)
        && geometry::allows_extent(parameter.constraints)
}

// Numeric bounds describe a single interval. Check its endpoints and the
// adjacent values so equivalent strict and inclusive bounds bind alike.
fn is_radius(parameter: &Parameter) -> bool {
    let accepts = |r| parameter.violation(Value::Float(r)).is_none();
    parameter.kind == Type::Float
        && matches!(parameter.requirement, Requirement::Required)
        && accepts(0.)
        && accepts(f32::MAX)
        && !accepts(0.0_f32.next_down())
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

/// Resolve by name so inherited properties and reordered declarations work alike.
fn bind_slots<const N: usize>(
    class: &ResolvedClass,
    names: [&str; N],
) -> Result<([usize; 3], [usize; N]), BindingError> {
    let invalid = BindingError::IncompatiblePrimitive(class.name);
    if class.allows_children() {
        return Err(invalid);
    }
    let coordinate = |name| {
        let index = class.slot(name).ok_or(invalid)?;
        let parameter = &class.parameters[index];
        if parameter.kind != Type::Float || matches!(parameter.requirement, Requirement::Optional) {
            return Err(invalid);
        }
        Ok(index)
    };
    let coordinates = [
        coordinate(X.name)?,
        coordinate(Y.name)?,
        coordinate(Z.name)?,
    ];
    let mut slots = [0; N];
    for (slot, name) in slots.iter_mut().zip(names) {
        *slot = class.slot(name).ok_or(invalid)?;
    }
    for (index, parameter) in class.parameters.iter().enumerate() {
        if !coordinates.contains(&index) && !slots.contains(&index) {
            return Err(BindingError::UnhandledProperty {
                class: class.name,
                property: parameter.name,
            });
        }
    }
    Ok((coordinates, slots))
}

#[derive(Debug, PartialEq, Eq)]
struct RegistryMismatch;

pub(crate) struct Lowering {
    registry: ClassRegistry,
    plans: Vec<Option<Plan>>,
}

impl Lowering {
    pub fn bind(registry: ClassRegistry) -> Result<Self, BindingError> {
        Self::bind_with(registry, Plan::bind)
    }

    fn bind_with(
        registry: ClassRegistry,
        bind_plan: fn(&ResolvedClass) -> Result<Plan, BindingError>,
    ) -> Result<Self, BindingError> {
        let mut plans = Vec::with_capacity(registry.classes().len());
        for class in registry.classes() {
            let plan = match class.kind {
                ClassKind::Abstract => None,
                ClassKind::Concrete => Some(bind_plan(class)?),
            };
            plans.push(plan);
        }
        Ok(Self { registry, plans })
    }

    fn plan(&self, id: ClassId) -> &Plan {
        self.plans[id.0].as_ref().expect("concrete class")
    }

    pub fn analyze(&self, document: &Document) -> Result<Scene, Vec<Diagnostic>> {
        let tree = self.validate(document)?;
        Ok(self
            .lower(&tree)
            .expect("tree validated with this registry"))
    }

    fn validate<'doc>(
        &'doc self,
        document: &'doc Document,
    ) -> Result<ObjectTree<'doc>, Vec<Diagnostic>> {
        semantic::validate(
            document,
            &self.registry,
            |class, index, value, span| {
                self.plan(class.id).validate_argument(
                    index,
                    class.parameters[index].name,
                    value,
                    span,
                )
            },
            |class, slots, errors| {
                self.plan(class.id)
                    .validate_instance(|index| slots[index].value, errors)
            },
        )
    }

    fn lower(&self, tree: &ObjectTree) -> Result<Scene, RegistryMismatch> {
        // Class IDs and property slots are meaningful only in the original registry.
        if !std::ptr::eq(tree.registry(), &self.registry) {
            return Err(RegistryMismatch);
        }
        let mut nodes = Vec::with_capacity(tree.roots.len());
        for &id in &tree.roots {
            let instance = &tree[id];
            let properties = tree.properties(id);
            let value = |index: usize| properties[index].expect("bound property").value();
            // Validation admits only concrete classes from the bound registry.
            let (coordinates, geometry) = match self.plan(instance.class_id) {
                Plan::Box {
                    coordinates,
                    dimensions,
                } => (
                    coordinates,
                    Primitive::Box {
                        size: dimensions.map(|index| value(index).float()),
                    },
                ),
                Plan::Cylinder {
                    coordinates,
                    radius_top,
                    radius_bottom,
                    height,
                    segments,
                } => (
                    coordinates,
                    Primitive::Cylinder {
                        radius_top: value(*radius_top).float(),
                        radius_bottom: value(*radius_bottom).float(),
                        height: value(*height).float(),
                        segments: geometry::segment_count(value(*segments)),
                    },
                ),
            };
            debug_assert!(instance.children.is_empty());
            nodes.push(Node {
                name: instance.name.map(str::to_owned),
                position: coordinates.map(|index| value(index).float()),
                geometry,
            });
        }
        Ok(Scene { nodes })
    }
}

#[cfg(test)]
mod tests;
