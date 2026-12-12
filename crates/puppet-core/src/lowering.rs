//! Bind geometry requirements once, then lower object trees using property slots.
use crate::{
    Node, Primitive, Scene,
    classes::{BOX, DEPTH, HEIGHT, POSITION, WIDTH},
    constraints::Constraint,
    hir::ObjectTree,
    parameter::Requirement,
    registry::{ClassKind, ClassRegistry, ResolvedClass},
    types::Type,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum BindingError {
    UnsupportedClass(&'static str),
    UnhandledProperty {
        class: &'static str,
        property: &'static str,
    },
    IncompatibleBox(&'static str),
}

enum Plan {
    Box {
        position: usize,
        dimensions: [usize; 3],
    },
}

impl Plan {
    fn bind(class: &ResolvedClass) -> Result<Self, BindingError> {
        // Sharing a base class does not imply sharing its geometry.
        if class.name == BOX.name {
            return Self::bind_box(class);
        }
        Err(BindingError::UnsupportedClass(class.name))
    }

    fn bind_box(class: &ResolvedClass) -> Result<Self, BindingError> {
        let invalid = BindingError::IncompatibleBox(class.name);
        let position = class.slot(POSITION.name).ok_or(invalid)?;
        if class.allows_children()
            || class.parameters[position].kind != Type::Vec3
            || matches!(
                class.parameters[position].requirement,
                Requirement::Optional
            )
        {
            return Err(invalid);
        }
        let dimension = |name| {
            let index = class.slot(name).ok_or(invalid)?;
            let parameter = &class.parameters[index];
            if parameter.kind != Type::Float
                || !parameter.constraints.contains(&Constraint::Positive)
                || !parameter.constraints.contains(&Constraint::BoxHalfExtent)
                || !matches!(parameter.requirement, Requirement::Required)
            {
                return Err(invalid);
            }
            Ok(index)
        };
        let dimensions = [
            dimension(WIDTH.name)?,
            dimension(HEIGHT.name)?,
            dimension(DEPTH.name)?,
        ];
        for (index, parameter) in class.parameters.iter().enumerate() {
            if index != position && !dimensions.contains(&index) {
                return Err(BindingError::UnhandledProperty {
                    class: class.name,
                    property: parameter.name,
                });
            }
        }
        Ok(Self::Box {
            position,
            dimensions,
        })
    }
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct RegistryMismatch;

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

    pub fn registry(&self) -> &ClassRegistry {
        &self.registry
    }

    pub fn lower(&self, tree: &ObjectTree) -> Result<Scene, RegistryMismatch> {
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
            match self.plans[instance.class_id.0]
                .as_ref()
                .expect("concrete class")
            {
                Plan::Box {
                    position,
                    dimensions,
                } => {
                    debug_assert!(instance.children.is_empty());
                    nodes.push(Node {
                        name: instance.name.map(str::to_owned),
                        position: value(*position).vec3(),
                        geometry: Primitive::Box {
                            size: dimensions.map(|index| value(index).float()),
                        },
                    });
                }
            }
        }
        Ok(Scene { nodes })
    }
}

#[cfg(test)]
mod tests;
