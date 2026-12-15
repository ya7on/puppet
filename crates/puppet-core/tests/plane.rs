use glam::vec3;
use puppet_core::{Primitive, analyze_scene};
use puppet_parser::{
    DiagnosticCode::{InvalidStructure, InvalidValue, MissingDeclaration},
    parse,
};

#[test]
fn floor_and_wall_keep_their_sizes_and_share_one_material() {
    let doc = parse(include_str!("../../../examples/plane.puppet")).unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    assert!(analysis.warnings().is_empty(), "sand is in use");
    let scene = analysis.into_scene();
    let [_, floor, wall] = scene.nodes() else {
        panic!("expected two planes")
    };
    assert_eq!(
        *floor.geometry().unwrap(),
        Primitive::Plane {
            size: glam::vec2(6., 4.)
        },
        "floor"
    );
    assert_eq!(
        *wall.geometry().unwrap(),
        Primitive::Plane {
            size: glam::vec2(6., 3.)
        },
        "wall"
    );
    let meshes = scene.into_meshes();
    let wall = &meshes.nodes()[2];
    assert_eq!(wall.name.as_deref(), Some("wall"), "second plane");
    assert_eq!(wall.transform.rotation, vec3(90., 0., 0.), "wall faces +Z");
    assert_eq!(
        wall.material().unwrap(),
        meshes.nodes()[1].material().unwrap(),
        "shared material"
    );
    assert_eq!(
        meshes.materials()[wall.material().unwrap().index()]
            .name
            .as_deref(),
        Some("sand")
    );
}

#[test]
fn plane_requires_only_width_and_depth_as_positive_lengths() {
    for (body, code, detail) in [
        ("width:1", MissingDeclaration, "depth"),
        ("depth:2", MissingDeclaration, "width"),
        ("width:1 depth:2 height:0", InvalidStructure, "height"),
        ("width:1 depth:2 segments:3", InvalidStructure, "segments"),
        ("width:0 depth:1", InvalidValue, "width"),
        ("width:1 depth:-2", InvalidValue, "depth"),
    ] {
        let source = format!("Plane {{ {body} }}");
        let errors = analyze_scene(&parse(&source).unwrap()).expect_err(&source);
        assert_eq!(errors.len(), 1, "{source}: {errors:?}");
        assert_eq!(errors[0].code, code, "{source}");
        assert!(errors[0].message.contains(detail), "{source}: {errors:?}");
    }
}

#[test]
fn plane_rejects_each_dimension_that_rounds_to_zero_when_halved() {
    let tiny = f32::from_bits(1);
    let source = format!("Plane {{ depth:{tiny} width:{tiny} }}");
    let errors = analyze_scene(&parse(&source).unwrap()).unwrap_err();
    assert_eq!(errors.len(), 2, "{errors:?}");
    for (error, name) in errors.iter().zip(["depth", "width"]) {
        assert_eq!(error.code, InvalidValue, "{name}");
        assert_eq!(error.message, format!("'{name}' is too small to halve"));
    }
}
