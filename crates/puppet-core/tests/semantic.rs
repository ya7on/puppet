use glam::vec3;
use puppet_core::{Primitive, analyze_scene};
use puppet_parser::{
    Diagnostic,
    DiagnosticCode::{DuplicateDeclaration, InvalidStructure, InvalidValue, MissingDeclaration},
    parse,
};

fn errors(source: &str) -> Vec<Diagnostic> {
    analyze_scene(&parse(source).expect("valid syntax")).unwrap_err()
}

#[test]
fn builds_named_and_anonymous_boxes_in_order() {
    let source = "Box base { depth: 4 position_y: 2.5 position_x: -1 width: 2 height: 3 }
                  Box { width:1 height:1 depth:1 } Box {width:2 height:2 depth:2}";
    let scene = analyze_scene(&parse(source).unwrap()).unwrap().into_scene();
    let nodes = scene.nodes();
    assert_eq!(nodes.len(), 3);
    assert_eq!(nodes[0].name.as_deref(), Some("base"));
    assert_eq!(nodes[0].transform.position, vec3(-1., 2.5, 0.));
    assert_eq!(
        *nodes[0].geometry().unwrap(),
        Primitive::Box {
            size: vec3(2., 3., 4.)
        }
    );
    assert_eq!(nodes[1].name, None);
    assert_eq!(nodes[1].transform.position, vec3(0., 0., 0.));
}

#[test]
fn size_is_unknown_and_does_not_supply_any_dimension() {
    let source = "Box { size: 1 }";
    let diagnostics = errors(source);
    assert_eq!(diagnostics.len(), 4);
    let unknown = &diagnostics[0];
    assert_eq!(unknown.code, InvalidStructure);
    assert_eq!(&source[unknown.span.into_range()], "size");
    for (missing, name) in diagnostics[1..].iter().zip(["width", "height", "depth"]) {
        assert_eq!(missing.code, MissingDeclaration);
        assert_eq!(missing.label, format!("missing {name}"));
        assert!(unknown.help.as_deref().unwrap().contains(name));
    }
}

#[test]
fn each_dimension_requires_one_positive_number() {
    for (name, others) in [
        ("width", "height:2 depth:3"),
        ("height", "width:1 depth:3"),
        ("depth", "width:1 height:2"),
    ] {
        for invalid in ["0", "-0.0", "-1", "large"] {
            let source = format!("Box {{ {others} {name}:{invalid} }}");
            let diagnostics = errors(&source);
            assert_eq!(diagnostics.len(), 1, "{source}");
            assert_eq!(diagnostics[0].code, InvalidValue);
            assert!(diagnostics[0].message.contains(name));
            assert_eq!(&source[diagnostics[0].span.into_range()], invalid);
        }
    }
}

#[test]
fn schema_errors_point_to_the_offending_syntax() {
    for (source, code, target) in [
        ("// empty", MissingDeclaration, ""),
        ("sphere {}", InvalidStructure, "sphere"),
        (
            "Box {width:1 height:1 depth:1 Unknown child {width:1 height:1 depth:1}}",
            InvalidStructure,
            "Unknown",
        ),
        (
            "Box {width:1 height:1 depth:1 colour: green}",
            InvalidStructure,
            "colour",
        ),
        ("Box {height:1 depth:1}", MissingDeclaration, "Box"),
        (
            "Box {width:1 height:2 depth:3 position:1}",
            InvalidStructure,
            "position",
        ),
        ("Box {width:1 height:2 depth:3 X:1}", InvalidStructure, "X"),
        ("Box {width:1 height:x depth:3}", InvalidValue, "x"),
        (
            "Box {width:1 height:2 depth:3 position_y:bad}",
            InvalidValue,
            "bad",
        ),
        (
            "Box {width:1 height:2 depth:3 position_z:9999999999999999999999999999999999999999}",
            InvalidValue,
            "9999999999999999999999999999999999999999",
        ),
        ("Box {width:1 height:0 depth:3}", InvalidValue, "0"),
        ("Box {width:1 height:-2 depth:3}", InvalidValue, "-2"),
    ] {
        let errors = errors(source);
        assert_eq!(errors.len(), 1, "{source}: {errors:?}");
        assert_eq!(errors[0].code, code, "{source}");
        assert!(errors[0].help.is_some(), "{source}");
        assert_ne!(errors[0].label, "here", "{source}");
        assert_eq!(&source[errors[0].span.into_range()], target);
        if target == "Box" && code == InvalidStructure {
            assert_eq!(errors[0].span.start, source.rfind("Box").unwrap());
        }
    }
}

