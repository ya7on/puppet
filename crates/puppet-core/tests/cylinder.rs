use std::collections::HashSet;

use puppet_core::{Primitive, analyze};
use puppet_parser::{
    DiagnosticCode::{DuplicateDeclaration, InvalidStructure, InvalidValue, MissingDeclaration},
    parse,
};

#[test]
fn mixed_model_keeps_class_order_positions_and_segment_defaults() {
    let doc = parse(include_str!("../../../examples/cylinder.puppet")).unwrap();
    let scene = analyze(&doc).unwrap().into_scene();
    let [foundation, base, tower, roof] = scene.nodes() else {
        panic!("expected four parts")
    };
    assert!(matches!(
        *foundation.geometry().unwrap(),
        Primitive::Box { .. }
    ));
    assert_eq!(base.name.as_deref(), Some("base"));
    assert_eq!(base.transform.position, [0., 0.4, 0.]);
    assert_eq!(
        *base.geometry().unwrap(),
        Primitive::Cylinder {
            radius_top: 0.6,
            radius_bottom: 0.9,
            height: 0.4,
            segments: 32
        }
    );
    assert_eq!(
        *tower.geometry().unwrap(),
        Primitive::Cylinder {
            radius_top: 0.6,
            radius_bottom: 0.6,
            height: 2.,
            segments: 32
        }
    );
    assert_eq!(
        *roof.geometry().unwrap(),
        Primitive::Cylinder {
            radius_top: 0.,
            radius_bottom: 0.8,
            height: 1.,
            segments: 8
        }
    );
}

#[test]
fn cylinders_use_the_shared_namespace_and_case_sensitive_class_lookup() {
    let doc = parse(
        "Box post {width:1 height:1 depth:1}
                     Cylinder post {radius_top:1 radius_bottom:1 height:1}
                     cylinder {}",
    )
    .unwrap();
    let errors = analyze(&doc).unwrap_err();
    assert_eq!(errors.len(), 2, "duplicate name and lowercase class");
    assert_eq!(errors[0].code, DuplicateDeclaration, "shared namespace");
    assert!(errors[0].message.contains("post"), "duplicate name");
    assert_eq!(errors[1].code, InvalidStructure, "case-sensitive lookup");
    assert_eq!(
        errors[1].message, "Unknown block type 'cylinder'",
        "lowercase spelling"
    );
}

