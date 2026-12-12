//! Lower resolved objects into scene nodes and their shared resources.
mod plan;

use std::collections::HashMap;

use crate::{
    Material, MaterialId, Node, NodeContent, NodeId, Primitive, Scene, Transform, diagnostics,
    geometry,
    hir::ObjectTree,
    ids::{ClassId, InstanceId},
    lint,
    registry::{ClassRegistry, ResolvedClass},
    semantic,
    types::Value,
};
use plan::{BindingError, Plan};
use puppet_parser::{Diagnostic, Document};

#[derive(Debug, PartialEq, Eq)]
struct RegistryMismatch;

pub(crate) struct Lowering {
    registry: ClassRegistry,
    plans: Vec<Plan>,
}

/// A validated document and its non-fatal diagnostics.
pub struct Analysis<'doc> {
    lowering: &'doc Lowering,
    tree: ObjectTree<'doc>,
    warnings: Vec<Diagnostic>,
}

impl std::fmt::Debug for Analysis<'_> {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Analysis")
            .field("roots", &self.tree.roots)
            .field("warnings", &self.warnings)
            .finish_non_exhaustive()
    }
}

impl Analysis<'_> {
    /// Source warnings in declaration order.
    pub fn warnings(&self) -> &[Diagnostic] {
        &self.warnings
    }

    /// Build the scene only when the caller needs geometry.
    pub fn into_scene(self) -> Scene {
        self.lowering
            .lower(&self.tree)
            .expect("tree validated with this registry")
    }
}

impl Lowering {
    pub fn bind(registry: ClassRegistry) -> Result<Self, BindingError> {
        Self::bind_with(registry, Plan::bind)
    }

    fn bind_with(
        registry: ClassRegistry,
        bind_plan: fn(&ResolvedClass) -> Result<Plan, BindingError>,
    ) -> Result<Self, BindingError> {
        let plans = registry
            .classes()
            .iter()
            .map(bind_plan)
            .collect::<Result<_, _>>()?;
        Ok(Self { registry, plans })
    }

    fn plan(&self, id: ClassId) -> &Plan {
        &self.plans[id.0]
    }

