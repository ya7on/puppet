//! Validated Puppet objects. IDs are local to one tree and its class registry.
use std::ops::{Index, Range};

use crate::{parameter::Argument, registry::ClassId};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct InstanceId(usize);

pub(crate) struct Instance<'doc> {
    pub class_id: ClassId,
    pub name: Option<&'doc str>,
    pub children: Vec<InstanceId>,
    properties: Range<usize>,
}

pub(crate) struct ObjectTree<'doc> {
    pub roots: Vec<InstanceId>,
    instances: Vec<Instance<'doc>>,
    // Each instance owns a contiguous slice in resolved declaration order.
    properties: Vec<Argument>,
}

impl<'doc> ObjectTree<'doc> {
    pub fn new(roots: usize) -> Self {
        Self {
            roots: Vec::with_capacity(roots),
            instances: Vec::with_capacity(roots),
            properties: Vec::new(),
        }
    }

    pub fn insert(
        &mut self,
        class_id: ClassId,
        name: Option<&'doc str>,
        children: Vec<InstanceId>,
        properties: impl IntoIterator<Item = Argument>,
    ) -> InstanceId {
        let start = self.properties.len();
        self.properties.extend(properties);
        let id = InstanceId(self.instances.len());
        self.instances.push(Instance {
            class_id,
            name,
            children,
            properties: start..self.properties.len(),
        });
        id
    }

    pub fn properties(&self, id: InstanceId) -> &[Argument] {
        &self.properties[self[id].properties.clone()]
    }
}

impl<'doc> Index<InstanceId> for ObjectTree<'doc> {
    type Output = Instance<'doc>;

    fn index(&self, id: InstanceId) -> &Self::Output {
        &self.instances[id.0]
    }
}
