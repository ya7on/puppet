/// Index into one immutable registry, independent of the class's geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ClassId(pub usize);

/// Index into one document's object tree, allocated before reference resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct InstanceId(pub usize);
