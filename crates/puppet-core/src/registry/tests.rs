use super::*;
use crate::{
    classes::BUILTINS,
    parameter::{ParameterType, ParameterValue, Requirement},
};

const BASE: Class = Class {
    name: "Base",
    parent: None,
    kind: ClassKind::Abstract,
    parameters: &[],
    children: &[],
};

const DERIVED: Class = Class {
    name: "Derived",
    parent: Some("Base"),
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
    let object = registry.get("Object").unwrap();
    let spatial = registry.get("Spatial").unwrap();
    let primitive = registry.get("Primitive").unwrap();
    let cuboid = registry.concrete("Box").unwrap();
    assert!(object.parameters.is_empty());
    assert!(spatial.slot("position").is_some());
    assert!(primitive.is_a("Spatial"));
    assert!(spatial.is_a("Object"));
    assert!(!object.is_a("Spatial"));
    assert!(!primitive.is_a("Box"));
    assert!(!cuboid.is_a("unknown"));
    for name in ["Object", "Spatial", "Primitive"] {
        assert!(cuboid.is_a(name), "Box inherits {name}");
        assert!(registry.concrete(name).is_none(), "{name} is abstract");
    }
    assert!(cuboid.is_a("Box"));
}

#[test]
fn rejects_duplicate_classes_and_unknown_references() {
    assert_eq!(
        ClassRegistry::new(&[BASE, BASE]).err(),
        Some(RegistryError::DuplicateClass("Base"))
    );
    assert_eq!(
        ClassRegistry::new(&[DERIVED]).err(),
        Some(RegistryError::UnknownParent("Derived", "Base"))
    );
    let parent = Class {
        children: &["Absent"],
        ..BASE
    };
    assert_eq!(
        ClassRegistry::new(&[parent]).err(),
        Some(RegistryError::UnknownChild("Base", "Absent"))
    );
}

#[test]
fn rejects_self_and_indirect_inheritance_cycles() {
    for parent in ["Base", "Derived"] {
        let class = Class {
            parent: Some(parent),
            ..BASE
        };
        assert_eq!(
            ClassRegistry::new(&[class, DERIVED]).err(),
            Some(RegistryError::InheritanceCycle("Base"))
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
        Some(RegistryError::DuplicateParameter("Base", "offset"))
    );
    let ancestor = Class {
        parameters: &[REQUIRED],
        ..BASE
    };
    let descendant = Class {
        name: "Descendant",
        parent: Some("Derived"),
        parameters: &[Parameter {
            requirement: Requirement::Optional(ParameterValue::Vec3([1.; 3])),
            ..REQUIRED
        }],
        ..BASE
    };
    assert_eq!(
        ClassRegistry::new(&[descendant, DERIVED, ancestor]).err(),
        Some(RegistryError::DuplicateParameter("Descendant", "offset"))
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
            Some(RegistryError::InvalidDefault("Base", "offset")),
            "invalid default: {case}"
        );
    }
    const VALID: Class = Class {
        parameters: &[optional(POSITIVE, f32::from_bits(2))],
        ..BASE
    };
    assert!(ClassRegistry::new(&[VALID]).is_ok());
}
