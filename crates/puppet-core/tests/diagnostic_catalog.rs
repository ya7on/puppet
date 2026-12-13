use puppet_core::analyze_scene;
use puppet_parser::{Diagnostic, DiagnosticCode, parse};

#[track_caller]
fn only_error(source: &str) -> Diagnostic {
    let doc = parse(source).unwrap();
    let errors = analyze_scene(&doc).unwrap_err();
    let [error] = errors
        .try_into()
        .expect("expected a single catalog diagnostic");
    error
}

#[test]
fn unknown_block_lists_all_classes_in_declaration_order() {
    let error = only_error("Unknown {}");
    assert_eq!(
        error.code,
        DiagnosticCode::InvalidStructure,
        "unknown class"
    );
    assert_eq!(
        error.label,
        "unknown block, expected one of: Object, Spatial, Box, Plane, Cylinder, Sphere, Capsule, Torus, Prism, ExtrudedPolygon, Material, Animation, Track, Resource, Model, TextureNode, Noise, WhiteNoise, Texture, Blend, Mix",
        "complete built-in catalog"
    );
    assert_eq!(
        error.help.as_deref(),
        Some("Use a supported block type."),
        "class hint"
    );
}

#[test]
fn missing_geometry_lists_only_shapes_in_declaration_order() {
    const SHAPES: &str = "Box, Plane, Cylinder, Sphere, Capsule, Torus, Prism, or ExtrudedPolygon";
    for (source, prefix) in [
        ("", "Expected at least one"),
        ("Object {}", "A model needs at least one"),
    ] {
        let error = only_error(source);
        assert_eq!(
            error.code,
            DiagnosticCode::MissingDeclaration,
            "missing shape in {source:?}"
        );
        assert_eq!(
            error.message,
            format!("{prefix} {SHAPES}"),
            "shape catalog for {source:?}"
        );
        assert_eq!(
            error.help.as_deref(),
            Some("Add a shape such as Box { width: 1 height: 1 depth: 1 }."),
            "shape example for {source:?}"
        );
    }
}
