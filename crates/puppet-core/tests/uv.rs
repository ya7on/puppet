use puppet_core::{Mesh, Scene, analyze_scene};
use puppet_parser::parse;

fn meshes(source: &str) -> Scene<Mesh> {
    analyze_scene(&parse(source).unwrap())
        .expect(source)
        .into_scene()
        .into_meshes()
}

#[test]
fn plane_maps_its_back_edge_to_the_top() {
    let scene = meshes("Plane { width:8 depth:4 }");
    let plane = scene.nodes()[0].geometry().unwrap();
    for (&glam::Vec3 { x, z, .. }, uv) in plane.positions.iter().zip(&plane.uvs) {
        assert_eq!(
            *uv,
            glam::vec2(0.5 + x / 8., 0.5 + z / 4.),
            "plane at {x}, {z}"
        );
    }
}

#[test]
fn box_faces_read_upright_from_outside() {
    let scene = meshes("Box { width:2 height:4 depth:6 }");
    // Each cell's top left and bottom right corners in local space.
    let cube = scene.nodes()[0].geometry().unwrap();
    for (cell, (start, end)) in [
        ([-1., 2., 3.], [1., -2., 3.]),
        ([1., 2., 3.], [1., -2., -3.]),
        ([1., 2., -3.], [-1., -2., -3.]),
        ([-1., 2., -3.], [-1., -2., 3.]),
        ([-1., 2., -3.], [1., 2., 3.]),
        ([-1., -2., 3.], [1., -2., -3.]),
    ]
    .into_iter()
    .enumerate()
    {
        for (point, delta) in [(start, 0.), (end, 1.)] {
            let uv = [
                ((cell % 3) as f32 + delta) / 3.,
                ((cell / 3) as f32 + delta) / 2.,
            ];
            assert!(
                has_uv(cube, point, uv),
                "box cell {cell} at {point:?} needs {uv:?}"
            );
        }
    }
}

fn has_uv(mesh: &Mesh, point: [f32; 3], uv: [f32; 2]) -> bool {
    mesh.positions
        .iter()
        .zip(&mesh.uvs)
        .any(|(&p, &value)| p.to_array() == point && value.to_array() == uv)
}

#[test]
fn prism_end_maps_mirror_the_ridge_and_slopes_read_upright() {
    let scene = meshes("Prism {width:4 height:2 depth:6 left_to_right:0.25}");
    let mesh = scene.nodes()[0].geometry().unwrap();
    for (point, uv) in [
        ([-1., 1., 3.], [0.25 / 3., 0.]),
        ([-1., 1., -3.], [2.75 / 3., 0.]),
        ([-1., 1., 3.], [1. / 3., 0.]),
        ([-1., 1., -3.], [0., 0.5]),
        ([2., -1., 3.], [1., 0.5]),
        ([-2., -1., -3.], [2. / 3., 1.]),
    ] {
        assert!(has_uv(mesh, point, uv), "prism at {point:?} needs {uv:?}");
    }
}

#[test]
fn torus_wraps_at_the_back_and_along_the_inside() {
    let scene = meshes("Torus {radius_inner:1 radius_outer:3 segments:16}");
    let ring = scene.nodes()[0].geometry().unwrap();
    for (y, z, v) in [
        (0., -1., 0.),
        (1., -2., 0.25),
        (0., -3., 0.5),
        (-1., -2., 0.75),
        (0., -1., 1.),
    ] {
        for u in [0., 1.] {
            assert!(has_uv(ring, [0., y, z], [u, v]), "back seam at {u}, {v}");
        }
        assert!(has_uv(ring, [z, y, 0.], [0.25, v]), "left side at {v}");
    }
}

#[test]
fn cylinder_ends_have_independent_upright_disks() {
    let scene = meshes("Cylinder {radius_top:1 radius_bottom:2 height:4 segments:4}");
    let mesh = scene.nodes()[0].geometry().unwrap();
    for (position, uv) in [
        ([0., 2., 0.], [0.25, 0.75]),
        ([0., 2., -1.], [0.25, 0.5]),
        ([1., 2., 0.], [0.5, 0.75]),
        ([0., -2., 0.], [0.75, 0.75]),
        ([0., -2., -2.], [0.75, 1.]),
        ([2., -2., 0.], [1., 0.75]),
    ] {
        assert!(
            has_uv(mesh, position, uv),
            "cap at {position:?} needs {uv:?}"
        );
    }
}

#[test]
fn round_surfaces_run_from_back_to_left_and_close_at_the_back() {
    for n in [4, 32, 256] {
        let scene = meshes(&format!(
            "Cylinder {{radius_top:1 radius_bottom:1 height:2 segments:{n}}}
             Sphere {{radius:1 segments:{n}}}
             Capsule {{radius:1 height:4 segments:{n}}}"
        ));
        let cap = (std::f64::consts::FRAC_PI_2 / (std::f64::consts::PI + 2.)) as f32;
        for (node, (y, v)) in scene.nodes().iter().zip([(1., 0.), (0., 0.5), (1., cap)]) {
            for (x, z, u) in [
                (0., -1., 0.),
                (-1., 0., 0.25),
                (0., 1., 0.5),
                (1., 0., 0.75),
                (0., -1., 1.),
            ] {
                assert!(
                    has_uv(node.geometry().unwrap(), [x, y, z], [u, v]),
                    "n={n}, y={y}, UV {u}, {v}"
                );
            }
        }
    }
}

