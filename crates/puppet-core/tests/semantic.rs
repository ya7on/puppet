use puppet_core::{Primitive, analyze};
use puppet_parser::{
    Diagnostic,
    DiagnosticCode::{DuplicateDeclaration, InvalidStructure, InvalidValue, MissingDeclaration},
    parse,
};

fn errors(source: &str) -> Vec<Diagnostic> {
    analyze(&parse(source).expect("valid syntax")).unwrap_err()
}

#[test]
fn builds_named_and_anonymous_boxes_in_order() {
    let source = "box base { position: [-1, 2.5, 0] size: [2, 3, 4] }
                  box { size: [1,1,1] } box {size:[2,2,2]}";
    let scene = analyze(&parse(source).unwrap()).unwrap();
    let nodes = scene.nodes();
    assert_eq!(nodes.len(), 3);
    assert_eq!(nodes[0].name.as_deref(), Some("base"));
    assert_eq!(nodes[0].position, [-1., 2.5, 0.]);
    assert_eq!(nodes[0].geometry, Primitive::Box { size: [2., 3., 4.] });
    assert_eq!(nodes[1].name, None);
    assert_eq!(nodes[1].position, [0.; 3]);
}

#[test]
fn schema_errors_point_to_the_offending_syntax() {
    for (source, code, target) in [
        ("// empty", MissingDeclaration, ""),
        ("sphere {}", InvalidStructure, "sphere"),
        (
            "box {size:[1,1,1] box child {size:[1,1,1]}}",
            InvalidStructure,
            "box",
        ),
        (
            "box {size:[1,1,1] colour: green}",
            InvalidStructure,
            "colour",
        ),
        ("box {}", MissingDeclaration, "box"),
        ("box {size:1}", InvalidValue, "1"),
        ("box {size:[1,2]}", InvalidValue, "[1,2]"),
        (
            "box {size:[1,2,3] position:[1,2,3,4]}",
            InvalidValue,
            "[1,2,3,4]",
        ),
        ("box {size:[1,x,3]}", InvalidValue, "x"),
        ("box {size:[1,[2],3]}", InvalidValue, "[2]"),
        (
            "box {size:[1,2,3] position:[0,0,9999999999999999999999999999999999999999]}",
            InvalidValue,
            "9999999999999999999999999999999999999999",
        ),
        ("box {size:[1,0,3]}", InvalidValue, "0"),
        ("box {size:[1,-2,3]}", InvalidValue, "-2"),
    ] {
        let errors = errors(source);
        assert_eq!(errors.len(), 1, "{source}: {errors:?}");
        assert_eq!(errors[0].code, code, "{source}");
        assert!(errors[0].help.is_some(), "{source}");
        assert_ne!(errors[0].label, "here", "{source}");
        assert_eq!(&source[errors[0].span.into_range()], target);
        if target == "box" && code == InvalidStructure {
            assert_eq!(errors[0].span.start, source.rfind("box").unwrap());
        }
    }
}

#[test]
fn rejects_nonzero_components_that_round_to_zero_at_either_precision() {
    for zeros in [45, 323] {
        let tiny = format!("0.{}1", "0".repeat(zeros));
        let source = format!("box {{size:[1,{tiny},1] position:[-{tiny},0,0]}}");
        let diagnostics = errors(&source);
        assert_eq!(diagnostics.len(), 2);
        for (error, literal) in diagnostics.iter().zip([tiny.clone(), format!("-{tiny}")]) {
            assert_eq!(error.code, InvalidValue);
            assert_eq!(error.label, "rounds to zero");
            assert_eq!(&source[error.span.into_range()], literal);
        }
    }
}

#[test]
fn distinguishes_rounding_to_zero_during_halving_from_a_negative_dimension() {
    let source = format!("box {{size:[0.{}1, -1, 1]}}", "0".repeat(44));
    let diagnostics = errors(&source);
    assert_eq!(diagnostics.len(), 2);
    assert!(diagnostics.iter().all(|error| error.code == InvalidValue));
    assert!(diagnostics[0].label.contains("half"));
    assert!(diagnostics[1].label.contains("positive"));
    assert_ne!(diagnostics[0].help, diagnostics[1].help);
}

#[test]
fn accepts_signed_zero_and_the_smallest_nonzero_position() {
    let source = format!(
        "box {{size:[1,1,1] position:[-0.00,0.0,0.{}1]}}",
        "0".repeat(44)
    );
    let scene = analyze(&parse(&source).unwrap()).unwrap();
    assert_eq!(scene.nodes()[0].position, [0., 0., f32::from_bits(1)]);
}

