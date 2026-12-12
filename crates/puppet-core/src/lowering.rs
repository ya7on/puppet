//! Bind geometry requirements once, then lower object trees using property slots.
use puppet_parser::{Diagnostic, Document};

use crate::{
    Node, Primitive, Scene,
    classes::{BOX, DEPTH, HEIGHT, WIDTH, X, Y, Z},
    geometry::{self, Plan},
    hir::ObjectTree,
    parameter::Requirement,
    registry::{ClassId, ClassKind, ClassRegistry, ResolvedClass},
    semantic,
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
        if class.allows_children() {
            return Err(invalid);
        }
        let float_slot = |name| {
            let index = class.slot(name).ok_or(invalid)?;
            let parameter = &class.parameters[index];
            if parameter.kind != Type::Float
                || matches!(parameter.requirement, Requirement::Optional)
            {
                return Err(invalid);
            }
            Ok(index)
        };
        let coordinates = [
            float_slot(X.name)?,
            float_slot(Y.name)?,
            float_slot(Z.name)?,
        ];
        let dimension = |name| {
            let index = float_slot(name)?;
            let parameter = &class.parameters[index];
            if !matches!(parameter.requirement, Requirement::Required)
                || !geometry::allows_box_extent(parameter.constraints)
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
            if !coordinates.contains(&index) && !dimensions.contains(&index) {
                return Err(BindingError::UnhandledProperty {
                    class: class.name,
                    property: parameter.name,
                });
            }
        }
        Ok(Self::Box {
            coordinates,
            dimensions,
        })
    }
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
        semantic::validate(document, &self.registry, |class, index, value, span| {
            self.plan(class.id)
                .validate_argument(index, class.parameters[index].name, value, span)
        })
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
            match self.plan(instance.class_id) {
                Plan::Box {
                    coordinates,
                    dimensions,
                } => {
                    debug_assert!(instance.children.is_empty());
                    nodes.push(Node {
                        name: instance.name.map(str::to_owned),
                        position: coordinates.map(|index| value(index).float()),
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