#[test]
fn closing_a_flat_cylinder_keeps_both_ends_of_the_u_seam() {
    for n in [3, 7, 255, 256] {
        let scene = meshes(&format!(
            "Cylinder {{radius_top:1 radius_bottom:2 height:2 segments:{n} smooth_faces:false}}"
        ));
        let mesh = scene.nodes()[0].geometry().unwrap();
        for u in [0., 1.] {
            assert!(has_uv(mesh, [0., 1., -1.], [u, 0.]), "top rim n={n}, u={u}");
            assert!(
                has_uv(mesh, [0., -1., -2.], [u, 0.5]),
                "bottom rim n={n}, u={u}"
            );
        }
    }
}

#[test]
fn each_pole_and_cone_tip_samples_the_middle_of_its_sector() {
    let scene = meshes(
        "Cylinder {radius_top:0 radius_bottom:1 height:2 segments:4}
         Cylinder {radius_top:1 radius_bottom:0 height:2 segments:4}
         Sphere {radius:1 segments:4}
         Capsule {radius:0.5 height:2 segments:4}",
    );
    for (index, y, v) in [
        (0, 1., 0.),
        (1, -1., 0.5),
        (2, 1., 0.),
        (2, -1., 1.),
        (3, 1., 0.),
        (3, -1., 1.),
    ] {
        let mesh = scene.nodes()[index].geometry().unwrap();
        let mut sectors = Vec::new();
        for triangle in mesh.indices.as_chunks::<3>().0 {
            let corners = triangle.map(|i| i as usize);
            let Some(tip) = corners
                .iter()
                .position(|&i| mesh.positions[i] == glam::vec3(0., y, 0.))
            else {
                continue;
            };
            let [u, tip_v] = mesh.uvs[corners[tip]].to_array();
            let a = mesh.uvs[corners[(tip + 1) % 3]][0];
            let b = mesh.uvs[corners[(tip + 2) % 3]][0];
            assert_eq!(
                [u, tip_v],
                [(a + b) / 2., v],
                "node {index}, tip at {y}, {triangle:?}"
            );
            sectors.push(u);
        }
        sectors.sort_by(f32::total_cmp);
        assert_eq!(
            sectors,
            [0.125, 0.375, 0.625, 0.875],
            "node {index}, tip at {y}"
        );
    }
}

#[test]
fn every_triangle_has_finite_in_range_unmirrored_uvs() {
    for (n, ridge) in [(3, 0.), (7, 0.25), (256, 1.)] {
        let scene = meshes(&format!(
            "Plane {{width:2 depth:1}} Box {{width:1 height:2 depth:3}}
             Cylinder {{radius_top:1 radius_bottom:1 height:1 segments:{n}}}
             Cylinder {{radius_top:0.1 radius_bottom:2 height:3 segments:{n}}}
             Cylinder {{radius_top:0 radius_bottom:1 height:4 segments:{n}}}
             Cylinder {{radius_top:1 radius_bottom:0 height:4 segments:{n}}}
             Sphere {{radius:1 segments:{n}}}
             Prism {{width:2 height:1 depth:3 left_to_right:{ridge}}}
             ExtrudedPolygon {{points:[[1, 1], [1, 2], [0, 2], [0, 0], [2, 0], [2, 1]] height:1}}
             Torus {{radius_inner:1 radius_outer:2 segments:{n}}}
             Capsule {{radius:0.5 height:4 segments:{n}}}"
        ));
        for (index, node) in scene.nodes().iter().enumerate() {
            let mesh = node.geometry().unwrap();
            assert_eq!(
                mesh.uvs.len(),
                mesh.positions.len(),
                "node {index}, n={n}, ridge={ridge}"
            );
            assert!(
                mesh.uvs
                    .iter()
                    .flat_map(glam::Vec2::to_array)
                    .all(|x| (0.0..=1.).contains(&x)),
                "node {index}, n={n}, ridge={ridge}"
            );
            for triangle in mesh.indices.as_chunks::<3>().0 {
                let [a, b, c] = triangle.map(|i| mesh.uvs[i as usize]);
                // In texture space V points down, reversing the outward winding.
                let area = (b[0] - a[0]) * (c[1] - a[1]) - (c[0] - a[0]) * (b[1] - a[1]);
                assert!(
                    area < 0.,
                    "node {index}, n={n}, ridge={ridge}, UV {a:?} {b:?} {c:?}"
                );
            }
        }
    }
}

#[test]
fn thin_capsule_keeps_the_last_ring_above_the_bottom_uv_edge() {
    let scene = meshes("Capsule {height:3.9 radius:0.00000006 segments:4}");
    let mesh = scene.nodes()[0].geometry().unwrap();
    for (position, uv) in mesh.positions.iter().zip(&mesh.uvs) {
        let (y, v) = (position.y, uv.y);
        if y.abs() < 1.95 {
            assert!(v > 0. && v < 1., "ring at {y} reached a pole at V={v}");
        }
    }
}

#[test]
fn cylinder_uvs_do_not_depend_on_rounded_rim_positions() {
    let scene = meshes(&format!(
        "Cylinder {{height:2 radius_top:1 radius_bottom:1 segments:8}}
         Cylinder {{height:2 radius_top:{0} radius_bottom:{0} segments:8}}",
        f32::from_bits(1)
    ));
    let [unit, tiny] = scene.nodes() else {
        unreachable!()
    };
    assert_eq!(
        unit.geometry().unwrap().uvs,
        tiny.geometry().unwrap().uvs,
        "unit and subnormal rims"
    );
}