#[test]
fn duplicates_reference_the_first_occurrence() {
    let source = "box a {size:[1,2,3] size:[4,5,6]} box a {size:[2,2,2]} box a {size:[1,1,1]}";
    let errors = errors(source);
    assert_eq!(errors.len(), 3);
    for error in &errors[..2] {
        assert_eq!(error.code, DuplicateDeclaration);
        assert_eq!(error.previous.unwrap().start, source.find('a').unwrap());
        assert_eq!(&source[error.span.into_range()], "a");
    }
    assert_eq!(errors[2].code, DuplicateDeclaration);
    assert_ne!(errors[0].help, errors[2].help);
    assert_eq!(
        errors[2].previous.unwrap().start,
        source.find("size").unwrap()
    );
    assert_eq!(errors[2].span.start, source.find("size:[4").unwrap());
}

#[test]
fn collects_multiple_errors_in_one_pass() {
    let errors = errors("box {size:[0,1,-2] colour:red} box other {}");
    let codes: Vec<_> = errors.iter().map(|e| e.code).collect();
    assert_eq!(
        codes,
        [
            InvalidValue,
            InvalidValue,
            InvalidStructure,
            MissingDeclaration
        ]
    );
}

#[test]
fn distinguishes_missing_properties_from_invalid_values() {
    for (body, codes) in [
        ("position:[1,2,3]", &[MissingDeclaration][..]),
        ("size:1 position:[1,2,3]", &[InvalidValue]),
        ("size:[1,2,3] position:bad", &[InvalidValue]),
        (
            "position:bad position:[1,2,3]",
            &[InvalidValue, DuplicateDeclaration, MissingDeclaration],
        ),
    ] {
        let diagnostics = errors(&format!("box {{ {body} }}"));
        let actual: Vec<_> = diagnostics.iter().map(|error| error.code).collect();
        assert_eq!(actual, codes, "{body}");
    }
}

#[test]
fn abstract_classes_keep_unknown_block_diagnostics() {
    for name in ["object", "spatial", "primitive", "object3d"] {
        let source = format!("{name} {{ size: 0 }}");
        let diagnostics = errors(&source);
        assert_eq!(diagnostics.len(), 1);
        assert_eq!(diagnostics[0].code, InvalidStructure);
        assert_eq!(
            diagnostics[0].message,
            format!("Unknown block type '{name}'")
        );
        assert_eq!(&source[diagnostics[0].span.into_range()], name);
    }
}

#[test]
fn reports_names_before_body_errors_and_skips_forbidden_children() {
    let source = "box a { bad:0 unknown {size:1} bad:1 box {} position:no } box a {size:[1,1,1]}";
    let diagnostics = errors(source);
    let codes: Vec<_> = diagnostics.iter().map(|e| e.code).collect();
    assert_eq!(
        codes,
        [
            DuplicateDeclaration,
            InvalidStructure,
            InvalidStructure,
            DuplicateDeclaration,
            InvalidStructure,
            InvalidValue,
            MissingDeclaration
        ]
    );
    assert_eq!(
        diagnostics[2].message,
        "'box' cannot contain a 'unknown' block"
    );
    assert_eq!(diagnostics[3].previous, Some(diagnostics[1].span));
    assert_eq!(diagnostics[3].span.start, source.rfind("bad").unwrap());
}

#[test]
fn dimensions_must_survive_halving_even_when_representable() {
    let tiny = format!("0.{}1", "0".repeat(44));
    let source = format!("box {{ size:[1,1,{tiny}] }}");
    let diagnostics = errors(&source);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, InvalidValue);
    assert_eq!(&source[diagnostics[0].span.into_range()], tiny);
}

#[test]
fn lowers_example_models_with_explicit_and_inherited_positions() {
    let tower = analyze(&parse(include_str!("../../../examples/box.puppet")).unwrap()).unwrap();
    let cube = analyze(&parse(include_str!("../../../examples/cube.puppet")).unwrap()).unwrap();
    let nodes: Vec<_> = tower
        .nodes()
        .iter()
        .chain(cube.nodes())
        .map(|node| {
            let Primitive::Box { size } = node.geometry;
            (node.name.as_deref(), node.position, size)
        })
        .collect();
    assert_eq!(
        nodes,
        [
            (Some("base"), [0., 0.25, 0.], [4., 0.5, 3.]),
            (Some("tower"), [0., 1.5, 0.], [1., 2., 1.]),
            (Some("cube"), [0.; 3], [1.; 3]),
        ]
    );
}
