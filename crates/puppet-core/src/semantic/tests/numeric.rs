use super::*;
use Constraint::{Maximum, Minimum, Positive};
use Value::{Float, Int};

fn numeric_registry() -> ClassRegistry {
    const SETTINGS: Class = Class {
        name: "Settings",
        parameters: &[
            Parameter {
                name: "count",
                kind: Type::Int,
                requirement: Requirement::Optional,
                constraints: &[],
            },
            Parameter {
                name: "segments",
                kind: Type::Int,
                requirement: Requirement::Default(Int(32)),
                constraints: &[Positive, Minimum(Int(3)), Maximum(Int(64))],
            },
            Parameter {
                name: "weight",
                kind: Type::Float,
                requirement: Requirement::Required,
                constraints: &[Maximum(Float(1.25)), Minimum(Float(-0.5))],
            },
        ],
        ..ITEM
    };
    ClassRegistry::new(&[
        Class {
            parent: Some("Settings"),
            ..LEAF
        },
        SETTINGS,
    ])
    .unwrap()
}

#[test]
fn omitted_slots_and_explicit_defaults_preserve_inherited_order_and_origin() {
    let registry = numeric_registry();
    let source = "Leaf {weight:1} Leaf {segments:32 weight:-0.5 count:0}";
    let doc = parse_source(SourceId(21), source).unwrap();
    let tree = validate(&doc, &registry).unwrap();
    let [a, b] = tree.roots[..] else { panic!() };
    let [
        None,
        Some(Argument::Default(Int(32))),
        Some(Argument::Explicit {
            value: Float(1.), ..
        }),
    ] = tree.properties(a)
    else {
        panic!("expected an absent optional, a default and an explicit value")
    };
    for (slot, expected, spelling) in [
        (0, Int(0), "0"),
        (1, Int(32), "32"),
        (2, Float(-0.5), "-0.5"),
    ] {
        let Some(Argument::Explicit { value, span }) = tree.properties(b)[slot] else {
            panic!()
        };
        assert_eq!(value, expected);
        assert_eq!(span.context, SourceId(21));
        assert_eq!(&source[span.into_range()], spelling);
    }
}

#[test]
fn integer_conversion_is_exact_across_the_signed_range() {
    let registry = numeric_registry();
    for number in [i64::MIN, -9007199254740993, 9007199254740993, i64::MAX] {
        let doc = parse(&format!("Leaf {{ count:{number} weight:0 }}")).unwrap();
        let tree = validate(&doc, &registry).unwrap();
        assert_eq!(
            tree.properties(tree.roots[0])[0].unwrap().value(),
            Int(number)
        );
    }
    for (literal, reason) in [
        ("-9223372036854775809", "overflow"),
        ("9223372036854775808", "overflow"),
        ("1.0", "integer literal"),
        ("-0.0", "integer literal"),
        ("1.5", "integer literal"),
        ("x", "integer literal"),
        ("[1]", "integer literal"),
    ] {
        let source = format!("Leaf {{ count:{literal} weight:0 }}");
        let errors = validate(&parse(&source).unwrap(), &registry).err().unwrap();
        assert_eq!(errors.len(), 1);
        assert_eq!(errors[0].code, InvalidValue);
        assert!(errors[0].message.contains("count"));
        assert!(errors[0].message.contains(reason));
        assert_eq!(&source[errors[0].span.into_range()], literal);
    }
}

#[test]
fn inherited_bounds_include_both_endpoints_and_compose_without_cascades() {
    let registry = numeric_registry();
    let doc = parse("Leaf {segments:3 weight:-0.5} Leaf {weight:1.25 segments:64}").unwrap();
    validate(&doc, &registry).unwrap();

    let source = "Leaf {segments:0 weight:-0.51} Leaf {segments:2 weight:1.26}
                  Leaf {segments:65 weight:0} Leaf {segments:3.0 weight:0}";
    let doc = parse_source(SourceId(8), source).unwrap();
    let errors = validate(&doc, &registry).err().unwrap();
    let expected = [
        ("0", "segments", "positive"),
        ("-0.51", "weight", "at least -0.5"),
        ("2", "segments", "at least 3"),
        ("1.26", "weight", "at most 1.25"),
        ("65", "segments", "at most 64"),
        ("3.0", "segments", "integer literal"),
    ];
    assert_eq!(errors.len(), expected.len());
    for (error, (literal, name, reason)) in errors.iter().zip(expected) {
        assert_eq!(error.code, InvalidValue);
        assert_eq!(error.span.context, SourceId(8));
        assert_eq!(&source[error.span.into_range()], literal);
        assert!(error.message.contains(name) && error.message.contains(reason));
        assert!(error.help.is_some());
    }
}

#[test]
fn ordinary_positive_floats_can_be_too_small_to_halve() {
    let registry = registry();
    let doc = parse(&format!("Container {{ extent:0.{}1 }}", "0".repeat(44))).unwrap();
    let tree = validate(&doc, &registry).unwrap();
    assert_eq!(
        tree.properties(tree.roots[0])[0].unwrap().value(),
        Float(f32::from_bits(1))
    );
}

#[test]
fn box_dimension_diagnostics_are_independent_of_constraint_order() {
    use crate::classes::{BOX, DEPTH, HEIGHT, WIDTH};
    const REVERSED: Parameter = Parameter {
        constraints: &[Constraint::BoxHalfExtent, Positive],
        ..WIDTH
    };
    let registry = ClassRegistry::new(&[Class {
        parent: None,
        parameters: &[REVERSED, HEIGHT, DEPTH],
        ..BOX
    }])
    .unwrap();
    let tiny = format!("0.{}1", "0".repeat(44));
    for (width, reason) in [
        ("-2", "must be positive"),
        ("0", "must be positive"),
        ("-0.0", "must be positive"),
        (tiny.as_str(), "too small to halve"),
    ] {
        let source = format!("Box {{width:{width} height:1 depth:1}}");
        let doc = parse(&source).unwrap();
        let expected = crate::analyze(&doc).unwrap_err();
        let actual = validate(&doc, &registry).err().unwrap();
        assert_eq!(actual, expected, "width {width}");
        assert_eq!(actual.len(), 1, "width {width}");
        assert!(
            actual[0].message.contains(reason),
            "width {width}: {actual:?}"
        );
        assert_eq!(&source[actual[0].span.into_range()], width);
    }
}
