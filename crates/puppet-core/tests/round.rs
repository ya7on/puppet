use std::collections::HashSet;

use puppet_core::{Mesh, Primitive, Scene, analyze};
use puppet_parser::{
    DiagnosticCode::{InvalidStructure, InvalidValue, MissingDeclaration},
    parse,
};

#[track_caller]
fn scene(source: &str) -> Scene {
    let doc = parse(source).unwrap();
    let analysis = analyze(&doc).expect(source);
    assert!(analysis.warnings().is_empty(), "{source}");
    analysis.into_scene()
}

#[test]
fn figure_keeps_dimensions_default_segments_and_shared_material() {
    let figure = scene(include_str!("../../../examples/figure.puppet"));
    let [body, head] = figure.nodes() else {
        panic!("expected body and head")
    };
    assert_eq!(
        *body.geometry().unwrap(),
        Primitive::Capsule {
            radius: 0.3,
            height: 1.4,
            segments: 32
        },
        "body"
    );
    assert_eq!(
        *head.geometry().unwrap(),
        Primitive::Sphere {
            radius: 0.25,
            segments: 32
        },
        "head"
    );
    let meshes = figure.into_meshes();
    let [body, head] = meshes.nodes() else {
        panic!("expected two meshes")
    };
    assert_eq!(body.name.as_deref(), Some("body"), "first node");
    assert_eq!(head.name.as_deref(), Some("head"), "second node");
    assert_eq!(body.transform.position, [0., 0.7, 0.], "body center");
    assert_eq!(head.transform.position, [0., 1.65, 0.], "head center");
    assert_eq!(
        body.material().unwrap(),
        head.material().unwrap(),
        "shared paint"
    );
    assert_eq!(
        meshes.materials()[head.material().unwrap().index()]
            .name
            .as_deref(),
        Some("jade"),
        "paint name"
    );
}

#[test]
fn rejects_missing_extra_and_invalid_properties_without_cascading() {
    for (source, code, detail) in [
        ("Sphere {}", MissingDeclaration, "radius"),
        ("Torus {radius_inner:1}", MissingDeclaration, "radius_outer"),
        ("Torus {radius_outer:1}", MissingDeclaration, "radius_inner"),
        (
            "Torus {radius_inner:0 radius_outer:1}",
            InvalidValue,
            "radius_inner",
        ),
        (
            "Torus {radius_inner:1 radius_outer:-1}",
            InvalidValue,
            "radius_outer",
        ),
        (
            "Torus {radius_inner:1 radius_outer:2 segments:257}",
            InvalidValue,
            "segments",
        ),
        (
            "Torus {radius_inner:1 radius_outer:2 segments:4.0}",
            InvalidValue,
            "integer",
        ),
        ("Capsule {height:2}", MissingDeclaration, "radius"),
        ("Capsule {radius:1}", MissingDeclaration, "height"),
        ("Sphere {radius:1 height:2}", InvalidStructure, "height"),
        (
            "Capsule {radius:1 height:2 rings:8}",
            InvalidStructure,
            "rings",
        ),
        ("Sphere {radius:-0.0}", InvalidValue, "radius"),
        ("Capsule {radius:-1 height:1}", InvalidValue, "radius"),
        ("Capsule {radius:1 height:0}", InvalidValue, "height"),
        ("Sphere {radius:1 segments:2}", InvalidValue, "segments"),
        (
            "Capsule {radius:1 height:2 segments:257}",
            InvalidValue,
            "segments",
        ),
        ("Sphere {radius:1 segments:4.0}", InvalidValue, "integer"),
    ] {
        let errors = analyze(&parse(source).unwrap()).expect_err(source);
        assert_eq!(errors.len(), 1, "{source}: {errors:?}");
        assert_eq!(errors[0].code, code, "{source}");
        assert!(errors[0].message.contains(detail), "{source}: {errors:?}");
    }
}

