use super::*;
use crate::{
    parameter::{Parameter, ParameterType, ParameterValue},
    registry::{Class, ClassKind},
};
use puppet_parser::{parse_source, span::SourceId};

const BASE: Class = Class {
    name: "base",
    parent: None,
    kind: ClassKind::Abstract,
    parameters: &[Parameter {
        name: "extent",
        kind: ParameterType::PositiveVec3 {
            message: "Invalid extent",
        },
        requirement: Requirement::Required,
    }],
    children: &["item"],
};

const MIDDLE: Class = Class {
    name: "middle",
    parent: Some("base"),
    kind: ClassKind::Abstract,
    parameters: &[Parameter {
        name: "offset",
        kind: ParameterType::Vec3,
        requirement: Requirement::Optional(ParameterValue::Vec3([1., 2., 3.])),
    }],
    children: &[],
};

const CONTAINER: Class = Class {
    name: "container",
    parent: Some("middle"),
    kind: ClassKind::Concrete(ConcreteClass::Box),
    parameters: &[],
    children: &[],
};

const ITEM: Class = Class {
    name: "item",
    parent: None,
    kind: ClassKind::Abstract,
    parameters: &[],
    children: &[],
};

const LEAF: Class = Class {
    name: "leaf",
    parent: Some("item"),
    kind: ClassKind::Concrete(ConcreteClass::Box),
    ..ITEM
};

fn check(source: &str) -> Result<Instance, Vec<Diagnostic>> {
    let registry = ClassRegistry::new(&[CONTAINER, MIDDLE, BASE, LEAF, ITEM]).unwrap();
    let doc = parse_source(SourceId(42), source).unwrap();
    let mut errors = Vec::new();
    validate(&doc.blocks[0], &registry, None, &mut errors).ok_or(errors)
}

#[test]
fn inherits_required_parameters_and_validates_explicit_values() {
    let missing = check("container {}").err().unwrap();
    assert_eq!(missing.len(), 1);
    assert_eq!(missing[0].code, "P0405");
    assert_eq!(
        missing[0].message,
        "Missing required property 'extent' for 'container'"
    );

    let invalid = check("container { extent: [1,0,1] }").err().unwrap();
    assert_eq!(invalid.len(), 1);
    assert_eq!(invalid[0].code, "P0409");
    assert_eq!(invalid[0].message, "Invalid extent");
}

#[test]
fn inherited_defaults_yield_to_explicit_values_with_source_spans() {
    let instance = check("container { extent: [1,1,1] }").unwrap();
    assert!(matches!(
        instance.parameters["offset"],
        Argument::Default(ParameterValue::Vec3([1., 2., 3.]))
    ));

    let source = "container { offset: [-4,5,0] extent: [1,1,1] }";
    let instance = check(source).unwrap();
    let Argument::Explicit(value) = &instance.parameters["offset"] else {
        panic!("expected explicit offset");
    };
    assert_eq!(value.inner, ParameterValue::Vec3([-4., 5., 0.]));
    assert_eq!(value.span.context, SourceId(42));
    assert_eq!(&source[value.span.into_range()], "[-4,5,0]");
}

#[test]
fn inherited_child_permissions_accept_descendants_and_validate_their_bodies() {
    let instance = check("container { extent:[2,2,2] leaf first {} leaf second {} }").unwrap();
    let names: Vec<_> = instance
        .children
        .iter()
        .map(|child| child.name.as_deref())
        .collect();
    assert_eq!(names, [Some("first"), Some("second")]);

    let errors = check("container { extent:[2,2,2] leaf { bad: 1 } item {} container {} }")
        .err()
        .unwrap();
    let codes: Vec<_> = errors.iter().map(|error| error.code).collect();
    assert_eq!(codes, ["P0404", "P0402", "P0402"]);
}
