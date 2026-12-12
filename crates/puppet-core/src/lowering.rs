//! Bind geometry requirements once, then lower object trees using property slots.
use crate::{
    Node, Primitive, Scene,
    classes::{BOX, POSITION, SIZE},
    hir::ObjectTree,
    parameter::{ParameterType, Requirement},
    registry::{ClassKind, ClassRegistry, ResolvedClass},
};

#[derive(Debug, PartialEq, Eq)]
pub(crate) enum BindingError {
    UnsupportedClass(&'static str),
    IncompatibleBox(&'static str),
}

enum Plan {
    Box { position: usize, size: usize },
}

impl Plan {
    fn bind(class: &ResolvedClass) -> Result<Option<Self>, BindingError> {
        if class.kind == ClassKind::Abstract {
            return Ok(None);
        }
        if class.is_a(BOX.name) {
            let invalid = BindingError::IncompatibleBox(class.name);
            let Some(position) = class.slot(POSITION.name) else {
                return Err(invalid);
            };
            let Some(size) = class.slot(SIZE.name) else {
                return Err(invalid);
            };
            let dimensions = &class.parameters[size];
            if class.allows_children()
                || !matches!(class.parameters[position].kind, ParameterType::Vec3)
                || !matches!(dimensions.kind, ParameterType::PositiveVec3 { .. })
                || !matches!(dimensions.requirement, Requirement::Required)
            {
                return Err(invalid);
            }
            return Ok(Some(Self::Box { position, size }));
        }
        Err(BindingError::UnsupportedClass(class.name))
    }
}

pub(crate) struct Lowering {
    plans: Vec<Option<Plan>>,
}

impl Lowering {
    pub fn bind(registry: &ClassRegistry) -> Result<Self, BindingError> {
        let plans = registry
            .classes()
            .iter()
            .map(Plan::bind)
            .collect::<Result<_, _>>()?;
        Ok(Self { plans })
    }

    pub fn lower(&self, tree: &ObjectTree) -> Scene {
        let mut nodes = Vec::with_capacity(tree.roots.len());
        for &id in &tree.roots {
            let instance = &tree[id];
            let properties = tree.properties(id);
            // Validation admits only concrete classes from the bound registry.
            match self.plans[instance.class_id.0]
                .as_ref()
                .expect("concrete class")
            {
                Plan::Box { position, size } => {
                    debug_assert!(instance.children.is_empty());
                    nodes.push(Node {
                        name: instance.name.map(str::to_owned),
                        position: properties[*position].vec3(),
                        geometry: Primitive::Box {
                            size: properties[*size].vec3(),
                        },
                    });
                }
            }
        }
        Scene { nodes }
    }
}

#[cfg(test)]
mod tests;
