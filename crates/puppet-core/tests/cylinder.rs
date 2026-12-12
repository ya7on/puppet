use std::collections::HashSet;

use puppet_core::{Primitive, analyze};
use puppet_parser::{
    DiagnosticCode::{DuplicateDeclaration, InvalidStructure, InvalidValue, MissingDeclaration},
    parse,
};

#[test]
fn mixed_model_keeps_class_order_positions_and_segment_defaults() {
    let doc = parse(include_str!("../../../examples/cylinder.puppet")).unwrap();
    let scene = analyze(&doc).unwrap();
    let [foundation, base, tower, roof] = scene.nodes() else {
        panic!("expected four parts")
    };
    assert!(matches!(foundation.geometry, Primitive::Box { .. }));
    assert_eq!(base.name.as_deref(), Some("base"));
    assert_eq!(base.position, [0., 0.4, 0.]);
    assert_eq!(
        base.geometry,
        Primitive::Cylinder {
            radius_top: 0.6,
            radius_bottom: 0.9,
            height: 0.4,
            segments: 32
        }
    );
    assert_eq!(
        tower.geometry,
        Primitive::Cylinder {
            radius_top: 0.6,
            radius_bottom: 0.6,
            height: 2.,
            segments: 32
        }
    );
    assert_eq!(
        roof.geometry,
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
    assert_eq!(errors.len(), 2);
    assert_eq!(errors[0].code, DuplicateDeclaration);
    assert!(errors[0].message.contains("post"));
    assert_eq!(errors[1].code, InvalidStructure);
    assert_eq!(
        errors[1].label,
        "unknown block, expected one of: Box, Cylinder"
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
    let doc = parse("Cylinder { radius:1 Box {} } Cylinder {radius_top:0 height:0}").unwrap();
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
    assert!(errors[0].help.unwrap().contains("radius_top"));
    assert_eq!(errors[2].label, "missing radius_top");
    assert_eq!(errors[3].label, "missing radius_bottom");
    assert_eq!(errors[4].label, "missing height");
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
        let scene = analyze(&parse(&source).unwrap()).unwrap().into_meshes();
        let mesh = &scene.nodes()[0].geometry;
        assert!(mesh.positions.contains(&[radius, height * 0.5, 0.]));
        assert!(mesh.positions.contains(&[0., height * 0.5, radius]));
        for normal in &mesh.normals {
            assert!((dot(*normal, *normal) - 1.).abs() < 1e-6);
        }
    }
}

fn dot(a: [f32; 3], b: [f32; 3]) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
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
            "Cylinder part {{x:3 segments:{n} radius_bottom:{bottom} z:-1 height:4 radius_top:{top} y:2}}"
        );
        let meshes = analyze(&parse(&source).unwrap()).unwrap().into_meshes();
        let node = &meshes.nodes()[0];
        assert_eq!(node.name.as_deref(), Some("part"));
        assert_eq!(node.position, [3., 2., -1.]);
        let mesh = &node.geometry;
        let caps = usize::from(top > 0.) + usize::from(bottom > 0.);
        assert_eq!(mesh.indices.len(), 6 * n * caps);
        assert_eq!(mesh.positions.len(), mesh.normals.len());
        assert!(mesh.positions.contains(&[top, 2., 0.]));
        assert!(mesh.positions.contains(&[bottom, -2., 0.]));
        for &[x, y, z] in &mesh.positions {
            assert_eq!(y.abs(), 2.);
            let radius = if y > 0. { top } else { bottom };
            assert!((x == 0. && z == 0.) || (x.hypot(z) - radius).abs() < 1e-6);
        }

        let mut edges = HashSet::new();
        let mut cap_triangles = [0, 0];
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|i| mesh.positions[i as usize]);
            let [normal, second, third] = triangle.map(|i| mesh.normals[i as usize]);
            assert_eq!(normal, second);
            assert_eq!(normal, third);
            assert!((dot(normal, normal) - 1.).abs() < 1e-6);
            let edge = |p: [f32; 3]| [p[0] - a[0], p[1] - a[1], p[2] - a[2]];
            let [x, y, z] = edge(b);
            let [u, v, w] = edge(c);
            let cross = [y * w - z * v, z * u - x * w, x * v - y * u];
            assert!(
                dot(cross, a) > 0.,
                "inward or degenerate triangle {triangle:?}"
            );
            assert!(dot(cross, normal) > 0.99999 * dot(cross, cross).sqrt());
            if a[1] == b[1] && a[1] == c[1] {
                assert_eq!(normal, [0., a[1].signum(), 0.]);
                cap_triangles[usize::from(a[1] > 0.)] += 1;
            }
            // Hard edges have separate indices. Compare endpoints geometrically.
            let [p, q, r] = [a, b, c].map(|point| point.map(|v| (v + 0.).to_bits()));
            for edge in [(p, q), (q, r), (r, p)] {
                assert!(edges.insert(edge), "repeated directed edge");
            }
        }
        assert_eq!(
            cap_triangles,
            [n * usize::from(bottom > 0.), n * usize::from(top > 0.)]
        );
        for &(p, q) in &edges {
            assert!(edges.contains(&(q, p)), "open edge");
        }
    }
}
