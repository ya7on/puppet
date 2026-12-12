mod buffer;
mod material;

use gltf::json::{
    self, Index,
    mesh::{Mode, Primitive, Semantic},
    validation::{Checked::Valid, USize64},
};
use puppet_core::{Mesh, Node, Scene};

pub(super) struct GltfBuilder {
    root: json::Root,
    buffer: Index<json::Buffer>,
    bytes: Vec<u8>,
}

impl GltfBuilder {
    pub(super) fn new() -> Self {
        let mut root = json::Root::default();
        root.asset.generator = Some("puppet".into());
        let buffer = root.push(json::Buffer {
            byte_length: USize64(0),
            uri: None,
            name: None,
            extensions: None,
            extras: Default::default(),
        });
        Self {
            root,
            buffer,
            bytes: Vec::new(),
        }
    }

    pub(super) fn build(mut self, scene: &Scene<Mesh>) -> (json::Root, Vec<u8>) {
        let materials: Vec<_> = scene
            .materials()
            .iter()
            .map(|source| self.root.push(material::encode(source)))
            .collect();
        let nodes = scene
            .nodes()
            .iter()
            .map(|node| self.node(node, &materials))
            .collect();
        self.root.scene = Some(self.root.push(json::Scene {
            nodes,
            name: None,
            extensions: None,
            extras: Default::default(),
        }));
        self.root.buffers[self.buffer.value()].byte_length = self.bytes.len().into();
        (self.root, self.bytes)
    }

    fn node(
        &mut self,
        node: &Node<Mesh>,
        materials: &[Index<json::Material>],
    ) -> Index<json::Node> {
        let mesh = self.mesh(
            &node.geometry,
            node.material.map(|id| materials[id.index()]),
        );
        self.root.push(json::Node {
            name: node.name.clone(),
            translation: Some(node.position),
            mesh: Some(mesh),
            ..Default::default()
        })
    }

    fn mesh(&mut self, mesh: &Mesh, material: Option<Index<json::Material>>) -> Index<json::Mesh> {
        let positions = self.positions(&mesh.positions);
        let normals = self.normals(&mesh.normals);
        let indices = self.indices(&mesh.indices);
        let primitive = Primitive {
            attributes: [
                (Valid(Semantic::Positions), positions),
                (Valid(Semantic::Normals), normals),
            ]
            .into(),
            indices: Some(indices),
            mode: Valid(Mode::Triangles),
            material,
            targets: None,
            extensions: None,
            extras: Default::default(),
        };
        self.root.push(json::Mesh {
            primitives: vec![primitive],
            name: None,
            weights: None,
            extensions: None,
            extras: Default::default(),
        })
    }
}