    pub fn analyze<'doc>(
        &'doc self,
        document: &'doc Document,
    ) -> Result<Analysis<'doc>, Vec<Diagnostic>> {
        let tree = self.validate(document)?;
        if !tree
            .ids()
            .any(|id| self.plan(tree[id].class_id).has_geometry())
        {
            let names: Vec<_> = self
                .registry
                .classes()
                .iter()
                .filter(|class| self.plan(class.id).has_geometry())
                .map(|class| class.name)
                .collect();
            return Err(vec![diagnostics::missing_geometry(document, &names)]);
        }
        let warnings = lint::run(&tree);
        Ok(Analysis {
            lowering: self,
            tree,
            warnings,
        })
    }

    fn validate<'doc>(
        &'doc self,
        document: &'doc Document,
    ) -> Result<ObjectTree<'doc>, Vec<Diagnostic>> {
        semantic::validate(
            document,
            &self.registry,
            |class, index, value, tree| {
                let Plan::Primitive { geometry, .. } = self.plan(class.id) else {
                    return None;
                };
                geometry.validate_argument(index, class.parameters[index].name, value, tree)
            },
            |class, slots, errors| {
                if let Plan::Primitive { geometry, .. } = self.plan(class.id) {
                    geometry.validate_instance(|index| slots[index].value, errors);
                }
            },
        )
    }

    fn lower(&self, tree: &ObjectTree) -> Result<Scene, RegistryMismatch> {
        // Class IDs and property slots are meaningful only in the original registry.
        if !std::ptr::eq(tree.registry(), &self.registry) {
            return Err(RegistryMismatch);
        }
        let mut nodes = Vec::with_capacity(tree.roots.len());
        // None is the shared default. Named materials keep their declaration identity.
        let mut materials = Vec::new();
        let mut ids = HashMap::new();
        for id in tree.ids() {
            let instance = &tree[id];
            let properties = tree.properties(id);
            let value = |index: usize| properties[index].expect("bound property").value();
            let (transform, content) = match self.plan(instance.class_id) {
                Plan::Object | Plan::Material { .. } => continue,
                Plan::Spatial(slots) => (slots, NodeContent::Empty),
                Plan::Primitive { slots, geometry } => {
                    let target = slots
                        .material
                        .and_then(|slot| properties[slot])
                        .map(|argument| {
                            let Value::Ref(id) = argument.value() else {
                                unreachable!("bound material reference")
                            };
                            id
                        });
                    let material = *ids.entry(target).or_insert_with(|| {
                        let index = MaterialId(materials.len());
                        materials.push(match target {
                            Some(id) => self.material(tree, id),
                            None => Material::DEFAULT,
                        });
                        index
                    });
                    (
                        &slots.transform,
                        NodeContent::Geometry {
                            geometry: geometry.lower(value, tree),
                            material,
                        },
                    )
                }
            };
            let component = |index| value(index).float();
            nodes.push(Node {
                name: instance.name.map(str::to_owned),
                transform: Transform {
                    position: transform.position.map(component),
                    rotation: transform.rotation.map(component),
                    scale: transform.scale.map(component),
                },
                children: Vec::new(),
                content,
            });
        }
        let roots = (0..nodes.len()).map(NodeId).collect();
        Ok(Scene {
            roots,
            nodes,
            materials,
        })
    }

    fn material(&self, tree: &ObjectTree, id: InstanceId) -> Material {
        let instance = &tree[id];
        let Plan::Material {
            albedo,
            metallic,
            roughness,
        } = self.plan(instance.class_id)
        else {
            unreachable!("validated material target")
        };
        let properties = tree.properties(id);
        let value = |slot: &usize| properties[*slot].expect("bound material property").value();
        let Value::Color(albedo_color) = value(albedo) else {
            unreachable!("bound color type")
        };
        Material {
            name: instance.name.map(str::to_owned),
            albedo_color,
            metallic: value(metallic).float(),
            roughness: value(roughness).float(),
        }
    }
}

impl geometry::Plan {
    fn lower(&self, value: impl Fn(usize) -> Value, tree: &ObjectTree) -> Primitive {
        let length = |index| value(index).float();
        match *self {
            Self::ExtrudedPolygon { points, height } => Primitive::ExtrudedPolygon {
                points: geometry::polygon::points(tree, value(points))
                    .expect("validated coordinate pairs"),
                height: length(height),
            },
            Self::Box { dimensions } => Primitive::Box {
                size: dimensions.map(length),
            },
            Self::Prism {
                dimensions,
                left_to_right,
            } => Primitive::Prism {
                size: dimensions.map(length),
                left_to_right: value(left_to_right).float(),
            },
            Self::Plane { dimensions } => Primitive::Plane {
                size: dimensions.map(length),
            },
            Self::Round {
                radius,
                height,
                segments,
            } => {
                let radius = value(radius).float();
                let segments = geometry::segment_count(value(segments));
                match height {
                    Some(slot) => Primitive::Capsule {
                        radius,
                        height: value(slot).float(),
                        segments,
                    },
                    None => Primitive::Sphere { radius, segments },
                }
            }
            Self::Torus {
                radius_inner,
                radius_outer,
                segments,
            } => Primitive::Torus {
                radius_inner: value(radius_inner).float(),
                radius_outer: value(radius_outer).float(),
                segments: geometry::segment_count(value(segments)),
            },
            Self::Cylinder {
                radius_top,
                radius_bottom,
                height,
                segments,
            } => Primitive::Cylinder {
                radius_top: value(radius_top).float(),
                radius_bottom: value(radius_bottom).float(),
                height: value(height).float(),
                segments: geometry::segment_count(value(segments)),
            },
        }
    }
}

#[cfg(test)]
mod tests;
