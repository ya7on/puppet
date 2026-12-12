use puppet_core::{Mesh, Primitive, analyze};
use puppet_parser::{
    DiagnosticCode::{InvalidStructure, InvalidValue, MissingDeclaration},
    parse,
};

#[test]
fn omitting_the_ridge_offset_centers_it_like_the_roof_example() {
    let source = format!(
        "{} Prism {{ depth:3 height:1 width:2 }}",
        include_str!("../../../examples/prism.puppet")
    );
    let doc = parse(&source).unwrap();
    let scene = analyze(&doc).unwrap().into_scene();
    let [roof, default] = scene.nodes() else {
        panic!("expected two prisms")
    };
    assert_eq!(roof.name.as_deref(), Some("roof"), "example name");
    assert_eq!(
        *default.geometry().unwrap(),
        Primitive::Prism {
            size: [2., 1., 3.],
            left_to_right: 0.5
        },
        "default ridge"
    );
    assert_eq!(
        *roof.geometry().unwrap(),
        *default.geometry().unwrap(),
        "explicit midpoint"
    );
}

#[test]
fn prism_requires_three_usable_lengths_and_a_fractional_ridge_position() {
    let tiny = f32::from_bits(1);
    for (body, code, property) in [
        ("height:1 depth:2", MissingDeclaration, "width"),
        ("width:1 depth:2", MissingDeclaration, "height"),
        ("width:1 height:2", MissingDeclaration, "depth"),
        ("width:-1 height:2 depth:3", InvalidValue, "width"),
        ("width:1 height:0 depth:3", InvalidValue, "height"),
        (
            &format!("width:1 height:2 depth:{tiny}"),
            InvalidValue,
            "depth",
        ),
        (
            "width:1 height:2 depth:3 left_to_right:-0.01",
            InvalidValue,
            "left_to_right",
        ),
        (
            "width:1 height:2 depth:3 left_to_right:1.01",
            InvalidValue,
            "left_to_right",
        ),
        (
            "width:1 height:2 depth:3 segments:3",
            InvalidStructure,
            "segments",
        ),
    ] {
        let doc = parse(&format!("Prism {{ {body} }}")).unwrap();
        let errors = analyze(&doc).unwrap_err();
        assert_eq!(errors.len(), 1, "{body}");
        assert_eq!(errors[0].code, code, "{body}");
        assert!(errors[0].message.contains(property), "{body}: {errors:?}");
    }
}

#[test]
fn ridge_moves_along_x_without_opening_or_inverting_any_face() {
    for (fraction, ridge) in [(0., -2.), (0.25, -1.), (0.5, 0.), (1., 2.)] {
        let source = format!("Prism {{ width:4 height:2 depth:6 left_to_right:{fraction} }}");
        let doc = parse(&source).unwrap();
        let scene = analyze(&doc).unwrap().into_scene().into_meshes();
        let mesh = scene.nodes()[0].geometry().unwrap();
        assert_eq!(mesh.indices.len(), 24, "eight triangles for {source}");
        for z in [-3., 3.] {
            for corner in [[-2., -1., z], [2., -1., z], [ridge, 1., z]] {
                assert_eq!(
                    mesh.positions.iter().filter(|&&p| p == corner).count(),
                    3,
                    "three faces at {corner:?} for {source}"
                );
            }
        }
        assert_closed_roof(mesh, ridge);
    }
}

fn assert_closed_roof(mesh: &Mesh, ridge: f32) {
    let mut edges = Vec::new();
    let inside = [ridge / 3., -1. / 3., 0.]; // Cross-section centroid.
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|i| i as usize);
        let [p, q, r] = [a, b, c].map(|i| mesh.positions[i]);
        let normal = mesh.normals[a];
        assert_eq!(
            [mesh.normals[b], mesh.normals[c]],
            [normal; 2],
            "flat face at {p:?}"
        );
        let [x, y, z] = [0, 1, 2].map(|i| q[i] - p[i]);
        let [u, v, w] = [0, 1, 2].map(|i| r[i] - p[i]);
        let cross = [y * w - z * v, z * u - x * w, x * v - y * u];
        let length = cross[0].hypot(cross[1]).hypot(cross[2]);
        for i in 0..3 {
            assert!(
                (normal[i] - cross[i] / length).abs() < 1e-6,
                "normal {normal:?} for {triangle:?}"
            );
        }
        let outward: f32 = (0..3).map(|i| normal[i] * (p[i] - inside[i])).sum();
        assert!(outward > 0., "inward face at {p:?} with ridge {ridge}");
        edges.extend([(p, q), (q, r), (r, p)]);
    }
    for &(from, to) in &edges {
        assert_eq!(
            edges.iter().filter(|&&edge| edge == (to, from)).count(),
            1,
            "open edge {from:?} to {to:?}"
        );
    }
}

#[test]
fn normals_stay_finite_for_extreme_aspect_ratios() {
    let source = format!(
        "Prism {{width:{} height:{} depth:{} left_to_right:1}}",
        f32::MAX,
        f32::from_bits(2),
        f32::MAX
    );
    let doc = parse(&source).unwrap();
    let scene = analyze(&doc).unwrap().into_scene().into_meshes();
    let mesh = scene.nodes()[0].geometry().unwrap();
    assert!(
        mesh.positions.iter().flatten().all(|v| v.is_finite()),
        "finite positions"
    );
    for &[x, y, z] in &mesh.normals {
        assert!(
            (x.hypot(y).hypot(z) - 1.).abs() < 1e-6,
            "unit normal {x} {y} {z}"
        );
    }
}
