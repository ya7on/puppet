use glam::vec3;
use puppet_core::{Color, NodeId, Scene, analyze_scene};
use puppet_parser::parse;

fn names<'a, T>(scene: &'a Scene<T>, ids: &[NodeId]) -> Vec<&'a str> {
    ids.iter()
        .map(|id| {
            scene.nodes()[id.index()]
                .name
                .as_deref()
                .expect("named node")
        })
        .collect()
}

#[test]
fn nearest_spatial_ancestor_survives_logical_groups_and_materials() {
    let doc = parse(
        "Object model {
        Spatial rig { position_x:10
            Material red { albedo_color:#ff0000
                Object parts { Sphere ball { position_x:2 radius:1 } }
            }
            Box stand { width:2 height:4 depth:6 material:red
                Spatial pivot { position_z:3 }
            }
            Spatial sibling {}
        }
        Object { Plane floor { width:10 depth:8 } }
    }",
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    assert_eq!(
        names(&scene, scene.roots()),
        ["rig", "floor"],
        "spatial roots"
    );
    let [rig, ball, stand, pivot, sibling, floor] = scene.nodes() else {
        panic!("expected six spatial nodes in declaration order")
    };
    assert_eq!(
        names(&scene, &rig.children),
        ["ball", "stand", "sibling"],
        "rig children"
    );
    assert_eq!(names(&scene, &stand.children), ["pivot"], "shape child");
    for leaf in [ball, pivot, sibling, floor] {
        assert!(leaf.children.is_empty(), "leaf {:?}", leaf.name);
    }
    assert_eq!(
        ball.transform.position,
        vec3(2., 0., 0.),
        "ball remains local"
    );
    assert_eq!(
        pivot.transform.position,
        vec3(0., 0., 3.),
        "box dimensions do not scale offsets"
    );
    assert_eq!(
        scene.materials()[ball.material().unwrap().index()].albedo_color,
        Color::WHITE,
        "enclosing material is not implicit"
    );
    assert_eq!(
        scene.materials()[stand.material().unwrap().index()]
            .name
            .as_deref(),
        Some("red"),
        "explicit paint"
    );
}

#[test]
fn meshing_preserves_every_link_and_keeps_vertices_local() {
    let doc = parse(
        "Spatial { scale_x:3 rotation_y:45
        Box { position_y:5 width:2 height:4 depth:6
            Sphere { position_z:2 radius:1 }
        }
    }",
    )
    .unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene();
    let roots = scene.roots().to_vec();
    let metadata = scene
        .nodes()
        .iter()
        .map(|n| (n.children.clone(), n.transform, n.material()))
        .collect::<Vec<_>>();
    let meshes = scene.into_meshes();
    assert_eq!(meshes.roots(), roots, "root IDs");
    assert_eq!(meshes.nodes().len(), metadata.len(), "node count");
    for (i, (children, transform, material)) in metadata.into_iter().enumerate() {
        let node = &meshes.nodes()[i];
        assert_eq!(node.children, children, "children of {i}");
        assert_eq!(node.transform, transform, "local transform of {i}");
        assert_eq!(node.material(), material, "material of {i}");
    }
    let mesh = meshes.nodes()[1].geometry().unwrap();
    assert!(
        mesh.positions.iter().all(|p| p.abs() == vec3(1., 2., 3.)),
        "box half extents"
    );
}
