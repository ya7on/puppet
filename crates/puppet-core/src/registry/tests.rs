use super::*;
use crate::{
    classes::BUILTINS,
    parameter::{ParameterType, ParameterValue, Requirement},
};

const BASE: Class = Class {
    name: "base",
    parent: None,
    kind: ClassKind::Abstract,
    parameters: &[],
    children: &[],
};

const DERIVED: Class = Class {
    name: "derived",
    parent: Some("base"),
    ..BASE
};

const REQUIRED: Parameter = Parameter {
    name: "offset",
    kind: ParameterType::Vec3,
    requirement: Requirement::Required,
};

#[test]
fn builtins_have_reflexive_direct_and_transitive_ancestry() {
    let registry = ClassRegistry::new(BUILTINS).unwrap();
    let object = registry.get("object").unwrap();
    let spatial = registry.get("spatial").unwrap();
    let primitive = registry.get("primitive").unwrap();
    let cuboid = registry.concrete("box").unwrap();
    assert!(object.parameters.is_empty());
    assert!(spatial.slot("position").is_some());
    assert!(primitive.is_a("spatial"));
    assert!(spatial.is_a("object"));
    assert!(!object.is_a("spatial"));
    assert!(!primitive.is_a("box"));
    assert!(!cuboid.is_a("unknown"));
    for name in ["object", "spatial", "primitive"] {
        assert!(cuboid.is_a(name), "box inherits {name}");
        assert!(registry.concrete(name).is_none(), "{name} is abstract");
    }
    assert!(cuboid.is_a("box"));
}

#[test]
fn rejects_duplicate_classes_and_unknown_references() {
    assert_eq!(
        ClassRegistry::new(&[BASE, BASE]).err(),
        Some(RegistryError::DuplicateClass("base"))
    );
    assert_eq!(
        ClassRegistry::new(&[DERIVED]).err(),
        Some(RegistryError::UnknownParent("derived", "base"))
    );
    let parent = Class {
        children: &["absent"],
        ..BASE
    };
    assert_eq!(
        ClassRegistry::new(&[parent]).err(),
        Some(RegistryError::UnknownChild("base", "absent"))
    );
}

#[test]
fn rejects_self_and_indirect_inheritance_cycles() {
    for parent in ["base", "derived"] {
        let class = Class {
            parent: Some(parent),
            ..BASE
        };
        assert_eq!(
            ClassRegistry::new(&[class, DERIVED]).err(),
            Some(RegistryError::InheritanceCycle("base"))
        );
    }
}

#[test]
fn rejects_local_duplicates_and_inherited_redefinitions() {
    let duplicate = Class {
        parameters: &[REQUIRED, REQUIRED],
        ..BASE
    };
    assert_eq!(
        ClassRegistry::new(&[duplicate]).err(),
        Some(RegistryError::DuplicateParameter("base", "offset"))
    );
    let ancestor = Class {
        parameters: &[REQUIRED],
        ..BASE
    };
    let descendant = Class {
        name: "descendant",
        parent: Some("derived"),
        parameters: &[Parameter {
            requirement: Requirement::Optional(ParameterValue::Vec3([1.; 3])),
            ..REQUIRED
        }],
        ..BASE
    };
    assert_eq!(
        ClassRegistry::new(&[descendant, DERIVED, ancestor]).err(),
        Some(RegistryError::DuplicateParameter("descendant", "offset"))
    );
}

#[test]
fn defaults_must_be_finite_and_satisfy_dimension_constraints() {
    const fn optional(kind: ParameterType, x: f32) -> Parameter {
        Parameter {
            kind,
            requirement: Requirement::Optional(ParameterValue::Vec3([x, 1., 1.])),
            ..REQUIRED
        }
    }
    const POSITIVE: ParameterType = ParameterType::PositiveVec3 {
        message: "Invalid dimension",
        help: "Use a positive dimension.",
        too_small: "Dimension is too small to halve",
    };
    const INVALID: &[(&str, &[Parameter])] = &[
        ("NaN", &[optional(ParameterType::Vec3, f32::NAN)]),
        ("infinite", &[optional(ParameterType::Vec3, f32::INFINITY)]),
        ("negative", &[optional(POSITIVE, -1.)]),
        ("zero", &[optional(POSITIVE, 0.)]),
        (
            "underflow on halving",
            &[optional(POSITIVE, f32::from_bits(1))],
        ),
    ];
    for &(case, parameters) in INVALID {
        let class = Class { parameters, ..BASE };
        assert_eq!(
            ClassRegistry::new(&[class]).err(),
            Some(RegistryError::InvalidDefault("base", "offset")),
            "invalid default: {case}"
        );
    }
    const VALID: Class = Class {
        parameters: &[optional(POSITIVE, f32::from_bits(2))],
        ..BASE
    };
    assert!(ClassRegistry::new(&[VALID]).is_ok());
}
