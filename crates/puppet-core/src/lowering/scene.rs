//! Build spatial nodes and intern referenced materials in first-use order.
use std::collections::HashMap;

use super::{Lowering, Plan};
use crate::{
    Material, MaterialId, Node, NodeContent, NodeId, Primitive, Scene, Transform, hir::ObjectTree,
    ids::InstanceId, types::Value,
};

pub(super) fn build(lowering: &Lowering, tree: &ObjectTree) -> Scene {
    let mut builder = Builder {
        lowering,
        tree,
        scene: Scene {
            roots: Vec::new(),
            nodes: Vec::new(),
            materials: Vec::new(),
        },
        materials: HashMap::new(),
    };
    for id in tree.ids() {
        if let Some(node) = builder.node(id) {
            builder.scene.roots.push(NodeId(builder.scene.nodes.len()));
            builder.scene.nodes.push(node);
        }
    }
    builder.scene
}

struct Builder<'a, 'doc> {
    lowering: &'a Lowering,
    tree: &'a ObjectTree<'doc>,
    scene: Scene,
    // None represents the shared default material.
    materials: HashMap<Option<InstanceId>, MaterialId>,
}

impl Builder<'_, '_> {
    fn node(&mut self, id: InstanceId) -> Option<Node<Primitive>> {
        let instance = &self.tree[id];
        let properties = self.tree.properties(id);
        let value = |index: usize| properties[index].expect("bound property").value();
        let (slots, content) = match self.lowering.plan(instance.class_id) {
            Plan::Object | Plan::Material { .. } => return None,
            Plan::Spatial(slots) => (slots, NodeContent::Empty),
            Plan::Primitive { slots, geometry } => {
                let reference = slots
                    .material
                    .and_then(|slot| properties[slot])
                    .map(|arg| arg.value());
                let content = NodeContent::Geometry {
                    geometry: geometry.lower(value, self.tree),
                    material: self.material_id(reference),
                };
                (&slots.transform, content)
            }
        };
        let component = |index| value(index).float();
        Some(Node {
            name: instance.name.map(str::to_owned),
            transform: Transform {
                position: slots.position.map(component),
                rotation: slots.rotation.map(component),
                scale: slots.scale.map(component),
            },
            children: Vec::new(),
            content,
        })
    }

    fn material_id(&mut self, reference: Option<Value>) -> MaterialId {
        let target = reference.map(|value| {
            let Value::Ref(id) = value else {
                unreachable!("bound material reference")
            };
            id
        });
        if let Some(&id) = self.materials.get(&target) {
            return id;
        }
        let id = MaterialId(self.scene.materials.len());
        let material = target.map_or(Material::DEFAULT, |id| self.material(id));
        self.scene.materials.push(material);
        self.materials.insert(target, id);
        id
    }

    fn material(&self, id: InstanceId) -> Material {
        let tree = self.tree;
        let instance = &tree[id];
        let Plan::Material {
            albedo,
            metallic,
            roughness,
        } = self.lowering.plan(instance.class_id)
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
