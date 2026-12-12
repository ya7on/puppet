//! Validate Puppet syntax, build a typed scene, and generate triangle meshes.

mod classes;
mod mesh;
mod parameter;
mod registry;
mod semantic;

pub use mesh::Mesh;
pub use semantic::analyze;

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
