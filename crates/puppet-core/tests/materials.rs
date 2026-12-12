use puppet_core::{Color, analyze};
use puppet_parser::{DiagnosticCode::*, parse};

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
    let scene = analyze(&doc).unwrap();
    let [a, plain, b, c] = scene.nodes() else {
        panic!()
    };
    assert_eq!(a.name.as_deref(), Some("first"));
    assert_eq!(plain.material, None);
    assert_eq!(b.name.as_deref(), Some("second"));
    assert_eq!(c.material, a.material);
    let paint = a.material.unwrap();
    let white = b.material.unwrap();
    assert_ne!(paint, white);
    assert_eq!(scene.materials().len(), 2);
    assert_eq!(scene.materials()[paint.index()].name, "paint");
    assert_eq!(
        scene.materials()[paint.index()].albedo_color,
        Color([52, 171, 205])
    );
    assert_eq!(scene.materials()[white.index()].albedo_color, Color::WHITE);
    let scene = scene.into_meshes();
    assert_eq!(scene.nodes()[3].material, Some(paint));
    assert_eq!(scene.materials()[white.index()].name, "white");
}

#[test]
fn materials_alone_do_not_supply_geometry() {
    let errors = analyze(&parse("Material {} Material red {}").unwrap()).unwrap_err();
    assert_eq!(errors.len(), 1);
    assert_eq!(errors[0].code, MissingDeclaration);
    assert!(errors[0].message.contains("Box or Cylinder"));
}

#[test]
fn checks_unused_materials_names_and_reference_types() {
    for (extra, code, literal, detail) in [
        (
            "Material { albedo_color:123 }",
            InvalidValue,
            "123",
            "color",
        ),
        (
            "Material { albedo_color:red }",
            InvalidValue,
            "red",
            "color",
        ),
        (
            "Material { metallic:1 }",
            InvalidStructure,
            "metallic",
            "Unknown property",
        ),
        (
            "Material { x:1 }",
            InvalidStructure,
            "x",
            "Unknown property",
        ),
        (
            "Material { Box {} }",
            InvalidStructure,
            "Box",
            "cannot contain",
        ),
        (
            "Material { albedo_color:#000000 albedo_color:#ffffff }",
            DuplicateDeclaration,
            "albedo_color",
            "Duplicate",
        ),
        (
            "Material cube {}",
            DuplicateDeclaration,
            "cube",
            "Duplicate",
        ),
        (
            "Box {width:1 height:1 depth:1 material:Red}",
            InvalidValue,
            "Red",
            "Unknown Material",
        ),
        (
            "Box {width:1 height:1 depth:1 material:cube}",
            InvalidValue,
            "cube",
            "found Box",
        ),
        (
            "Box {width:1 height:1 depth:1 material:#FF0000}",
            InvalidValue,
            "#FF0000",
            "Material",
        ),
        (
            "Box {width:1 height:1 depth:1 material:1}",
            InvalidValue,
            "1",
            "Material",
        ),
        (
            "Box {width:1 height:1 depth:1 albedo_color:#FF0000}",
            InvalidStructure,
            "albedo_color",
            "Unknown property",
        ),
    ] {
        let source = format!("Material red {{}} Box cube {{width:1 height:1 depth:1}} {extra}");
        let errors = analyze(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(errors.len(), 1, "{source}: {errors:?}");
        let error = &errors[0];
        assert_eq!(error.code, code);
        assert!(error.message.contains(detail), "{error:?}");
        assert_eq!(&source[error.span.into_range()], literal);
        assert!(error.help.is_some());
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
        let errors = analyze(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].code, expected);
    }
}

#[test]
fn forward_type_errors_mark_both_the_reference_and_its_declaration() {
    let source = "Box {width:1 height:1 depth:1 material:other}
                  Box other {width:1 height:1 depth:1}";
    let errors = analyze(&parse(source).unwrap()).unwrap_err();
    assert_eq!(errors.len(), 1);
    let error = &errors[0];
    assert_eq!(error.span.start, source.find("other").unwrap());
    assert_eq!(
        error.previous.unwrap().start,
        source.rfind("other").unwrap()
    );
}
