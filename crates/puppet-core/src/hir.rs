//! Validated Puppet objects. IDs are local to one tree and its class registry.
use std::ops::{Index, Range, RangeInclusive};
use typed_index_collections::TiVec;

use puppet_parser::{
    ast::Block,
    span::{Span, Spanned},
};

use crate::{
    ids::{ClassId, InstanceId},
    registry::{ClassRegistry, ResolvedClass},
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
    instances: TiVec<InstanceId, Instance<'doc>>,
    // Keep variable-sized values out of scalar slots and registry constants.
    strings: Vec<&'doc str>,
    arrays: Vec<Box<[Spanned<Value>]>>,
    // Each instance owns a contiguous slice in resolved declaration order.
    properties: Vec<Option<Argument<'doc>>>,
}

impl<'doc> ObjectTree<'doc> {
    pub fn new(registry: &'doc ClassRegistry, roots: usize) -> Self {
        Self {
            registry,
            roots: Vec::with_capacity(roots),
            instances: TiVec::with_capacity(roots),
            strings: Vec::new(),
            arrays: Vec::new(),
            properties: Vec::new(),
        }
    }

    pub fn registry(&self) -> &'doc ClassRegistry {
        self.registry
    }

    pub fn class(&self, id: InstanceId) -> &ResolvedClass {
        self.registry.class(self[id].class_id)
    }

    /// Allocate identity before checking properties so references can point forward.
    pub fn declare(&mut self, class_id: ClassId, block: &'doc Block) -> InstanceId {
        self.instances.push_and_get_key(Instance {
            class_id,
            name: block.name.as_ref().map(|name| name.inner.as_str()),
            declaration: block
                .name
                .as_ref()
                .map_or(block.kind.span, |name| name.span),
            children: Box::default(),
            properties: 0..0,
        })
    }

    pub fn define(
        &mut self,
        id: InstanceId,
        children: Vec<InstanceId>,
        properties: impl IntoIterator<Item = Option<Argument<'doc>>>,
    ) {
        let start = self.properties.len();
        self.properties.extend(properties);
        let instance = &mut self.instances[id];
        instance.properties = start..self.properties.len();
        instance.children = children.into_boxed_slice();
    }

    pub fn store_string(&mut self, text: &'doc str) -> Value {
        let index = self.strings.len();
        self.strings.push(text);
        Value::String(index)
    }

    pub fn string(&self, value: Value) -> &str {
        let Value::String(index) = value else {
            unreachable!("bound string")
        };
        self.strings[index]
    }

    pub fn store_array(&mut self, elements: Vec<Spanned<Value>>) -> Value {
        let index = self.arrays.len();
        self.arrays.push(elements.into_boxed_slice());
        Value::Array(index)
    }

    pub fn elements(&self, value: Value) -> &[Spanned<Value>] {
        let Value::Array(index) = value else {
            unreachable!("bound array")
        };
        &self.arrays[index]
    }

    pub fn ids(&self) -> impl ExactSizeIterator<Item = InstanceId> {
        self.instances.keys()
    }

    /// Declarations are numbered in depth-first preorder. The rightmost leaf
    /// closes the subtree, even when logical blocks separate spatial nodes.
    pub fn subtree_ids(&self, root: InstanceId) -> RangeInclusive<InstanceId> {
        let mut last = root;
        while let Some(&child) = self[last].children.last() {
            last = child;
        }
        root..=last
    }

    pub fn subtree(&self, root: InstanceId) -> impl Iterator<Item = &Instance<'doc>> {
        self.instances[self.subtree_ids(root)].iter()
    }

    pub fn values(&self) -> impl Iterator<Item = Value> + '_ {
        self.properties
            .iter()
            .flatten()
            .map(|arg| arg.value())
            .chain(self.arrays.iter().flatten().map(|item| item.inner))
    }

    pub fn explicit(&self, id: InstanceId, slot: usize) -> Spanned<Value> {
        let Some(Argument::Explicit { value, span }) = self.properties(id)[slot] else {
            unreachable!("required property")
        };
        Spanned {
            inner: value,
            span: *span,
        }
    }

    pub fn properties(&self, id: InstanceId) -> &[Option<Argument<'doc>>] {
        &self.properties[self[id].properties.clone()]
    }
}

impl<'doc> Index<InstanceId> for ObjectTree<'doc> {
    type Output = Instance<'doc>;

    fn index(&self, id: InstanceId) -> &Self::Output {
        &self.instances[id]
    }
}
