use puppet_core::{Primitive, analyze};
use puppet_parser::parse;

type Point = [f32; 3];

#[test]
fn subnormal_widths_round_to_even_when_placing_opposite_faces() {
    let unit = f32::from_bits(1);
    // Half-lengths of 1.5, 2 and 2.5 units all round to 2 units.
    for units in [3, 4, 5] {
        let width = f32::from_bits(units);
        let doc = parse(&format!("Box {{ width:{width} height:1 depth:1 }}")).unwrap();
        let scene = analyze(&doc).unwrap().into_scene();
        let Primitive::Box { size } = *scene.nodes()[0].geometry().unwrap() else {
            panic!("expected a box")
        };
        assert_eq!(size[0], width, "stored width for {units} units");

        let meshes = scene.into_meshes();
        let positions = &meshes.nodes()[0].geometry().unwrap().positions;
        let min = positions.iter().map(|p| p[0]).reduce(f32::min).unwrap();
        let max = positions.iter().map(|p| p[0]).reduce(f32::max).unwrap();
        assert_eq!(
            [min, max],
            [-2. * unit, 2. * unit],
            "faces for {units} units"
        );
    }
}

#[test]
fn cuboid_has_six_complete_outward_faces_with_flat_normals() {
    let doc =
        parse("Box tower { width:2 height:4 depth:6 position_x:4 position_y:5 position_z:6 }")
            .unwrap();
    let scene = analyze(&doc).unwrap().into_scene().into_meshes();
    let node = &scene.nodes()[0];
    assert_eq!(node.name.as_deref(), Some("tower"));
    assert_eq!(node.transform.position, [4., 5., 6.]);
    let mesh = node.geometry().unwrap();
    assert_eq!(mesh.positions.len(), 24);
    assert_eq!(mesh.normals.len(), 24);
    assert_eq!(mesh.indices.len(), 36);

    let mut faces = [const { Vec::new() }; 6];
    let mut edges = Vec::new();
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|idx| idx as usize);
        let n = mesh.normals[a];
        assert_eq!(mesh.normals[b], n);
        assert_eq!(mesh.normals[c], n);
        assert_eq!(n.map(f32::abs).iter().sum::<f32>(), 1.);
        let axis = n.iter().position(|x| x.abs() == 1.).unwrap();
        for idx in [a, b, c] {
            let p = mesh.positions[idx];
            assert_eq!(p.map(f32::abs), [1., 2., 3.]);
            assert!(p[axis] * n[axis] > 0.);
        }
        let edge = |i: usize, k: usize| mesh.positions[i][k] - mesh.positions[a][k];
        let u = (axis + 1) % 3;
        let v = (axis + 2) % 3;
        let cross = edge(b, u) * edge(c, v) - edge(c, u) * edge(b, v);
        assert!(
            n[axis] * cross > 0.,
            "triangle points inward or is degenerate"
        );

        // Adjacent faces have separate indices for the same geometric corners.
        let [p, q, r] = [a, b, c].map(|i| mesh.positions[i]);
        faces[axis * 2 + usize::from(n[axis] > 0.)].push([p, q, r]);
        edges.extend([(p, q), (q, r), (r, p)]);
    }

    for (face, triangles) in faces.iter().enumerate() {
        assert_complete_face(triangles, face / 2);
    }
    for &(from, to) in &edges {
        assert_eq!(
            edges.iter().filter(|&&edge| edge == (to, from)).count(),
            1,
            "edge {from:?} -> {to:?} must have exactly one reverse edge"
        );
    }
}

fn assert_complete_face(triangles: &[[Point; 3]], axis: usize) {
    let [first, second] = triangles else {
        panic!("expected two triangles per face, got {triangles:?}");
    };
    // Two nondegenerate triangles sharing exactly two corners use four in total.
    let shared: Vec<_> = first.iter().filter(|p| second.contains(p)).collect();
    assert_eq!(
        shared.len(),
        2,
        "expected four distinct corners on {triangles:?}"
    );
    for coordinate in [(axis + 1) % 3, (axis + 2) % 3] {
        assert_ne!(
            shared[0][coordinate], shared[1][coordinate],
            "shared edge {shared:?} must be a face diagonal"
        );
    }
}

#[test]
fn plane_covers_one_centered_xz_rectangle_facing_up() {
    let doc = parse("Plane {depth:3 width:5}").unwrap();
    let scene = analyze(&doc).unwrap().into_scene().into_meshes();
    let mesh = scene.nodes()[0].geometry().unwrap();
    assert_eq!(mesh.positions.len(), 4, "one vertex per corner");
    assert_eq!(mesh.normals, [[0., 1., 0.]; 4], "upward normals");
    assert_eq!(mesh.indices.len(), 6, "two triangles");
    let mut triangles = Vec::new();
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let corners = triangle.map(|i| mesh.positions[i as usize]);
        for point in corners {
            assert_eq!(point.map(f32::abs), [2.5, 0., 1.5], "corner {point:?}");
        }
        let [a, b, c] = corners;
        let cross_y = (b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2]);
        assert!(cross_y > 0., "expected +Y winding for {corners:?}");
        triangles.push(corners);
    }
    assert_complete_face(&triangles, 1);
}

#[test]
fn every_shape_preserves_its_transform_without_changing_the_local_mesh() {
    use puppet_core::Transform;
    for shape in [
        "Box {width:1 height:2 depth:3",
        "Prism {width:1 height:2 depth:3 left_to_right:0.7",
        "Plane {width:1 depth:3",
        "ExtrudedPolygon {points:[[0 0][1 0][0 1]] height:2",
        "Sphere {radius:1",
        "Cylinder {radius_top:0 radius_bottom:1 height:2",
        "Capsule {radius:1 height:3",
        "Torus {radius_inner:1 radius_outer:2",
    ] {
        let source = format!(
            "{shape} scale_z:2 position_y:3 rotation_x:45 scale_x:0.25 rotation_z:-90 }}
             {shape} }}"
        );
        let doc = parse(&source).unwrap();
        let meshes = analyze(&doc).unwrap().into_scene().into_meshes();
        let [changed, original] = meshes.nodes() else {
            panic!("{shape}")
        };
        assert_eq!(
            changed.transform,
            Transform {
                position: [0., 3., 0.],
                rotation: [45., 0., -90.],
                scale: [0.25, 1., 2.],
            },
            "{shape} explicit axes"
        );
        assert_eq!(
            original.transform,
            Transform {
                position: [0.; 3],
                rotation: [0.; 3],
                scale: [1.; 3],
            },
            "{shape} defaults"
        );
        assert_eq!(
            *changed.geometry().unwrap(),
            *original.geometry().unwrap(),
            "{shape} local mesh"
        );
    }
}
