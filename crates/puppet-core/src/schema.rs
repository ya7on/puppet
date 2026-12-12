//! Block definitions are independent of the parser's generic grammar.

pub(super) struct BlockSchema {
    pub name: &'static str,
    pub parameters: &'static [Parameter],
    pub children: &'static [&'static str],
}

pub(super) struct Parameter {
    pub name: &'static str,
    pub required: bool,
    pub kind: ValueType,
}

pub(super) enum ValueType {
    Vec3,
    PositiveVec3,
}

pub(super) const BOX: BlockSchema = BlockSchema {
    name: "box",
    parameters: &[
        Parameter {
            name: "size",
            required: true,
            kind: ValueType::PositiveVec3,
        },
        Parameter {
            name: "position",
            required: false,
            kind: ValueType::Vec3,
        },
    ],
    children: &[],
};
