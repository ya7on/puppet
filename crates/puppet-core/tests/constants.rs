use puppet_core::{Primitive, analyze, analyze_scene, check};
use puppet_parser::{DiagnosticCode, parse};
use std::fmt::Write;

#[test]
fn changing_one_dimension_moves_the_reels_and_resizes_the_panel() {
    let source = include_str!("../../../examples/reels.puppet");
    for (width, step, panel) in [("0.06", 0.064, 0.188), ("0.1", 0.104, 0.308)] {
        let doc = parse(&source.replace("0.06", width)).unwrap();
        assert!(check(&doc).unwrap().is_empty(), "no warnings");
        let scene = analyze(&doc).unwrap().into_scene();
        let [_, left, center, right, deck] = scene.nodes() else {
            panic!("only spatial nodes")
        };
        assert!(
            (left.transform.position[0] + step).abs() < 1e-6,
            "left reel at {width}"
        );
        assert_eq!(center.transform.position[0], 0., "center reel");
        assert!(
            (right.transform.position[0] - step).abs() < 1e-6,
            "right reel at {width}"
        );
        let Some(Primitive::Box { size }) = deck.geometry() else {
            panic!("deck box")
        };
        assert!((size[0] - panel).abs() < 1e-6, "panel width at {width}");
        assert!((size[1] - 0.26).abs() < 1e-6, "panel height");
        assert!(
            (deck.transform.position[1] - 0.174).abs() < 1e-6,
            "center above gap"
        );
    }
}

#[test]
fn precedence_left_associativity_and_signs_work_without_whitespace() {
    for (expression, expected) in [
        ("1+2*3", 7.),
        ("(1+2)*3", 9.),
        ("24/4/2", 3.),
        ("7-3-2", 2.),
        ("1-2", -1.),
        ("1 -2", -1.),
        ("2--3", 5.),
        ("2*-3", -6.),
        ("-(-x)", 3.),
        ("- (x+1)", -4.),
        ("2/4", 0.5),
        ("1.0-x", -2.),
        ("x*0.5+1", 2.5),
        ("x / // divisor\n 2", 1.5),
        ("x/2*2", 3.),
        ("-0.0 / 2", -0.0),
        ("0.0*3", 0.),
        ("2.0-2.0", 0.),
        ("-(2.5)", -2.5),
        ("1 - - 2", 3.),
    ] {
        let doc = parse(&format!(
            "Sphere {{radius:1 position_x:{expression} }} const x=3"
        ))
        .unwrap();
        let scene = analyze_scene(&doc).unwrap().into_scene();
        assert_eq!(
            scene.nodes()[0].transform.position[0].to_bits(),
            f32::to_bits(expected),
            "{expression}"
        );
    }
}

#[test]
fn forward_constants_can_share_dependencies_in_arrays_and_track_keys() {
    let doc=parse(r#"
        const twice = side + side
        ExtrudedPolygon step {points:[[0,0],[twice,0],[0,side+1]] height:side/2}
        const side = unit
        Track rise {target:step parameter:"position_y" keys:[[0,-side],[twice/2,twice,"linear"],[twice,side/2]]}
        Animation ascent {tracks:[rise]}
        const unit = 2
    "#).unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    assert_eq!(
        scene.nodes()[0].geometry(),
        Some(&Primitive::ExtrudedPolygon {
            height: 1.,
            points: vec![glam::Vec2::ZERO, glam::vec2(4., 0.), glam::vec2(0., 3.)]
        }),
        "outline and extrusion"
    );
    let keys = &scene.animations()[0].channels[0].keys;
    assert_eq!(keys[0].value[1], -2., "negated key");
    assert_eq!(keys[1].time, 2., "time expression");
    assert_eq!(keys[2].value[1], 1., "division in Any slot");
}

#[test]
fn integer_math_preserves_exact_seeds_and_dimensions() {
    let doc = parse(
        r#"
        const min=- 9223372036854775808
        const samples=2*3
        WhiteNoise n { seed:min+1 scale: samples }
        Texture {input:n width:samples height:9007199254740993-9007199254740991 output:"noise.png"}
    "#,
    )
    .unwrap();
    let literal = parse(
        r#"
        WhiteNoise n {seed:-9223372036854775807 scale:6}
        Texture {input:n width:6 height:2 output:"noise.png"}
    "#,
    )
    .unwrap();
    let render = |doc| {
        let analysis = analyze(doc).unwrap();
        let Some(puppet_core::Resource::Texture(texture)) = analysis.resources().next() else {
            panic!("texture export")
        };
        texture.render()
    };
    assert_eq!(
        render(&doc),
        render(&literal),
        "Int arithmetic matches explicit inputs"
    );
}