#[test]
fn rejects_invalid_arguments_without_cascading_radius_errors() {
    for (body, target, reason) in [
        ("radius_top:-1 radius_bottom:0", "-1", "at least 0"),
        ("radius_bottom:-2 radius_top:0", "-2", "at least 0"),
        (
            "radius_bottom:0 radius_top:-0.0",
            "-0.0",
            "cannot both be zero",
        ),
        (
            "radius_top:0 radius_bottom:0.0",
            "0.0",
            "cannot both be zero",
        ),
        ("radius_top:1 radius_bottom:1 segments:2", "2", "at least 3"),
        (
            "radius_top:0 radius_bottom:1 segments:257",
            "257",
            "at most 256",
        ),
        (
            "radius_bottom:1 radius_top:0 segments:4.0",
            "4.0",
            "integer literal",
        ),
    ] {
        let source = format!("Cylinder {{height:1 {body}}}");
        let errors = analyze(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(errors.len(), 1, "{errors:?}");
        assert_eq!(errors[0].code, InvalidValue);
        assert!(errors[0].message.contains(reason), "{errors:?}");
        assert_eq!(&source[errors[0].span.into_range()], target);
    }
    let doc = parse("Cylinder { radius:1 Unknown {} } Cylinder {radius_top:0 height:0}").unwrap();
    let errors = analyze(&doc).unwrap_err();
    assert_eq!(
        errors.iter().map(|d| d.code).collect::<Vec<_>>(),
        [
            InvalidStructure,
            InvalidStructure,
            MissingDeclaration,
            MissingDeclaration,
            MissingDeclaration,
            InvalidValue,
            MissingDeclaration
        ]
    );
    assert!(errors[0].help.as_deref().unwrap().contains("radius_top"));
    assert_eq!(errors[2].label, "missing radius_top");
    assert_eq!(errors[3].label, "missing radius_bottom");
    assert_eq!(errors[4].label, "missing height");
}

#[test]
fn each_ring_reports_its_own_error_even_when_the_other_radius_is_invalid() {
    let tiny = f32::from_bits(1);
    for (bottom, top) in [
        (tiny.to_string(), tiny.to_string()),
        ("bad".to_owned(), tiny.to_string()),
        (tiny.to_string(), "-1".to_owned()),
    ] {
        let source = format!("Cylinder {{height:1 radius_bottom:{bottom} radius_top:{top}}}");
        let errors = analyze(&parse(&source).unwrap()).unwrap_err();
        assert_eq!(errors.len(), 2, "{source}: {errors:?}");
        if bottom == top {
            assert!(
                errors[0].span.start < errors[1].span.start,
                "{source}: {errors:?}"
            );
        }
        for (name, literal) in [("radius_bottom", bottom), ("radius_top", top)] {
            let start = source.find(name).unwrap() + name.len() + 1;
            let error = errors
                .iter()
                .find(|d| d.span.start == start)
                .unwrap_or_else(|| panic!("Missing diagnostic for {name} in {source}"));
            assert_eq!(error.code, InvalidValue, "{source}");
            assert_eq!(&source[error.span.into_range()], literal, "{source}");
            assert_eq!(
                error.message.contains("segment count"),
                literal == tiny.to_string(),
                "{source}"
            );
        }
    }

    let source = format!("Cylinder {{height:1 radius_top:{tiny} radius_bottom:{tiny} segments:2}}");
    let errors = analyze(&parse(&source).unwrap()).unwrap_err();
    assert_eq!(errors.len(), 1, "{source}: {errors:?}");
    assert!(errors[0].message.contains("segments"));
}

#[test]
fn tiny_dimensions_must_preserve_the_height_and_each_ring_sector() {
    let tiny = f32::from_bits(1);
    let source = format!("Cylinder {{height:{tiny} radius_bottom:{tiny} radius_top:0}}");
    let errors = analyze(&parse(&source).unwrap()).unwrap_err();
    assert_eq!(errors.len(), 2);
    assert!(errors[0].message.contains("too small to halve"));
    assert!(errors[1].message.contains("segment count"));

    for (height, radius) in [(f32::from_bits(2), tiny), (f32::MAX, f32::MAX)] {
        let source =
            format!("Cylinder {{height:{height} radius_top:{radius} radius_bottom:0 segments:4}}");
        let scene = analyze(&parse(&source).unwrap())
            .unwrap()
            .into_scene()
            .into_meshes();
        let mesh = scene.nodes()[0].geometry().unwrap();
        assert!(
            mesh.positions.contains(&[radius, height * 0.5, 0.]),
            "{source}"
        );
        assert!(
            mesh.positions.contains(&[0., height * 0.5, radius]),
            "{source}"
        );
        for normal in &mesh.normals {
            assert!(
                (dot(*normal, *normal) - 1.).abs() < 1e-6,
                "{source}: {normal:?}"
            );
        }
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[test]
fn flat_normals_are_perpendicular_to_the_exported_triangle_edges() {
    let tiny = f32::from_bits(1);
    for (top, bottom, height, n) in [
        (1.5, 1.5000001, 0.00000001, 256),
        (tiny, tiny, 1., 8),
        (tiny, f32::MAX, f32::from_bits(2), 4),
        (f32::MAX, tiny, f32::MAX, 4),
    ] {
        let source = format!(
            "Cylinder {{radius_top:{top} radius_bottom:{bottom} height:{height} segments:{n}}}"
        );
        let scene = analyze(&parse(&source).unwrap())
            .unwrap()
            .into_scene()
            .into_meshes();
        let mesh = scene.nodes()[0].geometry().unwrap();
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|index| mesh.positions[index as usize].map(f64::from));
            let [normal, second, third] = triangle.map(|i| mesh.normals[i as usize]);
            assert_eq!(normal, second, "{source}: {triangle:?}");
            assert_eq!(normal, third, "{source}: {triangle:?}");
            assert!(
                (dot(normal, normal) - 1.).abs() < 1e-6,
                "{source}: {normal:?} on {triangle:?}"
            );
            let [nx, ny, nz] = normal.map(f64::from);
            for (from, to) in [(a, b), (b, c), (c, a)] {
                let [x, y, z] = [0, 1, 2].map(|axis| to[axis] - from[axis]);
                let length = x.hypot(y).hypot(z);
                assert!(
                    (x * nx + y * ny + z * nz).abs() < 1e-6 * length,
                    "{source}: normal is not perpendicular to edge {from:?} -> {to:?} of {triangle:?}"
                );
            }
        }
    }
}

#[test]
fn closed_flat_faces_follow_both_radii_with_outward_winding() {
    for (top, bottom, n) in [
        (1., 1., 3),
        (0.5, 2., 7),
        (2., 1., 256),
        (0., 1., 4),
        (1., 0., 9),
    ] {
        let source = format!(
            "Cylinder part {{position_x:3 segments:{n} radius_bottom:{bottom} position_z:-1 height:4 radius_top:{top} position_y:2}}"
        );
        let meshes = analyze(&parse(&source).unwrap())
            .unwrap()
            .into_scene()
            .into_meshes();
        let node = &meshes.nodes()[0];
        assert_eq!(node.name.as_deref(), Some("part"), "{source}");
        assert_eq!(node.transform.position, [3., 2., -1.], "{source}");
        let mesh = node.geometry().unwrap();
        let caps = usize::from(top > 0.) + usize::from(bottom > 0.);
        assert_eq!(mesh.indices.len(), 6 * n * caps, "{source}");
        assert_eq!(mesh.positions.len(), mesh.normals.len(), "{source}");
        assert!(mesh.positions.contains(&[0., 2., -top]), "{source}");
        assert!(mesh.positions.contains(&[0., -2., -bottom]), "{source}");
        for &[x, y, z] in &mesh.positions {
            assert_eq!(y.abs(), 2., "{source}");
            let radius = if y > 0. { top } else { bottom };
            assert!(
                (x == 0. && z == 0.) || (x.hypot(z) - radius).abs() < 1e-6,
                "{source}"
            );
        }

        let mut edges = HashSet::new();
        let mut cap_triangles = [0, 0];
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|i| mesh.positions[i as usize]);
            let [normal, second, third] = triangle.map(|i| mesh.normals[i as usize]);
            assert_eq!(normal, second, "{source}: {triangle:?}");
            assert_eq!(normal, third, "{source}: {triangle:?}");
            assert!(
                (dot(normal, normal) - 1.).abs() < 1e-6,
                "{source}: {triangle:?} has non-unit normal {normal:?}"
            );
            let edge = |p: [f32; 3]| [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
            let [x, y, z] = edge(b);
            let [u, v, w] = edge(c);
            let cross = [y * w - z * v, z * u - x * w, x * v - y * u];
            assert!(
                dot(cross, a) > 0.,
                "{source}: inward or degenerate triangle {triangle:?}"
            );
            assert!(
                dot(cross, normal) > 0.99999 * dot(cross, cross).sqrt(),
                "{source}: incorrect normal {normal:?} for triangle {triangle:?}"
            );
            if a[1] == b[1] && a[1] == c[1] {
                assert_eq!(normal, [0., a[1].signum(), 0.], "{source}: {triangle:?}");
                cap_triangles[usize::from(a[1] > 0.)] += 1;
            }
            // Hard edges have separate indices. Compare endpoints geometrically.
            let [p, q, r] = [a, b, c].map(|point| point.map(|v| (v + 0.).to_bits()));
            for edge in [(p, q), (q, r), (r, p)] {
                assert!(
                    edges.insert(edge),
                    "{source}: repeated edge {edge:?} on {triangle:?}"
                );
            }
        }
        assert_eq!(
            cap_triangles,
            [n * usize::from(bottom > 0.), n * usize::from(top > 0.)],
            "{source}"
        );
        for &(p, q) in &edges {
            assert!(
                edges.contains(&(q, p)),
                "{source}: open edge {p:?} -> {q:?}"
            );
        }
    }
}
