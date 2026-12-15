mod common;

use glam::vec3;
use puppet_core::{Mesh, Primitive, analyze_scene};
use puppet_parser::{DiagnosticCode, parse};

fn meshes(points: &str) -> puppet_core::Scene<Mesh> {
    let doc = parse(&format!("ExtrudedPolygon {{points:[{points}] height:2}}")).unwrap();
    analyze_scene(&doc).unwrap().into_scene().into_meshes()
}

#[test]
fn local_points_stay_relative_to_the_authored_origin() {
    let doc = parse("ExtrudedPolygon step {points:[[0, 0], [2, 0], [0, 1.5]] height:0.2 position_x:3 material:clay} Material clay {}").unwrap();
    let analysis = analyze_scene(&doc).unwrap();
    assert!(analysis.warnings().is_empty(), "the material is used");
    let scene = analysis.into_scene();
    let [step] = scene.nodes() else {
        panic!("one node per polygon")
    };
    assert_eq!(
        step.transform.position,
        vec3(3., 0., 0.),
        "translation stays on the node"
    );
    assert_eq!(
        *step.geometry().unwrap(),
        Primitive::ExtrudedPolygon {
            height: 0.2,
            points: vec![glam::Vec2::ZERO, glam::vec2(2., 0.), glam::vec2(0., 1.5)]
        },
        "local coordinates"
    );
}

#[test]
fn invalid_contours_point_to_the_offending_input() {
    for (literal, marked, reason) in [
        ("1", "1", "array"),
        ("[0]", "0", "array"),
        ("[]", "[]", "three"),
        ("[[0, 0], [0, 1]]", "[[0, 0], [0, 1]]", "three"),
        ("[[0, 0], [0, 1, 0], [1, 0]]", "[0, 1, 0]", "two"),
        ("[[0, 0], [0, name], [1, 0]]", "name", "number"),
        ("[[0, 0], [0, 1], [1, 0], [0, 0]]", "[0, 0]", "coincide"),
        (
            "[[0, 0], [1, 0], [1.00000001, 0], [0, 1]]",
            "[1.00000001, 0]",
            "coincide",
        ),
        ("[[0, 0], [1, 0], [2, 0]]", "[0, 0]", "overlap"),
        ("[[0, 0], [2, 0], [1, 0], [0, 1]]", "[2, 0]", "overlap"),
        ("[[0, 0], [2, 2], [2, 0], [0, 2]]", "[2, 0]", "intersects"),
        (
            "[[0, 0], [2, 0], [2, 2], [1, 0], [0, 2]]",
            "[2, 2]",
            "intersects",
        ),
    ] {
        let source = format!("ExtrudedPolygon {{height:1 points:{literal}}}");
        let doc = parse(&source).unwrap();
        let errors = analyze_scene(&doc).unwrap_err();
        let [error] = errors.as_slice() else {
            panic!("{source}: {errors:?}")
        };
        assert_eq!(error.code, DiagnosticCode::InvalidValue, "{source}");
        assert_eq!(&source[error.span.into_range()], marked, "{source}");
        assert!(error.label.contains(reason), "{source}: {error:?}");
    }
}

#[test]
fn height_and_points_are_both_required_and_checked_independently() {
    for (body, code) in [
        ("", DiagnosticCode::MissingDeclaration),
        ("points:[] height:0", DiagnosticCode::InvalidValue),
    ] {
        let doc = parse(&format!("ExtrudedPolygon {{{body}}}")).unwrap();
        let errors = analyze_scene(&doc).unwrap_err();
        assert_eq!(
            errors.iter().map(|e| e.code).collect::<Vec<_>>(),
            [code, code],
            "{body}"
        );
    }
}

#[test]
fn concave_caps_cover_only_the_l_shape_and_share_a_closed_rim_in_either_order() {
    let scene = meshes("[0, 0], [2, 0], [2, 1], [1, 1], [1, 2], [0, 2]");
    assert_eq!(
        scene,
        meshes("[0, 0], [0, 2], [1, 2], [1, 1], [2, 1], [2, 0]"),
        "reversing winding"
    );
    let shape = scene.nodes()[0].geometry().unwrap();
    assert_surface(shape, 3.);
    assert_eq!(
        shape.indices.len(),
        20 * 3,
        "four triangles per cap and two per wall"
    );
    assert!(
        shape
            .uvs
            .iter()
            .flat_map(glam::Vec2::to_array)
            .all(|v| (0.0..=1.).contains(&v)),
        "UV bounds"
    );
    for u in [0., 1.] {
        assert!(
            shape
                .positions
                .iter()
                .zip(&shape.uvs)
                .any(|(&p, &uv)| p == glam::Vec3::Y && uv == glam::vec2(u, 0.)),
            "side seam at u={u}"
        );
    }
}

#[test]
fn triangular_and_collinear_rims_have_no_degenerate_faces() {
    assert_surface(
        meshes("[0, 0], [2, 0], [0, 2]").nodes()[0]
            .geometry()
            .unwrap(),
        2.,
    );
    assert_surface(
        meshes("[0, 0], [1, 0], [2, 0], [2, 1], [0, 1]").nodes()[0]
            .geometry()
            .unwrap(),
        2.,
    );
}

fn assert_surface(mesh: &Mesh, expected_area: f32) {
    let mut caps = [0.; 2];
    common::topology::assert_closed(mesh, "extruded polygon");
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|i| mesh.positions[i as usize]);
        let normal = mesh.normals[triangle[0] as usize];
        let cross = [0, 1, 2].map(|axis| {
            let i = (axis + 1) % 3;
            let j = (axis + 2) % 3;
            (b[i] - a[i]) * (c[j] - a[j]) - (b[j] - a[j]) * (c[i] - a[i])
        });
        let length = cross[0].hypot(cross[1]).hypot(cross[2]);
        assert!(length > 0., "degenerate triangle {triangle:?}");
        assert_eq!(
            normal.to_array(),
            cross.map(|v| v / length),
            "flat normal and winding {triangle:?}"
        );
        if cross[1] != 0. {
            assert_eq!(a[1], cross[1].signum(), "outward cap at {a:?}");
            caps[usize::from(cross[1] > 0.)] += length / 2.;
        }
    }
    assert_eq!(caps, [expected_area; 2], "area of each cap");
}

#[test]
fn wide_contours_keep_finite_normals_and_uvs() {
    let max = f32::MAX;
    let scene = meshes(&format!("[-{max}, 0], [{max}, 0], [0, 1]"));
    let mesh = scene.nodes()[0].geometry().unwrap();
    assert!(
        mesh.normals.iter().all(|x| x.is_finite()),
        "wide wall normals"
    );
    assert!(
        mesh.uvs
            .iter()
            .flat_map(glam::Vec2::to_array)
            .all(|x| (0.0..=1.).contains(&x)),
        "wide contour UVs"
    );
}