#[test]
fn short_capsule_marks_both_dimensions_even_with_invalid_segments() {
    for body in [
        "height:1.99 radius:1",
        "radius:1 height:1.99",
        "radius:1 segments:0 height:1.99",
    ] {
        let source = format!("Capsule {{ {body} }}");
        let errors = analyze(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(
            errors.len(),
            1 + usize::from(body.contains("segments")),
            "{source}"
        );
        let error = errors.last().unwrap();
        assert_eq!(error.code, InvalidValue, "{source}");
        assert!(error.message.contains("twice"), "{source}");
        assert_eq!(&source[error.span.into_range()], "1.99", "{source}");
        assert_eq!(
            &source[error.related.as_ref().unwrap().span.into_range()],
            "1",
            "{source}"
        );
    }
}

#[test]
fn rejects_collapsed_latitudes_and_sectors_at_float_limits() {
    let tiny = f32::from_bits(1);
    for source in [
        format!("Torus {{radius_inner:{tiny} radius_outer:1}}"),
        "Torus {radius_inner:1 radius_outer:1.0000001}".to_owned(),
        format!("Sphere {{radius:{tiny} segments:8}}"),
        format!("Sphere {{radius:{tiny} segments:32}}"),
        "Capsule {radius:1 height:1000000000}".to_owned(),
    ] {
        let errors = analyze(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(errors.len(), 1, "{source}");
        assert_eq!(errors[0].code, InvalidValue, "{source}");
        assert!(errors[0].label.contains("collapses"), "{source}");
    }
}

#[test]
fn torus_marks_both_radii_when_the_hole_leaves_no_tube() {
    for (body, inner) in [
        ("radius_outer:1 radius_inner: 1.0", "1.0"),
        ("radius_inner:2 radius_outer: 1 segments:0", "2"),
    ] {
        let source = format!("Torus {{ {body} }}");
        let errors = analyze(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(
            errors.len(),
            1 + usize::from(body.contains("segments")),
            "{source}"
        );
        let error = errors.last().unwrap();
        assert_eq!(error.code, InvalidValue, "{source}");
        assert!(error.message.contains("greater"), "{source}");
        assert_eq!(
            &source[error.span.into_range()],
            "1",
            "outer radius in {source}"
        );
        let related = error.related.as_ref().unwrap();
        assert_eq!(
            &source[related.span.into_range()],
            inner,
            "inner radius in {source}"
        );
    }
}

#[test]
fn torus_preserves_a_small_hole_at_the_largest_outer_radius() {
    let source = format!("Torus {{radius_outer:{} radius_inner:1}}", f32::MAX);
    let scene = scene(&source);
    assert_eq!(
        *scene.nodes()[0].geometry().unwrap(),
        Primitive::Torus {
            radius_inner: 1.,
            radius_outer: f32::MAX,
            segments: 32
        },
        "defaults"
    );
    let meshes = scene.into_meshes();
    let mesh = meshes.nodes()[0].geometry().unwrap();
    assert!(
        mesh.positions.iter().flatten().all(|v| v.is_finite()),
        "finite tube"
    );
    for radius in [1., f32::MAX] {
        assert!(
            mesh.positions.contains(&[0., 0., -radius]),
            "radius {radius}"
        );
    }
}

#[test]
fn torus_is_closed_with_smooth_normals_pointing_away_from_the_tube_center() {
    for (segments, sides) in [(3, 4), (9, 8), (16, 8), (256, 128)] {
        let source = format!("Torus {{radius_inner:1 radius_outer:3 segments:{segments}}}");
        let meshes = scene(&source).into_meshes();
        let mesh = meshes.nodes()[0].geometry().unwrap();
        assert_eq!(mesh.positions.len(), mesh.normals.len(), "{source}");
        for (&[x, y, z], normal) in mesh.positions.iter().zip(&mesh.normals) {
            // The tube center is two meters from Y and its radius is one meter.
            let scale = 2. / x.hypot(z);
            let radial = [x - scale * x, y, z - scale * z];
            assert!(
                (dot(radial, radial) - 1.).abs() < 1e-5,
                "{source}: {radial:?}"
            );
            for axis in 0..3 {
                assert!(
                    (normal[axis] - radial[axis]).abs() < 1e-5,
                    "{source}: {normal:?}"
                );
            }
        }
        assert_closed_and_outward(mesh, 2 * segments * sides, &source);
    }
}

#[test]
fn capsule_cannot_lose_its_straight_section_to_rounding() {
    let radius = f32::from_bits(2);
    let height = f32::from_bits(5);
    let source = format!("Capsule {{radius:{radius} height:{height} segments:4}}");
    let errors = analyze(&parse(&source).unwrap()).unwrap_err();
    assert_eq!(errors.len(), 1, "{source}");
    let error = &errors[0];
    assert_eq!(error.code, InvalidValue, "{source}");
    assert!(error.message.contains("straight section"), "{source}");
    assert_eq!(
        &source[error.span.into_range()],
        height.to_string(),
        "{source}"
    );

    let taller = format!(
        "Capsule {{radius:{radius} height:{} segments:4}}",
        f32::from_bits(6)
    );
    let meshes = scene(&taller).into_meshes();
    for sign in [-1., 1.] {
        let rim = [radius, sign * f32::from_bits(1), 0.];
        assert!(
            meshes.nodes()[0]
                .geometry()
                .unwrap()
                .positions
                .contains(&rim),
            "{taller}: {rim:?}"
        );
    }
}

#[test]
fn capsule_at_diameter_has_identical_mesh_to_sphere() {
    for radius in [0.5, f32::from_bits(1), f32::MAX * 0.5] {
        let height = 2. * radius;
        let source = format!(
            "Sphere {{radius:{radius} segments:4}}
                              Capsule {{height:{height} segments:4 radius:{radius}}}"
        );
        let meshes = scene(&source).into_meshes();
        let sphere = meshes.nodes()[0].geometry().unwrap();
        assert_eq!(*sphere, *meshes.nodes()[1].geometry().unwrap(), "{source}");
        assert!(sphere.positions.contains(&[0., radius, 0.]), "{source}");
        assert!(sphere.positions.contains(&[radius, 0., 0.]), "{source}");
    }
}

#[test]
fn smooth_closed_mesh_follows_radius_total_height_and_segment_count() {
    for (segments, bands) in [(3, 1), (7, 2), (32, 8), (256, 64)] {
        for (shape, offset) in [("Sphere", 0.), ("Capsule", 1.5)] {
            let height = if offset == 0. { "" } else { "height:4" };
            let source = format!(
                "{shape} {{position_x:2 position_z:-1 {height} segments:{segments} radius:0.5}}"
            );
            let meshes = scene(&source).into_meshes();
            let node = &meshes.nodes()[0];
            assert_eq!(node.transform.position, [2., 0., -1.], "{source}");
            let mesh = node.geometry().unwrap();
            for sign in [-1., 1.] {
                assert!(
                    mesh.positions.contains(&[0., sign * (offset + 0.5), 0.]),
                    "{source}"
                );
                assert!(
                    mesh.positions.contains(&[0., sign * offset, -0.5]),
                    "{source}: missing back corner at the equator"
                );
                let rim = mesh.positions.iter().filter(|p| p[1] == sign * offset);
                assert_eq!(rim.count(), segments + 1, "{source}");
            }
            let upper_rings = mesh
                .positions
                .iter()
                .filter(|p| p[1] >= offset && p[1] < offset + 0.5);
            assert_eq!(
                upper_rings.count(),
                bands * (segments + 1),
                "{source}: latitude detail"
            );
            assert_smooth_surface(mesh, offset, &source);
            let rings = 2 * bands - usize::from(offset == 0.);
            assert_closed_and_outward(mesh, 2 * rings * segments, &source);
        }
    }
}

fn assert_smooth_surface(mesh: &Mesh, offset: f32, source: &str) {
    assert_eq!(mesh.positions.len(), mesh.normals.len(), "{source}");
    for (&[x, y, z], normal) in mesh.positions.iter().zip(&mesh.normals) {
        let radial = [x, y - y.clamp(-offset, offset), z];
        assert!(
            (dot(radial, radial) - 0.25).abs() < 1e-6,
            "{source}: {radial:?}"
        );
        for axis in 0..3 {
            assert!(
                (normal[axis] - 2. * radial[axis]).abs() < 1e-6,
                "{source}: {normal:?}"
            );
        }
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

fn assert_closed_and_outward(mesh: &Mesh, expected_triangles: usize, source: &str) {
    let mut edges = HashSet::new();
    let (triangles, tail) = mesh.indices.as_chunks::<3>();
    assert!(tail.is_empty(), "{source}");
    assert_eq!(triangles.len(), expected_triangles, "{source}");
    for &[a, b, c] in triangles {
        let [p, q, r] = [a, b, c].map(|i| mesh.positions[i as usize]);
        let [x, y, z] = [0, 1, 2].map(|i| q[i] - p[i]);
        let [u, v, w] = [0, 1, 2].map(|i| r[i] - p[i]);
        let cross = [y * w - z * v, z * u - x * w, x * v - y * u];
        assert!(
            dot(cross, mesh.normals[a as usize]) > 0.,
            "{source}: inward or degenerate face {a} {b} {c}"
        );
        // UV seams and poles split indices at the same geometric point.
        let [a, b, c] = [p, q, r].map(|point| point.map(f32::to_bits));
        for edge in [(a, b), (b, c), (c, a)] {
            assert!(edges.insert(edge), "{source}: repeated edge {edge:?}");
        }
    }
    for &(a, b) in &edges {
        assert!(
            edges.contains(&(b, a)),
            "{source}: open edge {a:?} to {b:?}"
        );
    }
}
