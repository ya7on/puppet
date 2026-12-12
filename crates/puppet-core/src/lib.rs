//! Validate Puppet syntax, build a typed scene, and generate triangle meshes.

mod classes;
mod hir;
mod lowering;
mod mesh;
mod parameter;
mod registry;
mod semantic;

use std::sync::LazyLock;

use puppet_parser::{Diagnostic, Document, span::Span};

use lowering::Lowering;
pub use mesh::Mesh;
use registry::ClassRegistry;

static BUILTINS: LazyLock<(ClassRegistry, Lowering)> = LazyLock::new(|| {
    let registry = ClassRegistry::new(classes::BUILTINS).expect("invalid built-in classes");
    let lowering = Lowering::bind(&registry).expect("incompatible built-in classes");
    (registry, lowering)
});

/// Validate the complete object tree before constructing any scene nodes.
pub fn analyze(document: &Document) -> Result<Scene, Vec<Diagnostic>> {
    if document.blocks.is_empty() {
        let span = Span {
            context: document.source,
            start: 0,
            end: 0,
        };
        return Err(vec![Diagnostic::new(
            "P0400",
            span,
            "Expected at least one box",
        )]);
    }
    let (registry, lowering) = &*BUILTINS;
    let tree = semantic::validate(document, registry)?;
    Ok(lowering.lower(&tree))
}

#[derive(Debug, PartialEq)]
pub struct Scene<T = Primitive> {
    nodes: Vec<Node<T>>,
}

impl<T> Scene<T> {
    pub fn nodes(&self) -> &[Node<T>] {
        &self.nodes
    }
}

#[derive(Debug, PartialEq)]
pub struct Node<T> {
    pub name: Option<String>,
    pub position: [f32; 3],
    pub geometry: T,
}

#[derive(Debug, PartialEq)]
pub enum Primitive {
    Box { size: [f32; 3] },
}

impl Scene {
    pub fn into_meshes(self) -> Scene<Mesh> {
        let nodes = self
            .nodes
            .into_iter()
            .map(|node| Node {
                name: node.name,
                position: node.position,
                geometry: match node.geometry {
                    Primitive::Box { size } => Mesh::cuboid(size),
                },
            })
            .collect();
        Scene { nodes }
    }
}
