mod animation;
mod buffer;
mod material;
mod texture;

use gltf::json::{
    self, Index,
    mesh::{Mode, Primitive, Semantic},
    validation::{Checked::Valid, USize64},
};
use puppet_core::{Mesh, Node, NodeContent, NodeId, Scene};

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

    pub(super) fn build(
        mut self,
        scene: &Scene<Mesh>,
        textures: &crate::Textures,
    ) -> Result<(json::Root, Vec<u8>), crate::ExportError> {
        let mut cache = texture::Cache::default();
        let mut materials = Vec::with_capacity(scene.materials().len());
        for source in scene.materials() {
            let (base, surface) = cache
                .encode(&mut self, textures, &source.textures)
                .map_err(crate::ExportError::Texture)?;
            materials.push(self.root.push(material::encode(source, base, surface)));
        }
        let nodes: Vec<_> = scene
            .nodes()
            .iter()
            .map(|node| self.node(node, &materials))
            .collect();
        // Link after allocation so parents can refer to later nodes.
        let indices = |ids: &[NodeId]| ids.iter().map(|id| nodes[id.index()]).collect();
        for (source, index) in scene.nodes().iter().zip(&nodes) {
            if !source.children.is_empty() {
                self.root.nodes[index.value()].children = Some(indices(&source.children));
            }
        }
        for animation in scene.animations() {
            self.animation(animation, &nodes);
        }
        self.root.scene = Some(self.root.push(json::Scene {
            nodes: indices(scene.roots()),
            name: None,
            extensions: None,
            extras: Default::default(),
        }));
        self.root.buffers[self.buffer.value()].byte_length = self.bytes.len().into();
        Ok((self.root, self.bytes))
    }

    fn node(
        &mut self,
        node: &Node<Mesh>,
        materials: &[Index<json::Material>],
    ) -> Index<json::Node> {
        let mesh = match &node.content {
            NodeContent::Empty => None,
            NodeContent::Geometry { geometry, material } => {
                Some(self.mesh(geometry, materials[material.index()]))
            }
        };
        self.root.push(json::Node {
            name: node.name.clone(),
            translation: Some(node.transform.position),
            rotation: Some(rotation(node.transform.rotation.map(f64::from))),
            scale: Some(node.transform.scale),
            mesh,
            ..Default::default()
        })
    }

    fn mesh(&mut self, mesh: &Mesh, material: Index<json::Material>) -> Index<json::Mesh> {
        let positions = self.positions(&mesh.positions);
        let normals = self.normals(&mesh.normals);
        let uvs = self.uvs(&mesh.uvs);
        let indices = self.indices(&mesh.indices);
        let primitive = Primitive {
            attributes: [
                (Valid(Semantic::Positions), positions),
                (Valid(Semantic::Normals), normals),
                (Valid(Semantic::TexCoords(0)), uvs),
            ]
            .into(),
            indices: Some(indices),
            mode: Valid(Mode::Triangles),
            material: Some(material),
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

/// Compose intrinsic YXZ rotations as q_y * q_x * q_z in glTF's XYZW order.
fn rotation(degrees: [f64; 3]) -> json::scene::UnitQuaternion {
    // Reduce before converting to radians to preserve the phase of large angles.
    let [(sx, cx), (sy, cy), (sz, cz)] =
        degrees.map(|angle| ((angle % 360.).to_radians() / 2.).sin_cos());
    json::scene::UnitQuaternion([
        (cy * sx * cz + sy * cx * sz) as f32,
        (sy * cx * cz - cy * sx * sz) as f32,
        (cy * cx * sz - sy * sx * cz) as f32,
        (cy * cx * cz + sy * sx * sz) as f32,
    ])
}
