//! Build spatial nodes and intern referenced materials in first-use order.
use indexmap::IndexSet;
use typed_index_collections::{TiVec, ti_vec};

use super::{Lowering, Plan, motion::Motion};
use crate::{
    Material, MaterialId, MaterialTextures, Node, NodeContent, NodeId, Primitive, Scene, Transform,
    hir::{Argument, ObjectTree},
    ids::InstanceId,
    types::Value,
};

pub(super) fn build(
    lowering: &Lowering,
    tree: &ObjectTree,
    roots: &[InstanceId],
    animations: Vec<Motion>,
) -> Scene {
    let mut builder = Builder {
        lowering,
        tree,
        roots: Vec::new(),
        nodes: Vec::new(),
        material_refs: IndexSet::new(),
        targets: if animations.is_empty() {
            TiVec::new()
        } else {
            ti_vec![None; tree.ids().len()]
        },
    };
    for &root in roots {
        builder.visit(root, None);
    }
    let materials = builder
        .material_refs
        .iter()
        .map(|target| target.map_or(Material::DEFAULT, |id| builder.material(id)))
        .collect();
    let animations = animations
        .into_iter()
        .map(|motion| motion.bind(tree, &builder.targets, &builder.nodes))
        .collect();
    Scene {
        roots: builder.roots,
        nodes: builder.nodes,
        materials,
        animations,
    }
}

struct Builder<'a, 'doc> {
    lowering: &'a Lowering,
    tree: &'a ObjectTree<'doc>,
    roots: Vec<NodeId>,
    nodes: Vec<Node<Primitive>>,
    targets: TiVec<InstanceId, Option<NodeId>>,
    // Append only: positions are MaterialIds. None is the shared default.
    material_refs: IndexSet<Option<InstanceId>>,
}

impl Builder<'_, '_> {
    fn visit(&mut self, id: InstanceId, parent: Option<NodeId>) {
        // Non-spatial declarations leave the nearest spatial ancestor in effect.
        let spatial_parent = if let Some(node) = self.node(id) {
            let current = NodeId(self.nodes.len());
            if !self.targets.is_empty() {
                self.targets[id] = Some(current);
            }
            self.nodes.push(node);
            match parent {
                Some(parent) => self.nodes[parent.index()].children.push(current),
                None => self.roots.push(current),
            }
            Some(current)
        } else {
            parent
        };
        for &child in &self.tree[id].children {
            self.visit(child, spatial_parent);
        }
    }

    fn node(&mut self, id: InstanceId) -> Option<Node<Primitive>> {
        let instance = &self.tree[id];
        let properties = self.tree.properties(id);
        let value = |index: usize| properties[index].expect("bound property").value();
        let (slots, content) = match self.lowering.plan(instance.class_id) {
            Plan::Object
            | Plan::Texture { .. }
            | Plan::Resource { .. }
            | Plan::Source(_)
            | Plan::Model { .. }
            | Plan::Material { .. }
            | Plan::Animation { .. }
            | Plan::Track { .. } => {
                return None;
            }
            Plan::Spatial(slots) => (slots, NodeContent::Empty),
            Plan::Primitive { slots, geometry } => {
                let reference = slots
                    .material
                    .and_then(|slot| properties[slot])
                    .map(|arg| arg.value().reference());
                let (index, _) = self.material_refs.insert_full(reference);
                let content = NodeContent::Geometry {
                    geometry: geometry.lower(value, self.tree),
                    material: MaterialId(index),
                };
                (&slots.transform, content)
            }
        };
        let component = |index| value(index).float();
        Some(Node {
            name: instance.name.map(str::to_owned),
            transform: Transform {
                position: slots.position.map(component).into(),
                rotation: slots.rotation.map(component).into(),
                scale: slots.scale.map(component).into(),
            },
            children: Vec::new(),
            content,
        })
    }

    fn material(&self, id: InstanceId) -> Material {
        let tree = self.tree;
        let instance = &tree[id];
        let Plan::Material {
            albedo,
            metallic,
            roughness,
            textures,
        } = self.lowering.plan(instance.class_id)
        else {
            unreachable!("validated material target")
        };
        let properties = tree.properties(id);
        let value = |slot: &usize| properties[*slot].expect("bound material property").value();
        let Value::Color(albedo_color) = value(albedo) else {
            unreachable!("bound color type")
        };
        let textures = MaterialTextures::read(tree, id, *textures);
        let metallic = match properties[*metallic].expect("bound metallic factor") {
            Argument::Default(_) if textures.metallic.is_some() => 1.,
            argument => argument.value().float(),
        };
        Material {
            name: instance.name.map(str::to_owned),
            albedo_color,
            metallic,
            textures,
            roughness: value(roughness).float(),
        }
    }
}

impl MaterialTextures {
    pub(super) fn read(tree: &ObjectTree, id: InstanceId, slots: [usize; 3]) -> Self {
        let properties = tree.properties(id);
        let [albedo, metallic, roughness] =
            slots.map(|slot| properties[slot].map(|arg| tree.string(arg.value()).to_owned()));
        Self {
            albedo,
            metallic,
            roughness,
        }
    }
}
