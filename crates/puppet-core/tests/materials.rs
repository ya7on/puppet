use puppet_core::{Color, analyze_scene};
use puppet_parser::{
    Diagnostic,
    DiagnosticCode::{self, *},
    parse, write_error,
};

#[test]
fn references_preserve_identity_across_declaration_order_and_meshing() {
    let doc = parse(
        "Material unused {}
         Box first { width:1 height:1 depth:1 material:paint }
         Material { albedo_color:#112233 }
         Material white {}
         Material paint { albedo_color:#34aBCd }
         Box { width:2 height:1 depth:1 }
         Box second { material:white width:1 height:1 depth:1 }
         Box third { width:1 height:1 depth:1 material:paint }",
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let [a, plain, b, c] = scene.nodes() else {
        panic!()
    };
    assert_eq!(a.name.as_deref(), Some("first"));
    assert_eq!(
        scene.materials()[plain.material().unwrap().index()].name,
        None,
        "implicit material"
    );
    assert_eq!(b.name.as_deref(), Some("second"));
    assert_eq!(c.material().unwrap(), a.material().unwrap());
    let paint = a.material().unwrap();
    let white = b.material().unwrap();
    assert_ne!(paint, white);
    assert_eq!(scene.materials().len(), 3);
    assert_eq!(
        scene.materials()[paint.index()].name.as_deref(),
        Some("paint")
    );
    assert_eq!(
        scene.materials()[paint.index()].albedo_color,
        Color([52, 171, 205])
    );
    assert_eq!(scene.materials()[white.index()].albedo_color, Color::WHITE);
    let scene = scene.into_meshes();
    assert_eq!(scene.nodes()[3].material().unwrap(), paint);
    assert_eq!(
        scene.materials()[white.index()].name.as_deref(),
        Some("white")
    );
}

#[test]
fn equal_materials_and_the_default_keep_distinct_first_use_indices() {
    let doc = parse(
        "Material a {} Material b {}
         Sphere { radius:1 material:b }
         Sphere { radius:1 }
         Sphere { radius:1 material:a }
         Sphere { radius:1 material:b }
         Sphere { radius:1 }",
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let names: Vec<_> = scene
        .materials()
        .iter()
        .map(|m| m.name.as_deref())
        .collect();
    let indices: Vec<_> = scene
        .nodes()
        .iter()
        .map(|n| n.material().unwrap().index())
        .collect();
    assert_eq!(names, [Some("b"), None, Some("a")], "first use order");
    assert_eq!(indices, [0, 1, 2, 0, 1], "declaration and default reuse");
}

#[track_caller]
fn one_error(source: &str, code: DiagnosticCode) -> Diagnostic {
    let doc = parse(source).unwrap_or_else(|errors| panic!("{source}: {errors:?}"));
    let errors = analyze_scene(&doc).expect_err(source);
    assert_eq!(errors.len(), 1, "{source}: {errors:?}");
    let error = errors.into_iter().next().unwrap();
    assert_eq!(error.code, code, "{source}: {error:?}");
    assert!(error.help.is_some(), "{source}: {error:?}");
    error
}

#[test]
fn materials_alone_point_to_the_first_material_after_comments() {
    let source = "// Paints\n  Material {} Material red {}";
    let error = one_error(source, MissingDeclaration);
    assert_eq!(
        error.span.start,
        source.find("Material").unwrap(),
        "first declaration"
    );
    assert_eq!(
        &source[error.span.into_range()],
        "Material",
        "class keyword"
    );
    assert!(error.label.contains("no geometry"), "missing shape");
}

#[track_caller]
fn check_error(extra: &str, code: DiagnosticCode, literal: &str, detail: &str) {
    let source = format!("Material red {{}} Box cube {{width:1 height:1 depth:1}} {extra}");
    let error = one_error(&source, code);
    assert!(error.message.contains(detail), "{source}: {error:?}");
    assert_eq!(
        &source[error.span.into_range()],
        literal,
        "{source}: {error:?}"
    );
}

#[test]
fn unused_materials_still_require_valid_colors() {
    for value in ["123", "red"] {
        check_error(
            &format!("Material {{ albedo_color:{value} }}"),
            InvalidValue,
            value,
            "color",
        );
    }
}

#[test]
fn material_factors_reject_invalid_literals_even_on_unused_materials() {
    for property in ["metallic", "roughness"] {
        for (value, detail) in [
            ("-0.01", "at least 0"),
            ("1.01", "at most 1"),
            ("#FFFFFF", "Expected a number"),
            ("red", "Expected a number"),
        ] {
            check_error(
                &format!("Material {{ {property}:{value} }}"),
                InvalidValue,
                value,
                detail,
            );
        }
    }
}

#[test]
fn material_and_primitive_properties_are_distinct() {
    for property in ["metallic", "roughness"] {
        check_error(
            &format!("Sphere {{ radius:1 {property}:1 }}"),
            InvalidStructure,
            property,
            "Unknown property",
        );
    }
    for name in ["specular", "position_x", "rotation_y", "scale_z"] {
        check_error(
            &format!("Material {{ {name}:1 }}"),
            InvalidStructure,
            name,
            "Unknown property",
        );
    }
    check_error(
        "Material { Unknown {} }",
        InvalidStructure,
        "Unknown",
        "Unknown block",
    );
    check_error(
        "Box {width:1 height:1 depth:1 albedo_color:#FF0000}",
        InvalidStructure,
        "albedo_color",
        "Unknown property",
    );
}

#[test]
fn duplicate_material_properties_and_names_are_rejected() {
    check_error(
        "Material { albedo_color:#000000 albedo_color:#ffffff }",
        DuplicateDeclaration,
        "albedo_color",
        "Duplicate",
    );
    check_error(
        "Material cube {}",
        DuplicateDeclaration,
        "cube",
        "Duplicate",
    );
}

#[test]
fn material_references_require_an_exact_material_name() {
    for (value, detail) in [
        ("Red", "Unknown Material"),
        ("cube", "found Box"),
        ("#FF0000", "requires a Material name"),
        ("1", "requires a Material name"),
    ] {
        check_error(
            &format!("Box {{width:1 height:1 depth:1 material:{value}}}"),
            InvalidValue,
            value,
            detail,
        );
    }
}

#[test]
fn invalid_declarations_do_not_cascade_at_reference_sites() {
    for (declaration, expected) in [
        (
            "Material m {} Box m { width:1 height:1 depth:1 }",
            DuplicateDeclaration,
        ),
        ("Unknown m {}", InvalidStructure),
        ("Material m { albedo_color:1 }", InvalidValue),
    ] {
        let source = format!("Box {{width:1 height:1 depth:1 material:m}} {declaration}");
        one_error(&source, expected);
    }
}

#[test]
fn wrong_reference_types_mark_both_sites_in_source_order() {
    let usage = "Box {width:1 height:1 depth:1 material:other}";
    let declaration = "Box other {width:1 height:1 depth:1}";
    for separator in ["\n", " "] {
        for forward in [true, false] {
            let source = if forward {
                [usage, declaration].join(separator)
            } else {
                [declaration, usage].join(separator)
            };
            let error = one_error(&source, InvalidValue);
            let related = error.related.as_ref().expect(&source);
            assert_eq!(&source[error.span.into_range()], "other", "{source}");
            assert_eq!(&source[related.span.into_range()], "other", "{source}");
            assert_eq!(error.span.start < related.span.start, forward, "{source}");
            assert!(error.previous.is_none(), "{source}");
            let mut output = Vec::new();
            write_error(&mut output, "model.puppet", &source, &error).unwrap();
            let report = String::from_utf8(output).unwrap();
            assert!(!report.contains("first declared here"), "{report}");
            let reference = report
                .find("expected a reference to Material")
                .expect(&report);
            let target = report.find("Box declared here").expect(&report);
            assert_eq!(reference < target, forward, "{report}");
        }
    }
}

#[test]
fn unused_materials_warn_once_in_source_order_at_the_declaration() {
    use puppet_parser::{Severity, parse_source, span::SourceId};

    let source = "// 🎨\nMaterial spare {}
        Box {width:1 height:1 depth:1 material:paint}
        Material {}
        Material paint {}
        Cylinder {radius_top:1 radius_bottom:1 height:1 material:paint}
        Material last {}";
    let doc = parse_source(SourceId(42), source).unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    let warnings = analysis.warnings();
    assert_eq!(warnings.len(), 3, "{warnings:?}");
    for (warning, token) in warnings.iter().zip(["spare", "Material", "last"]) {
        assert_eq!(warning.code, UnusedMaterial);
        assert_eq!(warning.code.severity(), Severity::Warning);
        assert_eq!(warning.span.context, SourceId(42));
        assert_eq!(&source[warning.span.into_range()], token);
    }
    assert_eq!(warnings[1].span.start, source.find("Material {}").unwrap());
    assert!(
        warnings[1]
            .help
            .as_deref()
            .unwrap()
            .contains("Name this material")
    );
    let scene = analysis.into_scene();
    assert_eq!(scene.materials().len(), 1);
    assert_eq!(scene.materials()[0].name.as_deref(), Some("paint"));
}

#[test]
fn forward_and_shared_material_references_are_uses() {
    let doc = parse(
        "Cylinder {radius_top:1 radius_bottom:0 height:1 material:later}
        Material later {}
        Material shared {}
        Box {width:1 height:1 depth:1 material:shared}
        Box {width:1 height:1 depth:1 material:shared}",
    )
    .unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    assert!(analysis.warnings().is_empty(), "{analysis:?}");
}

#[test]
fn nested_materials_resolve_forward_and_across_branches() {
    let doc = parse(
        "Sphere first { radius:1 material:paint }
        Object { Sphere second { radius:2 material:paint } }
        Object { Material paint { albedo_color:#123456 } }
        Sphere last { radius:3 material:paint }",
    )
    .unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    assert!(analysis.warnings().is_empty(), "paint is referenced");
    let scene = analysis.into_scene();
    let names: Vec<_> = scene
        .nodes()
        .iter()
        .map(|node| node.name.as_deref())
        .collect();
    assert_eq!(
        names,
        [Some("first"), Some("second"), Some("last")],
        "source order"
    );
    let [material] = scene.materials() else {
        panic!("expected a single shared material")
    };
    assert_eq!(
        material.albedo_color,
        Color([0x12, 0x34, 0x56]),
        "paint color"
    );
}

#[test]
fn duplicate_nested_names_point_to_the_first_declaration_without_reference_cascades() {
    let source = "Object { Material paint {} } Sphere { radius:2 material:paint Object { Spatial paint {} } }";
    let error = one_error(source, DuplicateDeclaration);
    assert_eq!(
        error.previous.unwrap().start,
        source.find("paint").unwrap(),
        "first declaration"
    );
    assert_eq!(
        error.span.start,
        source.rfind("paint").unwrap(),
        "duplicate"
    );
}

#[test]
fn nested_references_keep_the_target_type() {
    let source = "Object { Sphere { radius:1 material:pivot } } Object { Spatial pivot {} }";
    let error = one_error(source, InvalidValue);
    assert!(error.message.contains("Spatial 'pivot'"), "{error:?}");
}

#[test]
fn unknown_parent_does_not_hide_nested_names_or_shift_later_references() {
    let source = "Unknown { Material paint {} } Sphere { radius:1 material:paint }";
    let error = one_error(source, InvalidStructure);
    assert_eq!(&source[error.span.into_range()], "Unknown");
}

#[test]
fn nested_materials_only_count_as_used_by_explicit_reference() {
    let source = "Object {
        Material ignored { Sphere { radius:1 Material {} } }
        Material used {}
        Box { width:1 height:2 depth:3 material:used }
    } Material last {}";
    let doc = parse(source).unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    let warnings: Vec<_> = analysis
        .warnings()
        .iter()
        .map(|w| (w.code, &source[w.span.into_range()]))
        .collect();
    assert_eq!(
        warnings,
        [
            (UnusedMaterial, "ignored"),
            (UnusedMaterial, "Material"),
            (UnusedMaterial, "last")
        ],
        "source order"
    );
    let scene = analysis.into_scene();
    let materials: Vec<_> = scene
        .materials()
        .iter()
        .map(|m| m.name.as_deref())
        .collect();
    assert_eq!(
        materials,
        [None, Some("used")],
        "implicit default and explicit reference"
    );
}

#[test]
fn a_material_declared_inside_a_shape_needs_an_explicit_reference() {
    for (property, expected, warnings) in [
        ("", Color::WHITE, 1),
        ("material:red", Color([255, 0, 0]), 0),
    ] {
        let doc = parse(&format!(
            "Box {{ width:1 height:1 depth:1 {property} Material red {{ albedo_color:#ff0000 }} }}"
        ))
        .unwrap();
        let analysis = analyze_scene(&doc).unwrap();
        assert_eq!(
            analysis.warnings().len(),
            warnings,
            "unused material with {property:?}"
        );
        let scene = analysis.into_scene();
        let paint = scene.nodes()[0].material().unwrap();
        assert_eq!(
            scene.materials()[paint.index()].albedo_color,
            expected,
            "box color with {property:?}"
        );
    }
}

#[test]
fn texture_paths_and_explicit_factors_survive_meshing() {
    let doc = parse(
        r#"
        Material unused { albedo_texture:"other.png" }
        Material iron { metallic_texture:"iron.png" }
        Material paint {
            metallic:0 metallic_texture:"iron.png"
            roughness_texture:"rough.png" roughness:0.5
            albedo_texture:"paint blue.jpg"
        }
        Sphere ball { radius:1 material:iron }
        Model { input:ball output:"ball.glb" }
        Plane { width:1 depth:1 material:paint }
    "#,
    )
    .unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    let inputs: Vec<_> = analysis.material_textures().collect();
    let report = puppet_core::check_with_textures(&doc).unwrap();
    assert_eq!(report.warnings, analysis.warnings());
    assert_eq!(report.textures, inputs);
    assert_eq!(inputs[0].albedo.as_deref(), Some("other.png"));
    let scene = analysis.into_scene().into_meshes();
    let [iron, paint] = scene.materials() else {
        panic!()
    };
    assert_eq!(iron.textures, inputs[1]);
    assert_eq!(iron.metallic, 1.);
    assert_eq!(paint.textures, inputs[2]);
    assert_eq!(paint.textures.metallic.as_deref(), Some("iron.png"));
    assert_eq!(paint.textures.albedo.as_deref(), Some("paint blue.jpg"));
    assert_eq!(paint.textures.roughness.as_deref(), Some("rough.png"));
    assert_eq!(paint.metallic, 0.);
    assert_eq!(paint.roughness, 0.5);
}

#[test]
fn textures_require_nonempty_quoted_paths() {
    for property in ["albedo_texture", "metallic_texture", "roughness_texture"] {
        for (literal, message) in [
            ("red", "Expected a string"),
            ("\"\"", "Empty texture path"),
            ("\"  \"", "Empty texture path"),
        ] {
            check_error(
                &format!("Material {{ {property}:{literal} }}"),
                InvalidValue,
                literal,
                message,
            );
        }
    }
}