#[test]
fn rejects_nonzero_values_that_round_to_zero_at_either_precision() {
    for zeros in [45, 323] {
        let tiny = format!("0.{}1", "0".repeat(zeros));
        let source = format!("Box {{width:1 height:{tiny} depth:1 position_x:-{tiny}}}");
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
    let source = format!("Box {{width:0.{}1 height:-1 depth:1}}", "0".repeat(44));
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
        "Box {{width:1 height:1 depth:1 position_x:-0.00 position_y:0.0 position_z:0.{}1}}",
        "0".repeat(44)
    );
    let scene = analyze_scene(&parse(&source).unwrap())
        .unwrap()
        .into_scene();
    assert_eq!(
        scene.nodes()[0].transform.position,
        vec3(0., 0., f32::from_bits(1))
    );
}

#[test]
fn duplicates_reference_the_first_occurrence() {
    let source = "Box a {width:1 height:2 depth:3 width:4}
                  Box a {width:2 height:2 depth:2}
                  Box a {width:1 height:1 depth:1}";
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
        source.find("width").unwrap()
    );
    assert_eq!(errors[2].span.start, source.find("width:4").unwrap());
}

#[test]
fn collects_multiple_errors_in_one_pass() {
    let errors = errors("Box {width:0 height:1 depth:-2 colour:red} Box other {width:1 depth:1}");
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
        (
            "width:1 height:2 position_x:1 position_y:2 position_z:3",
            &[MissingDeclaration][..],
        ),
        (
            "width:1 depth:2 height:bad position_x:1 position_y:2 position_z:3",
            &[InvalidValue],
        ),
        ("width:1 height:2 depth:3 position_x:bad", &[InvalidValue]),
        (
            "height:1 depth:1 position_x:bad position_x:1 position_y:2 position_z:3",
            &[InvalidValue, DuplicateDeclaration, MissingDeclaration],
        ),
    ] {
        let diagnostics = errors(&format!("Box {{ {body} }}"));
        let actual: Vec<_> = diagnostics.iter().map(|error| error.code).collect();
        assert_eq!(actual, codes, "{body}");
    }
}

#[test]
fn class_names_are_case_sensitive_and_instance_names_keep_their_spelling() {
    let unknown = errors("Unknown {}");
    for kind in ["box", "BOX", "bOx"] {
        let source = format!("{kind} body {{ width:1 height:2 depth:3 }}");
        let diagnostics = errors(&source);
        assert_eq!(diagnostics.len(), 1, "{kind}");
        let error = &diagnostics[0];
        assert_eq!(error.code, InvalidStructure, "{kind}");
        assert_eq!(error.message, format!("Unknown block type '{kind}'"));
        assert_eq!(error.label, unknown[0].label, "{kind}");
        assert_eq!(error.help, unknown[0].help, "{kind}");
        assert_eq!(&source[error.span.into_range()], kind);
    }

    let doc =
        parse("Box box { width:1 height:2 depth:3 } Box Box { width:3 height:2 depth:1 }").unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    assert_eq!(scene.nodes()[0].name.as_deref(), Some("box"));
    assert_eq!(scene.nodes()[1].name.as_deref(), Some("Box"));
}

#[test]
fn grouping_classes_accept_only_their_own_properties() {
    let doc = parse("Object parts {} Spatial pivot { position_x:1 } Sphere { radius:1 }").unwrap();
    analyze_scene(&doc).unwrap();
    for source in ["Object { position_x:1 }", "Spatial { material:m }"] {
        assert!(
            errors(source)[0].message.contains("Unknown property"),
            "{source}"
        );
    }
}

