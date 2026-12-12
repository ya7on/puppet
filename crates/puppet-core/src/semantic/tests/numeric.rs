use super::*;
use Constraint::{Gt, Gte, Lt, Lte};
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
                constraints: &[Gte(Int(3)), Lte(Int(64))],
            },
            Parameter {
                name: "weight",
                kind: Type::Float,
                requirement: Requirement::Required,
                constraints: &[Lte(Float(1.25)), Gte(Float(-0.5))],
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
        ("0", "segments", "at least 3"),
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
fn strict_bounds_exclude_endpoints_and_preserve_integer_precision() {
    // The only integer inside the interval cannot be represented by f64.
    const LIMIT: i64 = 1 << 53;
    let registry = ClassRegistry::new(&[Class {
        parent: None,
        parameters: &[
            Parameter {
                name: "count",
                kind: Type::Int,
                requirement: Requirement::Required,
                constraints: &[Gt(Int(LIMIT)), Lt(Int(LIMIT + 2))],
            },
            Parameter {
                name: "weight",
                kind: Type::Float,
                requirement: Requirement::Required,
                constraints: &[Lt(Float(0.5)), Gt(Float(-0.5))],
            },
        ],
        ..LEAF
    }])
    .unwrap();
    let valid = parse("Leaf { count:9007199254740993 weight:0 }").unwrap();
    validate(&valid, &registry).unwrap();
    let doc = parse(
        "Leaf {count:9007199254740992 weight:0.5}
         Leaf {count:9007199254740994 weight:-0.5}",
    )
    .unwrap();
    let errors = validate(&doc, &registry).err().unwrap();
    let messages: Vec<_> = errors.iter().map(|e| e.message.as_str()).collect();
    assert_eq!(
        messages,
        [
            "'count' must be greater than 9007199254740992",
            "'weight' must be less than 0.5",
            "'count' must be less than 9007199254740994",
            "'weight' must be greater than -0.5",
        ]
    );
}
