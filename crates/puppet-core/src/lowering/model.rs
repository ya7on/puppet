//! Resolve explicit exports while the HIR still carries source spans.

use puppet_parser::{Diagnostic, DiagnosticCode, span::Spanned};

use super::{Analysis, Lowering, Plan, subtree::Selection};
use crate::{Scene, hir::ObjectTree, ids::InstanceId, types::Value};

pub(super) struct Spec {
    pub(super) output: String,
    pub(super) root: InstanceId,
    pub(super) clips: Vec<InstanceId>,
}

/// A model declaration tied to the analysis that validated its references.
pub struct Model<'a> {
    spec: &'a Spec,
    analysis: &'a Analysis<'a>,
}

impl Model<'_> {
    pub fn output(&self) -> &str {
        &self.spec.output
    }

    /// Construct only this model, with its own material and node IDs.
    pub fn scene(&self) -> Scene {
        let analysis = self.analysis;
        let clips = self
            .spec
            .clips
            .iter()
            .map(|id| {
                // Motion compilation visits animation declarations in ID order.
                let index = analysis
                    .animations
                    .binary_search_by_key(&id.0, |clip| clip.id.0)
                    .expect("validated animation");
                analysis.animations[index].clone()
            })
            .collect();
        analysis
            .lowering
            .lower(&analysis.tree, &[self.spec.root], clips)
            .expect("tree validated with this registry")
    }
}

impl Analysis<'_> {
    /// Declared model exports in source order.
    pub fn models(&self) -> impl Iterator<Item = Model<'_>> {
        self.exports.models.iter().map(|spec| Model {
            spec,
            analysis: self,
        })
    }
}

impl Lowering {
    pub(super) fn model_root(
        &self,
        tree: &ObjectTree,
        input: Spanned<Value>,
        errors: &mut Vec<Diagnostic>,
    ) -> InstanceId {
        let root = input.inner.reference();
        if !tree
            .subtree_ids(root)
            .any(|index| self.plan(tree[InstanceId(index)].class_id).has_geometry())
        {
            errors.push(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    input.span,
                    "Model input contains no geometry",
                )
                .with_label("empty subtree")
                .with_help("Select a shape or a Spatial containing a shape."),
            );
        }

        root
    }

    pub(super) fn model_clips(
        &self,
        tree: &ObjectTree,
        root: InstanceId,
        list: Option<Value>,
        errors: &mut Vec<Diagnostic>,
    ) -> Vec<InstanceId> {
        let mut selection = Selection::new(tree, root);
        let mut clips = Vec::new();
        if let Some(list) = list {
            for item in tree.elements(list) {
                let clip = item.inner.reference();
                if let Err(error) = selection.include(tree, clip, targets(self, tree, clip)) {
                    errors.push(Diagnostic::new(DiagnosticCode::InvalidValue, item.span, error.to_string())
                        .with_label("invalid model animation")
                        .with_help("List each animation once and target only nodes under the model input."));
                }
                clips.push(clip);
            }
        }

        clips
    }
}

fn targets<'a>(
    lowering: &'a Lowering,
    tree: &'a ObjectTree,
    clip: InstanceId,
) -> impl Iterator<Item = InstanceId> + 'a {
    let Plan::Animation { tracks } = *lowering.plan(tree[clip].class_id) else {
        unreachable!("animation reference")
    };
    tree.elements(tree.explicit(clip, tracks).inner)
        .iter()
        .map(move |item| {
            let id = item.inner.reference();
            let Plan::Track { target, .. } = *lowering.plan(tree[id].class_id) else {
                unreachable!("track reference")
            };
            tree.explicit(id, target).inner.reference()
        })
}