#[test]
fn invalid_values_mark_the_operation_or_property_and_never_fall_back_to_defaults() {
    for (input, marked, reason) in [
        ("const n=1/0", "/", "Division by zero"),
        ("const n=1/(-0.0)", "/", "Division by zero"),
        ("const n=9223372036854775807+1", "+", "Integer overflow"),
        ("const n=-9223372036854775808-1", "-", "Integer overflow"),
        ("const n=9223372036854775807*2", "*", "Integer overflow"),
        (
            "const m=-9223372036854775808 const n=-m",
            "-",
            "Integer overflow",
        ),
        (
            "const n=-(9223372036854775808)",
            "9223372036854775808",
            "Integer overflow",
        ),
        (
            "const n=9223372036854775808",
            "9223372036854775808",
            "Integer overflow",
        ),
        (
            "const n=300000000000000000000000000000000000000.0*2",
            "*",
            "Float overflow",
        ),
        (
            "const n=0.000000000000000000000000000000000000000000001/2",
            "/",
            "Float underflow",
        ),
        ("const n=missing+2", "missing", "Unknown numeric constant"),
        ("const n=1 const m=N", "N", "Unknown numeric constant"),
        ("const n=1 Sphere {radius:n-n}", "n-n", "radius"),
        ("Sphere {radius:2 segments:12/2}", "12/2", "integer"),
        ("const n=6.0 Sphere {radius:2 segments:n}", "n", "integer"),
        (
            "const n=1 Sphere {radius:2 segments:n+1}",
            "n+1",
            "segments",
        ),
        ("const n=1 Sphere {radius:1 material:n}", "n", "constant"),
        ("const n=1 Sphere {radius:1 smooth_faces:n}", "n", "boolean"),
        ("const n=1 Material {albedo_color:n}", "n", "color"),
        (
            "const n=1 Model {output:n input:ball} Sphere ball {radius:1}",
            "n",
            "string",
        ),
    ] {
        let doc = parse(input).unwrap();
        let errors = check(&doc).unwrap_err();
        assert_eq!(
            analyze(&doc).unwrap_err(),
            errors,
            "same check and bake errors for {input}"
        );
        let [error] = errors.as_slice() else {
            panic!("{input}: {errors:?}")
        };
        assert_eq!(error.code, DiagnosticCode::InvalidValue, "{input}");
        assert_eq!(&input[error.span.into_range()], marked, "{input}");
        assert!(error.message.contains(reason), "{input}: {error:?}");
        assert!(error.help.is_some(), "{input}");
    }
}

#[test]
fn cycles_fail_once_at_the_closing_reference_even_when_unused() {
    for source in [
        "const a=a",
        "const a=b+1 const b=c const c=a",
        "Sphere {radius:a height_bad:2} const a=b const b=a",
    ] {
        let errors = check(&parse(source).unwrap()).unwrap_err();
        let cycle = &errors[0];
        assert!(cycle.message.contains("Cyclic"), "{errors:?}");
        assert_eq!(cycle.span.start, source.rfind('a').unwrap(), "{source}");
        assert_eq!(
            cycle.related.as_ref().unwrap().span.start,
            source.find("const a").unwrap() + 6,
            "cycle start"
        );
        assert_eq!(
            errors.len(),
            if source.contains("height_bad") { 2 } else { 1 },
            "no cascades"
        );
    }
}

#[test]
fn constants_and_nested_objects_share_one_namespace_in_source_order() {
    for source in [
        "const shared=1 const shared=2",
        "Object {Object shared {}} const shared=1",
        "const shared=1 Object {Object shared {}}",
    ] {
        let errors = check(&parse(source).unwrap()).unwrap_err();
        let [error] = errors.as_slice() else {
            panic!("{errors:?}")
        };
        assert_eq!(error.code, DiagnosticCode::DuplicateDeclaration, "{source}");
        assert_eq!(
            error.span.start,
            source.rfind("shared").unwrap(),
            "later declaration"
        );
        assert_eq!(
            error.previous.unwrap().start,
            source.find("shared").unwrap(),
            "first declaration"
        );
    }
}

#[test]
fn deep_forward_chains_and_repeated_references_are_stack_safe() {
    let mut source = String::from("Sphere {radius:c0}");
    for i in 0..10000 {
        writeln!(source, "const c{i}=c{0}+c{0}-c{0}+1", i + 1).unwrap();
    }
    write!(
        source,
        "const c10000={}1{}",
        "-".repeat(10000),
        "+1".repeat(10000)
    )
    .unwrap();
    let doc = parse(&source).unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    assert!(
        matches!(
            scene.nodes()[0].geometry(),
            Some(Primitive::Sphere { radius: 20001., .. })
        ),
        "shared values are computed once"
    );
}

#[test]
fn ambiguous_names_do_not_trigger_secondary_numeric_errors() {
    for source in [
        "const a=1 const a=2 Sphere {radius:a position_x:a*2}",
        "Object {Material a {}} const a=1 const b=a+1 Sphere {radius:b}",
    ] {
        let errors = check(&parse(source).unwrap()).unwrap_err();
        assert_eq!(errors.len(), 1, "{source}: {errors:?}");
        assert_eq!(
            errors[0].code,
            DiagnosticCode::DuplicateDeclaration,
            "{source}"
        );
    }
}

#[test]
fn repeated_edges_into_a_cycle_produce_one_error() {
    for source in ["const a=a+a", "const a=b+b const b=a+a Sphere {radius:b}"] {
        let errors = check(&parse(source).unwrap()).unwrap_err();
        assert_eq!(errors.len(), 1, "{source}: {errors:?}");
        assert!(errors[0].message.contains("Cyclic"), "{source}: {errors:?}");
    }
}

#[test]
fn objects_used_as_numbers_mark_the_use_and_declaration() {
    for source in [
        "Sphere r {radius:1} const d=r*2",
        "Sphere r {radius:1} Sphere {radius:r}",
    ] {
        let errors = check(&parse(source).unwrap()).unwrap_err();
        let [error] = errors.as_slice() else {
            panic!("{source}: {errors:?}")
        };
        assert!(error.message.contains("Sphere"), "{error:?}");
        assert_eq!(error.span.start, source.rfind('r').unwrap(), "numeric use");
        assert_eq!(
            error.related.as_ref().unwrap().span.start,
            7,
            "object declaration"
        );
    }
}
