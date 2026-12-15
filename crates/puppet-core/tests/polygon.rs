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
fn reversing_a_contour_preserves_the_seam_inside_a_straight_side() {
    let scene = meshes("[1, 0], [2, 0], [2, 1], [0, 1], [0, 0]");
    assert_eq!(
        scene,
        meshes("[1, 0], [0, 0], [0, 1], [2, 1], [2, 0]"),
        "same caps and walls in both directions"
    );
    let mesh = scene.nodes()[0].geometry().unwrap();
    for u in [0., 1.] {
        assert!(
            mesh.positions
                .iter()
                .zip(&mesh.uvs)
                .any(|(&p, &uv)| p == vec3(1., 1., 0.) && uv == glam::vec2(u, 0.)),
            "seam at the first vertex for u={u}"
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

#[test]
fn caps_use_every_rim_segment_even_at_extreme_coordinate_scales() {
    let tiny = f32::from_bits(1);
    for (width, depth) in [(tiny, tiny), (1., f32::MAX), (f32::MAX, tiny)] {
        let points = format!("[0, 0], [{width}, 0], [{width}, {depth}], [0, {depth}]");
        let scene = meshes(&points);
        let mesh = scene.nodes()[0].geometry().unwrap();
        common::topology::assert_closed(mesh, &points);
        assert_eq!(mesh.indices.len(), 36, "closed box for {points}");
        assert!(mesh.normals.iter().all(|n| n.is_finite()), "{points}");
    }
}

#[test]
fn a_narrow_notch_keeps_both_caps_inside_the_outline() {
    let scene = meshes("[0, 0], [4, 0], [4, 3], [3, 3], [3, 1], [2, 1], [1, 1], [1, 3], [0, 3]");
    let mesh = scene.nodes()[0].geometry().unwrap();
    assert_surface(mesh, 8.);
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|i| mesh.positions[i as usize]);
        if a.y == b.y && b.y == c.y {
            let center = (a + b + c) / 3.;
            assert!(
                center.z <= 1. || center.x <= 1. || center.x >= 3.,
                "cap crosses notch at {center}"
            );
        }
    }
}

fn assert_intersection(points: &str, first: &str, second: &str) {
    let source = format!("ExtrudedPolygon {{height:1 points:{points}}}");
    let doc = parse(&source).unwrap();
    let errors = analyze_scene(&doc).unwrap_err();
    let [error] = errors.as_slice() else {
        panic!("expected a single intersection diagnostic, got {errors:?}");
    };
    assert_eq!(error.code, DiagnosticCode::InvalidValue, "intersection");
    assert_eq!(&source[error.span.into_range()], second, "second edge");
    let other = error.related.as_ref().expect("intersected edge");
    assert_eq!(&source[other.span.into_range()], first, "first edge");
}

#[test]
fn multiple_crossings_report_the_first_pair_in_declaration_order() {
    // Edge zero intersects both vertical segments. The earlier one is farther right.
    assert_intersection("[[0,0],[10,0],[9,1],[9,-1],[1,-1],[1,1]]", "[0,0]", "[9,1]");
}

#[test]
fn contained_edge_is_reported_before_an_endpoint_touch() {
    assert_intersection("[[0,1],[0,2],[1,2],[0,4],[0,0],[1,1]]", "[0,1]", "[0,4]");
}

#[test]
fn closing_edge_is_identified_by_its_start() {
    assert_intersection("[[0,0],[2,0],[0,2],[2,2]]", "[2,0]", "[2,2]");
}
