//! Validated Puppet objects. IDs are local to one tree and its class registry.
use std::ops::{Index, Range};

use crate::{
    parameter::Argument,
    registry::{ClassId, ClassRegistry},
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InstanceId(usize);

pub(crate) struct Instance<'doc> {
    pub class_id: ClassId,
    pub name: Option<&'doc str>,
    pub children: Box<[InstanceId]>,
    properties: Range<usize>,
}

pub(crate) struct ObjectTree<'doc> {
    registry: &'doc ClassRegistry,
    pub roots: Vec<InstanceId>,
    instances: Vec<Instance<'doc>>,
    // Each instance owns a contiguous slice in resolved declaration order.
    properties: Vec<Argument<'doc>>,
}

impl<'doc> ObjectTree<'doc> {
    pub fn new(registry: &'doc ClassRegistry, roots: usize) -> Self {
        let min_slots = registry
            .concrete_classes()
            .map(|class| class.parameters.len())
            .min()
            .unwrap_or(0);
        Self {
            registry,
            roots: Vec::with_capacity(roots),
            instances: Vec::with_capacity(roots),
            properties: Vec::with_capacity(roots * min_slots),
        }
    }

    pub fn registry(&self) -> &'doc ClassRegistry {
        self.registry
    }

    pub fn insert(
        &mut self,
        class_id: ClassId,
        name: Option<&'doc str>,
        children: Vec<InstanceId>,
        properties: impl IntoIterator<Item = Argument<'doc>>,
    ) -> InstanceId {
        let start = self.properties.len();
        self.properties.extend(properties);
        let id = InstanceId(self.instances.len());
        self.instances.push(Instance {
            class_id,
            name,
            children: children.into_boxed_slice(),
            properties: start..self.properties.len(),
        });
        id
    }

    pub fn properties(&self, id: InstanceId) -> &[Argument<'doc>] {
        &self.properties[self[id].properties.clone()]
    }
}

impl<'doc> Index<InstanceId> for ObjectTree<'doc> {
    type Output = Instance<'doc>;

    fn index(&self, id: InstanceId) -> &Self::Output {
        &self.instances[id.0]
    }
}
