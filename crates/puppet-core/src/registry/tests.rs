use super::*;
use crate::{
    classes::BUILTINS,
    constraints::Constraint,
    parameter::Requirement,
    types::{Type, Value},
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
    kind: Type::Float,
    constraints: &[],
    requirement: Requirement::Required,
};

#[test]
fn builtins_have_reflexive_direct_and_transitive_ancestry() {
    let registry = ClassRegistry::new(BUILTINS).unwrap();
    let object = registry.get("Object").unwrap();
    let spatial = registry.get("Spatial").unwrap();
    let primitive = registry.get("Primitive").unwrap();
    let cuboid = registry.concrete("Box").unwrap();
    let cylinder = registry.concrete("Cylinder").unwrap();
    assert!(object.parameters.is_empty());
    for axis in [
        "position_x",
        "position_y",
        "position_z",
        "rotation_x",
        "rotation_y",
        "rotation_z",
        "scale_x",
        "scale_y",
        "scale_z",
    ] {
        assert!(spatial.slot(axis).is_some());
        assert_eq!(cuboid.slot(axis), spatial.slot(axis));
        assert_eq!(cylinder.slot(axis), spatial.slot(axis));
    }
    let material = registry.concrete("Material").unwrap();
    assert!(material.is_a("Object"));
    assert!(!material.is_a("Spatial"));
    assert!(spatial.slot("material").is_none());
    let slot = primitive.slot("material").unwrap();
    assert_eq!(cuboid.slot("material"), Some(slot));
    assert_eq!(cylinder.slot("material"), Some(slot));
    assert_eq!(cuboid.parameters[slot].kind, Type::Ref(material.name));
    assert!(matches!(
        cuboid.parameters[slot].requirement,
        Requirement::Optional
    ));
    assert!(primitive.is_a("Spatial"));
    assert!(spatial.is_a("Object"));
    assert!(!object.is_a("Spatial"));
    assert!(!primitive.is_a("Box"));
    assert!(!cuboid.is_a("unknown"));
    for name in ["Object", "Spatial", "Primitive"] {
        assert!(cuboid.is_a(name), "Box inherits {name}");
        assert!(cylinder.is_a(name), "Cylinder inherits {name}");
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
            requirement: Requirement::Default(Value::Float(1.)),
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
fn defaults_must_be_finite_and_satisfy_declared_constraints() {
    use Value::{Float, Int};

    const fn defaulted(kind: Type, value: Value) -> Parameter {
        Parameter {
            kind,
            requirement: Requirement::Default(value),
            constraints: match kind {
                Type::Float => &[Constraint::Gt(Float(0.))],
                Type::Int => &[Constraint::Gte(Int(3)), Constraint::Lte(Int(32))],
                _ => &[],
            },
            ..REQUIRED
        }
    }
    const INVALID: &[(&str, &[Parameter])] = &[
        (
            "infinite float",
            &[defaulted(Type::Float, Float(f32::INFINITY))],
        ),
        ("negative", &[defaulted(Type::Float, Float(-1.))]),
        ("zero", &[defaulted(Type::Float, Float(0.))]),
        (
            "non-finite float",
            &[defaulted(Type::Float, Float(f32::NAN))],
        ),
        ("float for integer", &[defaulted(Type::Int, Float(3.))]),
        ("integer for float", &[defaulted(Type::Float, Int(3))]),
        ("below minimum", &[defaulted(Type::Int, Int(2))]),
        ("above maximum", &[defaulted(Type::Int, Int(33))]),
    ];
    for &(case, parameters) in INVALID {
        let class = Class { parameters, ..BASE };
        assert_eq!(
            ClassRegistry::new(&[class]).err(),
            Some(RegistryError::InvalidDefault("Base", "offset")),
            "invalid default: {case}"
        );
    }
    const VALID: &[&[Parameter]] = &[
        &[defaulted(Type::Float, Float(f32::from_bits(1)))],
        &[defaulted(Type::Float, Float(f32::from_bits(2)))],
        &[defaulted(Type::Int, Int(3))],
        &[defaulted(Type::Int, Int(32))],
    ];
    for &parameters in VALID {
        assert!(ClassRegistry::new(&[Class { parameters, ..BASE }]).is_ok());
    }
}

#[test]
fn rejects_incompatible_or_unsatisfiable_constraints_without_defaults() {
    use Constraint::{Gt, Gte, Lt, Lte};
    use Value::{Float, Int};
    const fn constrained(kind: Type, constraints: &'static [Constraint]) -> Parameter {
        Parameter {
            kind,
            constraints,
            ..REQUIRED
        }
    }
    const INVALID: &[(&str, &[Parameter])] = &[
        (
            "no integer between adjacent bounds",
            &[constrained(Type::Int, &[Gt(Int(3)), Lt(Int(4))])],
        ),
        (
            "below minimum integer",
            &[constrained(Type::Int, &[Lt(Int(i64::MIN))])],
        ),
        (
            "above maximum integer",
            &[constrained(Type::Int, &[Gt(Int(i64::MAX))])],
        ),
        (
            "below minimum float",
            &[constrained(Type::Float, &[Lt(Float(f32::MIN))])],
        ),
        (
            "above maximum float",
            &[constrained(Type::Float, &[Gt(Float(f32::MAX))])],
        ),
        (
            "no float between adjacent bounds",
            &[constrained(
                Type::Float,
                &[Gt(Float(0.)), Lt(Float(f32::from_bits(1)))],
            )],
        ),
        (
            "Float minimum for Int",
            &[constrained(Type::Int, &[Gte(Float(1.))])],
        ),
        (
            "Int maximum for Float",
            &[constrained(Type::Float, &[Lte(Int(1))])],
        ),
        (
            "NaN minimum",
            &[constrained(Type::Float, &[Gte(Float(f32::NAN))])],
        ),
        (
            "infinite maximum",
            &[constrained(Type::Float, &[Lte(Float(f32::INFINITY))])],
        ),
        (
            "positive with zero maximum",
            &[constrained(Type::Float, &[Lte(Float(0.)), Gt(Float(0.))])],
        ),
        (
            "minimum exceeds maximum",
            &[constrained(Type::Int, &[Gte(Int(4)), Lte(Int(3))])],
        ),
    ];
    for &(case, parameters) in INVALID {
        assert_eq!(
            ClassRegistry::new(&[DERIVED, Class { parameters, ..BASE }]).err(),
            Some(RegistryError::InvalidConstraints("Base", "offset")),
            "invalid constraints: {case}"
        );
    }
    const SINGLETON: Class = Class {
        parameters: &[constrained(Type::Int, &[Lte(Int(4)), Gte(Int(4))])],
        ..BASE
    };
    assert!(ClassRegistry::new(&[SINGLETON]).is_ok());
}

#[test]
fn registry_rejects_unknown_reference_targets_and_nonnumeric_bounds() {
    let unknown = Class {
        parameters: &[Parameter {
            kind: Type::Ref("Missing"),
            ..REQUIRED
        }],
        ..BASE
    };
    assert_eq!(
        ClassRegistry::new(&[unknown]).err(),
        Some(RegistryError::UnknownReference("Base", "Missing"))
    );
    let bounded = Class {
        parameters: &[Parameter {
            kind: Type::Color,
            constraints: &[Constraint::Gt(Value::Color(crate::Color::WHITE))],
            ..REQUIRED
        }],
        ..BASE
    };
    assert_eq!(
        ClassRegistry::new(&[bounded]).err(),
        Some(RegistryError::InvalidConstraints("Base", "offset"))
    );
}
