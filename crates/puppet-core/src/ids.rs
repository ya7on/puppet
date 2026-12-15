/// Index into one immutable registry, independent of the class's geometry.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct ClassId(pub usize);

/// Index into one document's object tree, allocated before reference resolution.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub(crate) struct InstanceId(usize);

impl From<usize> for InstanceId {
    fn from(index: usize) -> Self {
        Self(index)
    }
}

impl From<InstanceId> for usize {
    fn from(id: InstanceId) -> Self {
        id.0
    }
}

impl From<ClassId> for usize {
    fn from(id: ClassId) -> Self {
        id.0
    }
}