#[test]
fn unregistered_names_report_unknown_blocks() {
    for name in ["Primitive", "object3d"] {
        let source = format!("{name} {{ width: 0 }}");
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
fn reports_names_before_body_errors_and_checks_nested_blocks() {
    let source = "Box a { width:1 depth:1 bad:0 unknown {height:1} bad:1 Box {width:1 depth:1} position_z:no }
                  Box a {width:1 height:1 depth:1}";
    let diagnostics = errors(source);
    let codes: Vec<_> = diagnostics.iter().map(|e| e.code).collect();
    assert_eq!(
        codes,
        [
            DuplicateDeclaration,
            InvalidStructure,
            InvalidStructure,
            DuplicateDeclaration,
            MissingDeclaration,
            InvalidValue,
            MissingDeclaration
        ]
    );
    assert_eq!(diagnostics[2].message, "Unknown block type 'unknown'");
    assert_eq!(diagnostics[3].previous, Some(diagnostics[1].span));
    assert_eq!(diagnostics[3].span.start, source.rfind("bad").unwrap());
}

#[test]
fn dimensions_must_survive_halving_even_when_representable() {
    let tiny = format!("0.{}1", "0".repeat(44));
    let source = format!("Box {{ width:1 height:1 depth:{tiny} }}");
    let diagnostics = errors(&source);
    assert_eq!(diagnostics.len(), 1);
    assert_eq!(diagnostics[0].code, InvalidValue);
    assert_eq!(&source[diagnostics[0].span.into_range()], tiny);
}

#[test]
fn lowers_example_models_with_explicit_and_inherited_positions() {
    let tower = analyze_scene(&parse(include_str!("../../../examples/box.puppet")).unwrap())
        .unwrap()
        .into_scene();
    let cube = analyze_scene(&parse(include_str!("../../../examples/cube.puppet")).unwrap())
        .unwrap()
        .into_scene();
    let nodes: Vec<_> = tower
        .nodes()
        .iter()
        .chain(cube.nodes())
        .filter(|node| node.geometry().is_some())
        .map(|node| {
            let Primitive::Box { size } = *node.geometry().unwrap() else {
                panic!("expected a box")
            };
            (node.name.as_deref(), node.transform.position, size)
        })
        .collect();
    assert_eq!(
        nodes,
        [
            (Some("base"), vec3(0., 0.25, 0.), vec3(4., 0.5, 3.)),
            (Some("tower"), vec3(0., 1.5, 0.), vec3(1., 2., 1.)),
            (Some("cube"), glam::Vec3::ZERO, glam::Vec3::ONE),
        ]
    );
}

#[test]
fn rounds_decimal_literals_once_to_the_nearest_float() {
    // Just above the midpoint between 1 and its next f32 neighbor. Parsing
    // through f64 would erase the final digit and round the tie down to 1.
    let above = "1.000000059604644775390625000001";
    let source = format!(
        "Box {{width:{above} height:1.000000059604644775390625 depth:16777217 position_x:{above} position_y:-0 position_z:-0.0}}"
    );
    let scene = analyze_scene(&parse(&source).unwrap())
        .unwrap()
        .into_scene();
    let node = &scene.nodes()[0];
    let next = 1.0_f32.next_up();
    assert_eq!(
        *node.geometry().unwrap(),
        Primitive::Box {
            size: vec3(next, 1., 16777216.)
        }
    );
    assert_eq!(node.transform.position[0], next);
    assert_eq!(node.transform.position[1].to_bits(), (-0.0_f32).to_bits());
    assert_eq!(node.transform.position[2].to_bits(), (-0.0_f32).to_bits());
}

#[test]
fn accepts_extreme_finite_floats_when_box_half_extents_survive() {
    let max = "340282346638528859811704183484516925440";
    let tiny = format!("0.{}3", "0".repeat(44));
    let source =
        format!("Box {{width:{max} height:1 depth:{tiny} position_x:-{max} position_z:{max}}}");
    let meshes = analyze_scene(&parse(&source).unwrap())
        .unwrap()
        .into_scene()
        .into_meshes();
    let node = &meshes.nodes()[0];
    assert_eq!(node.transform.position, vec3(f32::MIN, 0., f32::MAX));
    for glam::Vec3 { x, y, z } in &node.geometry().unwrap().positions {
        assert_eq!(x.abs(), f32::MAX * 0.5);
        assert_eq!(y.abs(), 0.5);
        assert_eq!(z.abs(), f32::from_bits(1));
    }
}

#[test]
fn reports_dimension_and_coordinate_errors_independently_at_their_own_spans() {
    let huge = "9".repeat(400);
    let tiny = format!("-0.{}1", "0".repeat(400));
    let source = format!(
        "// 📦\nBox {{width:bad height:2 depth:3 position_x:left position_y:{huge} position_z:{tiny}}}"
    );
    let doc = puppet_parser::parse_source(puppet_parser::span::SourceId(5), &source).unwrap();
    let diagnostics = analyze_scene(&doc).unwrap_err();
    let expected = [
        ("bad", "number", "'width'"),
        ("left", "number", "'position_x'"),
        (huge.as_str(), "overflow", "'position_y'"),
        (tiny.as_str(), "underflow", "'position_z'"),
    ];
    assert_eq!(diagnostics.len(), expected.len());
    for (error, (literal, detail, target)) in diagnostics.iter().zip(expected) {
        assert_eq!(error.span.context, doc.source);
        assert_eq!(&source[error.span.into_range()], literal);
        assert_eq!(error.code, InvalidValue);
        assert!(error.message.contains(detail) && error.message.contains(target));
    }
}

#[test]
fn distinguishes_underflow_from_a_nonzero_subnormal_at_the_rounding_boundary() {
    // These differ just beyond f64 precision on either side of 2^-150.
    let prefix = format!("0.{}7006492321624085", "0".repeat(45));
    let below = format!("{prefix}3");
    let above = format!("{prefix}4");
    let source = format!("Box {{width:1 height:2 depth:3 position_x:{below} position_y:{above}}}");
    let diagnostics = errors(&source);
    assert_eq!(diagnostics.len(), 1);
    assert!(diagnostics[0].message.contains("underflow"));
    assert_eq!(&source[diagnostics[0].span.into_range()], below);
}

#[test]
fn box_width_must_survive_halving_after_a_single_rounding() {
    // The midpoint between the two smallest positive f32 values is 3 × 2^-150.
    // Rounding through f64 would move the lower literal onto the midpoint.
    let prefix = format!("0.{}2101947696487225", "0".repeat(44));
    let below = format!("{prefix}6");
    let above = format!("{prefix}7");
    let midpoint = format!("{:.150}", f64::from(f32::from_bits(3)) * 0.5);
    let source = format!("Box {{width:{below} height:1 depth:1}}");
    let diagnostics = errors(&source);
    assert_eq!(diagnostics.len(), 1);
    let error = &diagnostics[0];
    assert_eq!(error.code, InvalidValue);
    assert_eq!(&source[error.span.into_range()], below);
    assert!(error.label.contains("half"), "{error:?}");

    for width in [midpoint, above] {
        let source = format!("Box {{width:{width} height:1 depth:1}}");
        let scene = analyze_scene(&parse(&source).unwrap())
            .unwrap()
            .into_scene();
        assert_eq!(
            *scene.nodes()[0].geometry().unwrap(),
            Primitive::Box {
                size: vec3(f32::from_bits(2), 1., 1.)
            },
            "{width}"
        );
    }
}

#[test]
fn coordinates_default_independently_and_do_not_leak_between_boxes() {
    let doc = parse(
        "Box {position_z:3 width:1 height:1 depth:1}
         Box {width:1 position_x:-1 height:1 depth:1}
         Box {width:1 height:1 depth:1 position_y:2}",
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let centers: Vec<_> = scene
        .nodes()
        .iter()
        .map(|node| node.transform.position)
        .collect();
    assert_eq!(
        centers,
        [vec3(0., 0., 3.), vec3(-1., 0., 0.), vec3(0., 2., 0.)]
    );
}

#[test]
fn short_coordinates_are_unknown_and_help_lists_the_full_names() {
    for axis in ["x", "y", "z"] {
        let source = format!("Sphere {{radius:1 {axis}:2}}");
        let diagnostics = errors(&source);
        let [error] = diagnostics.as_slice() else {
            panic!("{source}: {diagnostics:?}")
        };
        assert_eq!(error.code, InvalidStructure, "{source}");
        assert_eq!(&source[error.span.into_range()], axis, "{source}");
        assert!(
            error
                .help
                .as_ref()
                .unwrap()
                .contains(&format!("position_{axis}")),
            "{error:?}"
        );
    }
}

#[test]
fn scale_must_be_positive_and_rotation_must_be_numeric() {
    for (property, literal) in [
        ("scale_x", "0"),
        ("scale_y", "-0.0"),
        ("scale_z", "-0.5"),
        ("scale_x", "large"),
        ("rotation_z", "left"),
    ] {
        let source = format!("Sphere {{radius:1 {property}:{literal}}}");
        let diagnostics = errors(&source);
        let [error] = diagnostics.as_slice() else {
            panic!("{source}: {diagnostics:?}")
        };
        assert_eq!(error.code, InvalidValue, "{source}");
        assert!(error.message.contains(property), "{error:?}");
        assert_eq!(&source[error.span.into_range()], literal, "{source}");
    }
}

#[test]
fn a_shape_keeps_its_geometry_when_it_contains_another_shape() {
    let doc = parse("Box body { width:1 height:2 depth:3 Sphere head { radius:0.5 } }").unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let [body, head] = scene.nodes() else {
        panic!("expected the box and its nested sphere")
    };
    assert_eq!(
        *body.geometry().unwrap(),
        Primitive::Box {
            size: vec3(1., 2., 3.)
        },
        "outer box"
    );
    assert!(
        matches!(
            *head.geometry().unwrap(),
            Primitive::Sphere { radius: 0.5, .. }
        ),
        "inner sphere"
    );
}

#[test]
fn groups_require_geometry_somewhere_in_the_document() {
    for source in ["Object {}", "Spatial { Object { Material paint {} } }"] {
        let diagnostics = errors(source);
        assert_eq!(diagnostics.len(), 1, "{source}");
        assert_eq!(diagnostics[0].code, MissingDeclaration, "{source}");
        assert_eq!(diagnostics[0].span.start, 0, "first block in {source}");
    }
}

#[test]
fn deepest_allowed_shape_counts_as_geometry() {
    let nested = |groups| {
        format!(
            "{}Sphere {{radius:1}}{}",
            "Spatial {".repeat(groups),
            "}".repeat(groups)
        )
    };
    let doc = parse(&nested(31)).unwrap();
    analyze_scene(&doc).unwrap();
    let errors = parse(&nested(32)).unwrap_err();
    assert_eq!(errors[0].code, puppet_parser::DiagnosticCode::InvalidSyntax);
}

#[test]
fn meshing_keeps_transform_only_roots_without_allocating_materials_for_them() {
    let doc = parse(
        "Object {} Spatial pivot { position_z:2 rotation_x:30 scale_y:4 }
                     Sphere { radius:1 material:paint } Material paint {}",
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let roots = scene.roots().to_vec();
    let meshes = scene.into_meshes();
    assert_eq!(meshes.roots(), roots, "stable root IDs");
    let [pivot, sphere] = meshes.roots() else {
        panic!("expected two spatial roots")
    };
    let group = &meshes.nodes()[pivot.index()];
    assert_eq!(group.name.as_deref(), Some("pivot"), "group name");
    assert_eq!(
        group.transform,
        puppet_core::Transform {
            position: vec3(0., 0., 2.),
            rotation: vec3(30., 0., 0.),
            scale: vec3(1., 4., 1.)
        },
        "group transform"
    );
    assert!(
        group.geometry().is_none() && group.material().is_none(),
        "empty group"
    );
    assert_eq!(meshes.materials().len(), 1, "only paint");
    assert!(
        meshes.nodes()[sphere.index()].geometry().is_some(),
        "sphere mesh"
    );
}
