use glam::vec3;
use puppet_core::{Mesh, Scene, analyze_scene};
use puppet_parser::{DiagnosticCode, parse};

fn meshes(source: &str) -> Scene<Mesh> {
    analyze_scene(&parse(source).unwrap())
        .expect(source)
        .into_scene()
        .into_meshes()
}

#[test]
fn boolean_spellings_still_resolve_as_names_and_references() {
    let scene = meshes("Material false {} Sphere true {radius:1 material:false smooth_faces:true}");
    assert_eq!(
        scene.nodes()[0].name.as_deref(),
        Some("true"),
        "sphere name"
    );
    assert_eq!(
        scene.materials()[0].name.as_deref(),
        Some("false"),
        "material reference"
    );
}

#[test]
fn invalid_shading_values_identify_the_literal_and_expected_type() {
    for literal in ["True", "FALSE", "on", "0", "1", "\"false\"", "[true]"] {
        let source = format!("Sphere {{radius:1 smooth_faces:{literal}}}");
        let doc = parse(&source).unwrap();
        let errors = analyze_scene(&doc).unwrap_err();
        assert_eq!(errors.len(), 1, "{source}");
        let err = &errors[0];
        assert_eq!(err.code, DiagnosticCode::InvalidValue, "{source}");
        assert_eq!(&source[err.span.into_range()], literal, "{source}");
        assert!(err.message.contains("smooth_faces"), "{source}: {err:?}");
        assert!(err.label.contains("true or false"), "{source}: {err:?}");
    }
}

#[test]
fn box_rejects_smooth_faces() {
    let doc = parse("Box {width:1 height:1 depth:1 smooth_faces:true}").unwrap();
    assert_eq!(
        analyze_scene(&doc).unwrap_err()[0].code,
        DiagnosticCode::InvalidStructure
    );
}

#[test]
fn shading_preserves_triangle_positions_winding_and_uvs() {
    for shape in [
        "Sphere {radius:1",
        "Capsule {radius:1 height:4",
        "Capsule {radius:1 height:2",
        "Torus {radius_inner:1 radius_outer:2",
        "Cylinder {radius_top:1 radius_bottom:1 height:2",
        "Cylinder {radius_top:0.73 radius_bottom:1.53 height:0.9",
        "Cylinder {radius_top:0 radius_bottom:1 height:2",
        "Cylinder {radius_top:1 radius_bottom:0 height:2",
    ] {
        for n in [3, 7, 19] {
            let source = format!(
                "{shape} segments:{n}}}
                 {shape} segments:{n} smooth_faces:true}}
                 {shape} segments:{n} smooth_faces:false}}"
            );
            let scene = meshes(&source);
            let mesh = |i: usize| scene.nodes()[i].geometry().unwrap();
            let smooth = mesh(0);
            let flat = mesh(2);
            assert_eq!(smooth, mesh(1), "{source}");
            assert!(
                smooth.indices.as_chunks::<3>().0.iter().any(|tri| {
                    let [a, b, c] = tri.map(|i| smooth.normals[i as usize]);
                    a != b || b != c
                }),
                "expected varying normals on a smooth surface: {source}"
            );
            assert_eq!(flat.indices.len(), smooth.indices.len(), "{source}");
            for (corner, (&i, &j)) in flat.indices.iter().zip(&smooth.indices).enumerate() {
                assert_eq!(
                    flat.positions[i as usize], smooth.positions[j as usize],
                    "{source}: position at corner {corner}"
                );
                assert_eq!(
                    flat.uvs[i as usize], smooth.uvs[j as usize],
                    "{source}: UV at corner {corner}"
                );
            }
            assert_flat_normals(flat, &source);
        }
    }
}

fn assert_flat_normals(mesh: &Mesh, source: &str) {
    for triangle in mesh.indices.as_chunks::<3>().0 {
        let [a, b, c] = triangle.map(|i| mesh.positions[i as usize].as_dvec3());
        let [normal, second, third] = triangle.map(|i| mesh.normals[i as usize]);
        assert_eq!(
            [second, third],
            [normal; 2],
            "{source}: triangle {triangle:?}"
        );
        let [x, y, z] = [0, 1, 2].map(|i| b[i] - a[i]);
        let [u, v, w] = [0, 1, 2].map(|i| c[i] - a[i]);
        let cross = [y * w - z * v, z * u - x * w, x * v - y * u];
        let length = cross[0].hypot(cross[1]).hypot(cross[2]);
        for i in 0..3 {
            assert!(
                (f64::from(normal[i]) - cross[i] / length).abs() < 1e-5,
                "{source}: triangle {triangle:?}, normal {normal:?}, cross product {cross:?}"
            );
        }
    }
}

#[test]
fn flat_normals_survive_extreme_scales() {
    for source in [
        format!(
            "Sphere {{radius:{} segments:4 smooth_faces:false}}",
            f32::from_bits(1)
        ),
        format!(
            "Capsule {{radius:{} height:{} smooth_faces:false}}",
            f32::MAX / 4.,
            f32::MAX
        ),
        format!(
            "Torus {{radius_inner:1 radius_outer:{} smooth_faces:false}}",
            f32::MAX
        ),
    ] {
        let scene = meshes(&source);
        assert_flat_normals(scene.nodes()[0].geometry().unwrap(), &source);
    }
}

#[test]
fn smooth_cylinder_normals_follow_the_slope_with_hard_caps_and_centered_tips() {
    for (top, bottom) in [(1., 1.), (2., 1.), (1., 2.), (0., 1.), (1., 0.)] {
        let source =
            format!("Cylinder {{radius_top:{top} radius_bottom:{bottom} height:2 segments:7}}");
        let scene = meshes(&source);
        let mesh = scene.nodes()[0].geometry().unwrap();
        let slope: f32 = (bottom - top) / 2.;
        for tri in mesh.indices.as_chunks::<3>().0 {
            let [a, b, c] = tri.map(|i| mesh.positions[i as usize][1]);
            for &i in tri {
                let normal = mesh.normals[i as usize];
                if a == b && b == c {
                    assert_eq!(
                        normal,
                        vec3(0., a.signum(), 0.),
                        "{source}: cap triangle {tri:?}, vertex {i}"
                    );
                } else {
                    let angle = std::f32::consts::TAU * mesh.uvs[i as usize][0];
                    let expected = [-angle.sin(), slope, -angle.cos()].map(|v| v / slope.hypot(1.));
                    for axis in 0..3 {
                        assert!(
                            (normal[axis] - expected[axis]).abs() < 1e-6,
                            "{source}: triangle {tri:?}, vertex {i}, expected {expected:?}, got {normal:?}"
                        );
                    }
                }
            }
        }
    }
}
