//! Lower resolved objects into scene nodes and their shared resources.
mod model;
mod motion;
mod plan;
mod resource;
mod scene;
mod subtree;

pub use model::Model;
pub use resource::{Resource, Texture};
pub use subtree::SubtreeError;

use crate::{
    MaterialTextures, Primitive, Scene, diagnostics, geometry,
    hir::ObjectTree,
    ids::{ClassId, InstanceId},
    lint,
    registry::{ClassRegistry, ResolvedClass},
    semantic,
    types::Value,
};
use plan::{BindingError, Plan};
use puppet_parser::{Diagnostic, Document};
use typed_index_collections::TiVec;

#[derive(Debug, PartialEq, Eq)]
struct RegistryMismatch;

enum Samples {
    Collect,
    Discard,
}

pub(crate) struct Lowering {
    registry: ClassRegistry,
    plans: TiVec<ClassId, Plan>,
}

/// Inputs for file validation, including maps on unused materials.
#[derive(Debug)]
pub struct CheckReport {
    pub warnings: Vec<Diagnostic>,
    pub textures: Vec<MaterialTextures>,
    pub outputs: Vec<String>,
    pub generated: Vec<(String, puppet_texture::Size)>,
}

/// A validated document and its non-fatal diagnostics.
pub struct Analysis<'doc> {
    lowering: &'doc Lowering,
    tree: ObjectTree<'doc>,
    warnings: Vec<Diagnostic>,
    animations: Vec<motion::Motion>,
    exports: resource::Exports,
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

    /// Texture inputs in declaration order, including unused materials.
    pub fn material_textures(&self) -> impl Iterator<Item = MaterialTextures> + '_ {
        self.lowering.material_textures(&self.tree)
    }

    /// Build the scene only when the caller needs geometry.
    pub fn into_scene(self) -> Scene {
        self.lowering
            .lower(&self.tree, &self.tree.roots, self.animations)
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
            .map(bind_plan)
            .collect::<Result<_, _>>()?;
        Ok(Self { registry, plans })
    }

    fn plan(&self, id: ClassId) -> &Plan {
        &self.plans[id]
    }

    pub fn analyze<'doc>(
        &'doc self,
        document: &'doc Document,
    ) -> Result<Analysis<'doc>, Vec<Diagnostic>> {
        let analysis = self.compile(document, Samples::Collect)?;
        analysis.require_outputs(document)?;
        Ok(analysis)
    }

    pub fn analyze_scene<'doc>(
        &'doc self,
        document: &'doc Document,
    ) -> Result<Analysis<'doc>, Vec<Diagnostic>> {
        let analysis = self.compile(document, Samples::Collect)?;
        if !analysis
            .tree
            .ids()
            .any(|id| self.plan(analysis.tree[id].class_id).has_geometry())
        {
            let names: Vec<_> = self
                .registry
                .classes()
                .filter(|class| self.plan(class.id).has_geometry())
                .map(|class| class.name)
                .collect();
            return Err(vec![diagnostics::missing_geometry(document, &names)]);
        }
        Ok(analysis)
    }

    pub fn check(&self, document: &Document) -> Result<Vec<Diagnostic>, Vec<Diagnostic>> {
        let analysis = self.compile(document, Samples::Discard)?;
        analysis.require_outputs(document)?;
        Ok(analysis.warnings)
    }

    pub fn check_with_textures(&self, document: &Document) -> Result<CheckReport, Vec<Diagnostic>> {
        let analysis = self.compile(document, Samples::Discard)?;
        analysis.require_outputs(document)?;
        Ok(CheckReport {
            textures: analysis.material_textures().collect(),
            generated: analysis
                .generated_textures()
                .map(|(name, size)| (name.to_owned(), size))
                .collect(),
            outputs: analysis
                .resources()
                .map(|item| item.output().to_owned())
                .collect(),
            warnings: analysis.warnings,
        })
    }

    fn material_textures(&self, tree: &ObjectTree) -> impl Iterator<Item = MaterialTextures> {
        tree.ids().filter_map(|id| {
            let Plan::Material { textures, .. } = self.plan(tree[id].class_id) else {
                return None;
            };
            Some(MaterialTextures::read(tree, id, *textures))
        })
    }

    fn compile<'doc>(
        &'doc self,
        document: &'doc Document,
        samples: Samples,
    ) -> Result<Analysis<'doc>, Vec<Diagnostic>> {
        let tree = self.validate(document)?;
        let mut animations = Vec::new();
        let output = match samples {
            Samples::Collect => Some(&mut animations),
            Samples::Discard => None,
        };
        motion::compile(self, &tree, output)?;
        let exports = resource::collect(self, &tree)?;
        Ok(Analysis {
            lowering: self,
            warnings: lint::run(&tree),
            tree,
            animations,
            exports,
        })
    }

    fn validate<'doc>(
        &'doc self,
        document: &'doc Document,
    ) -> Result<ObjectTree<'doc>, Vec<Diagnostic>> {
        semantic::validate(
            document,
            &self.registry,
            |class, index, value, tree| match self.plan(class.id) {
                Plan::Primitive { geometry, .. } => {
                    geometry.validate_argument(index, class.parameters[index].name, value, tree)
                }
                Plan::Resource { output }
                | Plan::Model { output, .. }
                | Plan::Texture { output, .. }
                    if index == *output =>
                {
                    resource::validate_output(tree.string(value.inner), value.span)
                }
                Plan::Material { textures, .. }
                    if textures.contains(&index) && tree.string(value.inner).trim().is_empty() =>
                {
                    Some(diagnostics::empty_texture(value.span))
                }
                _ => None,
            },
            |class, slots, errors| {
                if let Plan::Primitive { geometry, .. } = self.plan(class.id) {
                    geometry.validate_instance(|index| slots[index].value, errors);
                }
            },
        )
    }

    fn lower(
        &self,
        tree: &ObjectTree,
        roots: &[InstanceId],
        animations: Vec<motion::Motion>,
    ) -> Result<Scene, RegistryMismatch> {
        // Class IDs and property slots are meaningful only in the original registry.
        if !std::ptr::eq(tree.registry(), &self.registry) {
            return Err(RegistryMismatch);
        }
        Ok(scene::build(self, tree, roots, animations))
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
                size: dimensions.map(length).into(),
            },
            Self::Prism {
                dimensions,
                left_to_right,
            } => Primitive::Prism {
                size: dimensions.map(length).into(),
                left_to_right: value(left_to_right).float(),
            },
            Self::Plane { dimensions } => Primitive::Plane {
                size: dimensions.map(length).into(),
            },
            Self::Round {
                radius,
                height,
                segments,
                smooth_faces,
            } => {
                let radius = value(radius).float();
                let segments = geometry::segment_count(value(segments));
                let smooth_faces = value(smooth_faces).boolean();
                match height {
                    Some(slot) => Primitive::Capsule {
                        radius,
                        height: value(slot).float(),
                        segments,
                        smooth_faces,
                    },
                    None => Primitive::Sphere {
                        radius,
                        segments,
                        smooth_faces,
                    },
                }
            }
            Self::Torus {
                radius_inner,
                radius_outer,
                segments,
                smooth_faces,
            } => Primitive::Torus {
                radius_inner: value(radius_inner).float(),
                radius_outer: value(radius_outer).float(),
                segments: geometry::segment_count(value(segments)),
                smooth_faces: value(smooth_faces).boolean(),
            },
            Self::Cylinder {
                radius_top,
                radius_bottom,
                height,
                segments,
                smooth_faces,
            } => Primitive::Cylinder {
                radius_top: value(radius_top).float(),
                radius_bottom: value(radius_bottom).float(),
                height: value(height).float(),
                segments: geometry::segment_count(value(segments)),
                smooth_faces: value(smooth_faces).boolean(),
            },
        }
    }
}

#[cfg(test)]
mod tests;
