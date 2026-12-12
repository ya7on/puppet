//! Built-in declarations and the mapping from validated instances to scene nodes.
use std::sync::LazyLock;

use crate::{
    Node, Primitive,
    parameter::{Parameter, ParameterType, ParameterValue, Requirement},
    registry::{Class, ClassKind, ClassRegistry},
    semantic::Instance,
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ConcreteClass {
    Box,
}

const POSITION: &str = "position";
const SIZE: &str = "size";

const OBJECT_3D: Class = Class {
    name: "object3d",
    parent: None,
    kind: ClassKind::Abstract,
    parameters: &[Parameter {
        name: POSITION,
        kind: ParameterType::Vec3,
        requirement: Requirement::Optional(ParameterValue::Vec3([0.; 3])),
    }],
    children: &[],
};

const PRIMITIVE: Class = Class {
    name: "primitive",
    parent: Some(OBJECT_3D.name),
    kind: ClassKind::Abstract,
    parameters: &[],
    children: &[],
};

const BOX: Class = Class {
    name: "box",
    parent: Some(PRIMITIVE.name),
    kind: ClassKind::Concrete(ConcreteClass::Box),
    parameters: &[Parameter {
        name: SIZE,
        kind: ParameterType::PositiveVec3 {
            message: "Box dimensions must be positive and large enough to halve",
        },
        requirement: Requirement::Required,
    }],
    children: &[],
};

pub(crate) const EMPTY_DOCUMENT: &str = "Expected at least one box";

pub(crate) static BUILTINS: LazyLock<ClassRegistry> = LazyLock::new(|| {
    ClassRegistry::new(&[OBJECT_3D, PRIMITIVE, BOX]).expect("invalid built-in class definitions")
});

pub(crate) fn lower(instance: Instance) -> Node<Primitive> {
    let position = instance.parameters[POSITION].vec3();
    let geometry = match instance.class {
        ConcreteClass::Box => {
            debug_assert!(instance.children.is_empty());
            Primitive::Box {
                size: instance.parameters[SIZE].vec3(),
            }
        }
    };
    Node {
        name: instance.name,
        position,
        geometry,
    }
}
