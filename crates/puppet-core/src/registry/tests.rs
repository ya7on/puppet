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
    kind: Type::Vec3,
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
            requirement: Requirement::Default(Value::Vec3([1.; 3])),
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
    use Value::{Float, Int, Vec3};

    const fn defaulted(kind: Type, value: Value) -> Parameter {
        Parameter {
            kind,
            requirement: Requirement::Default(value),
            constraints: match kind {
                Type::Float => crate::classes::WIDTH.constraints,
                Type::Int => &[Constraint::Minimum(Int(3)), Constraint::Maximum(Int(32))],
                Type::Vec3 => &[],
            },
            ..REQUIRED
        }
    }
    const INVALID: &[(&str, &[Parameter])] = &[
        ("NaN", &[defaulted(Type::Vec3, Vec3([f32::NAN, 1., 1.]))]),
        (
            "infinite",
            &[defaulted(Type::Vec3, Vec3([1., 1., f32::INFINITY]))],
        ),
        ("number for vector", &[defaulted(Type::Vec3, Float(1.))]),
        (
            "vector for number",
            &[defaulted(Type::Float, Vec3([1.; 3]))],
        ),
        (
            "infinite dimension",
            &[defaulted(Type::Float, Float(f32::INFINITY))],
        ),
        ("negative", &[defaulted(Type::Float, Float(-1.))]),
        ("zero", &[defaulted(Type::Float, Float(0.))]),
        (
            "underflow on halving",
            &[defaulted(Type::Float, Float(f32::from_bits(1)))],
        ),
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
    use Constraint::{BoxHalfExtent, Maximum, Minimum, Positive};
    use Value::{Float, Int, Vec3};
    const fn constrained(kind: Type, constraints: &'static [Constraint]) -> Parameter {
        Parameter {
            kind,
            constraints,
            ..REQUIRED
        }
    }
    const INVALID: &[(&str, &[Parameter])] = &[
        ("positive vector", &[constrained(Type::Vec3, &[Positive])]),
        (
            "vector minimum",
            &[constrained(Type::Vec3, &[Minimum(Vec3([0.; 3]))])],
        ),
        (
            "Float minimum for Int",
            &[constrained(Type::Int, &[Minimum(Float(1.))])],
        ),
        (
            "Int maximum for Float",
            &[constrained(Type::Float, &[Maximum(Int(1))])],
        ),
        (
            "integer half-extent",
            &[constrained(Type::Int, &[BoxHalfExtent])],
        ),
        (
            "NaN minimum",
            &[constrained(Type::Float, &[Minimum(Float(f32::NAN))])],
        ),
        (
            "infinite maximum",
            &[constrained(Type::Float, &[Maximum(Float(f32::INFINITY))])],
        ),
        (
            "positive with zero maximum",
            &[constrained(Type::Float, &[Maximum(Float(0.)), Positive])],
        ),
        (
            "minimum exceeds maximum",
            &[constrained(Type::Int, &[Minimum(Int(4)), Maximum(Int(3))])],
        ),
        (
            "maximum rounds to zero when halved",
            &[constrained(
                Type::Float,
                &[BoxHalfExtent, Maximum(Float(f32::from_bits(1)))],
            )],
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
        parameters: &[constrained(Type::Int, &[Maximum(Int(4)), Minimum(Int(4))])],
        ..BASE
    };
    assert!(ClassRegistry::new(&[SINGLETON]).is_ok());
}
