use gltf::Gltf;
use puppet_core::analyze_scene;
use puppet_gltf::write_glb;
use puppet_parser::parse;

fn export(source: &str) -> Gltf {
    let doc = parse(source).unwrap();
    let scene = analyze_scene(&doc).unwrap().into_scene().into_meshes();
    let mut bytes = Vec::new();
    write_glb(&scene, &mut bytes).unwrap();
    Gltf::from_slice(&bytes).unwrap()
}

#[test]
fn empty_spatial_root_has_a_transform_without_a_mesh_or_default_material() {
    let glb = export(
        "Spatial pivot { position_y:3 } Sphere { radius:1 material:paint } Material paint {}",
    );
    let mut roots = glb.default_scene().unwrap().nodes();
    assert_eq!(roots.len(), 2, "pivot and sphere");
    let pivot = roots.next().unwrap();
    assert_eq!(pivot.name(), Some("pivot"), "root name");
    assert_eq!(
        pivot.transform().decomposed().0,
        [0., 3., 0.],
        "translation"
    );
    assert!(pivot.mesh().is_none(), "pivot has no mesh");
    assert_eq!(glb.meshes().len(), 1, "only the sphere has a mesh");
    assert_eq!(glb.materials().len(), 1, "only paint is exported");
}

#[test]
fn only_spatial_roots_enter_the_scene_and_each_child_is_linked_once() {
    let glb = export(
        "Object model {
        Spatial rig {
            Box body { width:2 height:3 depth:1 material:paint
                Sphere head { radius:1 material:paint }
            }
            Material paint { Spatial pivot {} }
        }
        Plane floor { width:10 depth:10 }
    }",
    );
    fn names<'a>(nodes: impl Iterator<Item = gltf::Node<'a>>) -> Vec<&'a str> {
        nodes.map(|node| node.name().unwrap()).collect()
    }
    let scene = glb.default_scene().unwrap();
    assert_eq!(names(scene.nodes()), ["rig", "floor"], "scene roots");
    assert_eq!(
        names(glb.nodes()),
        ["rig", "body", "head", "pivot", "floor"],
        "flat table"
    );
    let rig = scene.nodes().next().unwrap();
    assert_eq!(names(rig.children()), ["body", "pivot"], "source order");
    let body = rig.children().next().unwrap();
    assert_eq!(body.children().len(), 1, "only the head");
    let head = body.children().next().unwrap();
    assert_eq!(head.name(), Some("head"), "nested shape");
    assert_eq!(head.children().len(), 0, "leaf");
    for node in [body, head] {
        let mesh = node.mesh().unwrap();
        let material = mesh.primitives().next().unwrap().material();
        assert_eq!(
            material.name(),
            Some("paint"),
            "shared paint on {:?}",
            node.name()
        );
    }
    assert_eq!(glb.meshes().len(), 3, "only shapes have geometry");
    assert_eq!(glb.materials().len(), 2, "paint and the floor default");
}

fn transform_point(node: &gltf::Node, point: [f32; 3]) -> [f32; 3] {
    glam::Mat4::from_cols_array_2d(&node.transform().matrix())
        .transform_point3(point.into())
        .to_array()
}

#[test]
fn local_transforms_compose_through_intermediate_declarations() {
    let glb = export(
        "Spatial rig { position_x:10 rotation_z:90 scale_x:2
        Material unused {
            Object parts {
                Box body { position_x:2 rotation_y:90 width:4 height:3 depth:1
                    Sphere eye { radius:0.1 position_z:1 }
                }
            }
        }
    }",
    );
    let rig = glb.default_scene().unwrap().nodes().next().unwrap();
    let body = rig.children().next().unwrap();
    let eye = body.children().next().unwrap();
    let local = transform_point(&eye, [0.; 3]);
    assert_eq!(local, [0., 0., 1.], "eye translation relative to body");
    // Body turns +Z into +X and translates by 2. Rig doubles X, turns it into +Y and adds 10 to X.
    let world = transform_point(&rig, transform_point(&body, local));
    for (actual, expected) in world.into_iter().zip([10., 6., 0.]) {
        assert!(
            (actual - expected).abs() < 1e-5,
            "eye world position {world:?}"
        );
    }
}
