//! Validated Puppet objects. IDs are local to one tree and its class registry.
use std::ops::{Index, Range};

use puppet_parser::{ast::Block, span::Span};

use crate::{
    ids::{ClassId, InstanceId},
    registry::ClassRegistry,
    types::Value,
};

#[derive(Clone, Copy, Debug, PartialEq)]
pub(crate) enum Argument<'doc> {
    Explicit { value: Value, span: &'doc Span },
    Default(Value),
}

impl Argument<'_> {
    pub fn value(self) -> Value {
        match self {
            Self::Explicit { value, .. } | Self::Default(value) => value,
        }
    }
}

pub(crate) struct Instance<'doc> {
    pub class_id: ClassId,
    pub name: Option<&'doc str>,
    /// Name for a named declaration, class keyword for an anonymous one.
    pub declaration: Span,
    pub children: Box<[InstanceId]>,
    properties: Range<usize>,
}

pub(crate) struct ObjectTree<'doc> {
    registry: &'doc ClassRegistry,
    pub roots: Vec<InstanceId>,
    instances: Vec<Instance<'doc>>,
    // Each instance owns a contiguous slice in resolved declaration order.
    properties: Vec<Option<Argument<'doc>>>,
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

    /// Allocate identity before checking properties so references can point forward.
    pub fn declare(&mut self, class_id: ClassId, block: &'doc Block) -> InstanceId {
        let id = InstanceId(self.instances.len());
        self.instances.push(Instance {
            class_id,
            name: block.name.as_ref().map(|name| name.inner.as_str()),
            declaration: block
                .name
                .as_ref()
                .map_or(block.kind.span, |name| name.span),
            children: Box::default(),
            properties: 0..0,
        });
        id
    }

    pub fn define(
        &mut self,
        id: InstanceId,
        children: Vec<InstanceId>,
        properties: impl IntoIterator<Item = Option<Argument<'doc>>>,
    ) {
        let start = self.properties.len();
        self.properties.extend(properties);
        let instance = &mut self.instances[id.0];
        instance.properties = start..self.properties.len();
        instance.children = children.into_boxed_slice();
    }

    pub fn arguments(&self) -> impl Iterator<Item = &Argument<'doc>> {
        self.properties.iter().flatten()
    }

    pub fn properties(&self, id: InstanceId) -> &[Option<Argument<'doc>>] {
        &self.properties[self[id].properties.clone()]
    }
}

impl<'doc> Index<InstanceId> for ObjectTree<'doc> {
    type Output = Instance<'doc>;

    fn index(&self, id: InstanceId) -> &Self::Output {
        &self.instances[id.0]
    }
}
