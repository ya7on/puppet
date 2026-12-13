//! Resolve explicit exports while the HIR still carries source spans.
use std::collections::HashSet;

use puppet_parser::{
    Diagnostic, DiagnosticCode, Document,
    span::{Span, Spanned},
};

use super::{Analysis, Lowering, Plan, subtree::Selection};
use crate::{Scene, hir::ObjectTree, ids::InstanceId, types::Value};

pub(super) struct Spec {
    pub(super) output: String,
    root: InstanceId,
    clips: Vec<InstanceId>,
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
        self.models.iter().map(|spec| Model {
            spec,
            analysis: self,
        })
    }

    pub(super) fn require_outputs(&self, document: &Document) -> Result<(), Vec<Diagnostic>> {
        if self.models.is_empty() {
            let span = document.blocks.first().map_or(
                Span {
                    context: document.source,
                    start: 0,
                    end: 0,
                },
                |block| block.kind.span,
            );
            return Err(vec![
                Diagnostic::new(
                    DiagnosticCode::MissingDeclaration,
                    span,
                    "Expected at least one Model",
                )
                .with_label("no output declared")
                .with_help(
                    "Name a shape or Spatial and add Model { input: part output: \"part.glb\" }.",
                ),
            ]);
        }
        Ok(())
    }
}

pub(super) fn collect(
    lowering: &Lowering,
    tree: &ObjectTree,
) -> Result<Vec<Spec>, Vec<Diagnostic>> {
    let mut models = Vec::new();
    let mut errors = Vec::new();
    let mut outputs = Outputs::default();
    for id in tree.ids() {
        let Plan::Model {
            output,
            input,
            animations,
        } = *lowering.plan(tree[id].class_id)
        else {
            continue;
        };
        let output = outputs.read(tree, tree.explicit(id, output), &mut errors);
        let root = lowering.model_root(tree, tree.explicit(id, input), &mut errors);
        let list = tree.properties(id)[animations].map(|a| a.value());
        let clips = lowering.model_clips(tree, root, list, &mut errors);
        models.push(Spec {
            output: output.to_owned(),
            root,
            clips,
        });
    }
    if errors.is_empty() {
        Ok(models)
    } else {
        Err(errors)
    }
}

#[derive(Default)]
struct Outputs<'a>(HashSet<&'a str>);

impl<'a> Outputs<'a> {
    fn read(
        &mut self,
        tree: &'a ObjectTree,
        path: Spanned<Value>,
        errors: &mut Vec<Diagnostic>,
    ) -> &'a str {
        let output = tree.string(path.inner);
        if output.trim().is_empty()
            || output.contains('\0')
            || std::path::Path::new(output).has_root()
        {
            errors.push(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    path.span,
                    "Invalid output path",
                )
                .with_label("expected a relative file path")
                .with_help("Use a filename relative to the source directory."),
            );
        } else if !self.0.insert(output) {
            errors.push(
                Diagnostic::new(
                    DiagnosticCode::InvalidValue,
                    path.span,
                    format!("Duplicate output '{output}'"),
                )
                .with_label("output already declared")
                .with_help("Choose a unique output path for each resource."),
            );
        }

        output
    }
}

impl Lowering {
    fn model_root(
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

    fn model_clips(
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
