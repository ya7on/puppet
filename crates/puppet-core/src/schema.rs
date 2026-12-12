//! Block definitions are independent of the parser's generic grammar.

pub(super) struct BoxSchema {
    pub name: &'static str,
    pub size: Parameter,
    pub position: Parameter,
    pub children: &'static [&'static str],
}

pub(super) struct Parameter {
    pub name: &'static str,
    pub kind: ValueType,
}

pub(super) enum ValueType {
    Vec3,
    PositiveVec3,
}

pub(super) const BOX: BoxSchema = BoxSchema {
    name: "box",
    size: Parameter {
        name: "size",
        kind: ValueType::PositiveVec3,
    },
    position: Parameter {
        name: "position",
        kind: ValueType::Vec3,
    },
    children: &[],
};
