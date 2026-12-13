//! Resolve all resource outputs together and expose them in bake order.
use puppet_parser::{
    Diagnostic, DiagnosticCode, Document,
    span::{Span, Spanned},
};
use puppet_texture::{RgbImage, Size, WhiteNoise};
use std::collections::HashSet;

use super::{Analysis, Lowering, Model, Plan, model};
use crate::{hir::ObjectTree, ids::InstanceId, types::Value};

#[derive(Default)]
pub(super) struct Exports {
    pub(super) models: Vec<model::Spec>,
    textures: Vec<Texture>,
}

/// A validated image recipe. No pixels are allocated during analysis.
pub struct Texture {
    output: String,
    size: Size,
    source: WhiteNoise,
}

impl Texture {
    pub fn output(&self) -> &str {
        &self.output
    }
    pub fn size(&self) -> Size {
        self.size
    }
    pub fn render(&self) -> RgbImage {
        self.source.render(self.size)
    }
}

/// An export in the current document.
pub enum Resource<'a> {
    Texture(&'a Texture),
    Model(Model<'a>),
}

impl Resource<'_> {
    pub fn output(&self) -> &str {
        match self {
            Self::Texture(texture) => texture.output(),
            Self::Model(model) => model.output(),
        }
    }
}

impl Analysis<'_> {
    /// Generate images before models, in declaration order within each group.
    pub fn resources(&self) -> impl Iterator<Item = Resource<'_>> {
        self.exports
            .textures
            .iter()
            .map(Resource::Texture)
            .chain(self.models().map(Resource::Model))
    }

    pub(super) fn require_outputs(&self, document: &Document) -> Result<(), Vec<Diagnostic>> {
        if self.exports.models.is_empty() && self.exports.textures.is_empty() {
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
                    "Expected at least one Model or Texture",
                )
                .with_label("no output declared")
                .with_help("Declare a Model for a spatial subtree or a Texture for an image."),
            ]);
        }
        Ok(())
    }
}

pub(super) fn collect(lowering: &Lowering, tree: &ObjectTree) -> Result<Exports, Vec<Diagnostic>> {
    let mut exports = Exports::default();
    let mut errors = Vec::new();
    let mut outputs = Outputs::default();
    for id in tree.ids() {
        match *lowering.plan(tree[id].class_id) {
            Plan::Model {
                output,
                input,
                animations,
            } => {
                let output = outputs.read(tree, tree.explicit(id, output), &mut errors);
                let root = lowering.model_root(tree, tree.explicit(id, input), &mut errors);
                let list = tree.properties(id)[animations].map(|a| a.value());
                let clips = lowering.model_clips(tree, root, list, &mut errors);
                exports.models.push(model::Spec {
                    output: output.to_owned(),
                    root,
                    clips,
                });
            }
            Plan::Texture {
                output,
                input,
                width,
                height,
            } => {
                let output = outputs.read(tree, tree.explicit(id, output), &mut errors);
                let source = tree.explicit(id, input).inner.reference();
                let size = Size::new(integer(tree, id, width), integer(tree, id, height))
                    .expect("validated image dimensions");
                exports.textures.push(Texture {
                    output: output.to_owned(),
                    size,
                    source: noise(lowering, tree, source),
                });
            }
            _ => {}
        }
    }
    if errors.is_empty() {
        Ok(exports)
    } else {
        Err(errors)
    }
}

fn noise(lowering: &Lowering, tree: &ObjectTree, id: InstanceId) -> WhiteNoise {
    let Plan::WhiteNoise { seed, scale } = *lowering.plan(tree[id].class_id) else {
        unreachable!("validated texture input")
    };
    WhiteNoise::new(integer(tree, id, seed), integer(tree, id, scale)).expect("validated scale")
}

fn integer(tree: &ObjectTree, id: InstanceId, slot: usize) -> i64 {
    let Value::Int(n) = tree.properties(id)[slot].expect("bound integer").value() else {
        unreachable!("integer property")
    };
    n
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
