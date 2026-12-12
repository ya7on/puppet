use gltf::Gltf;
use puppet_core::analyze;
use puppet_gltf::write_glb;
use puppet_parser::parse;

fn export(source: &str) -> Gltf {
    let doc = parse(source).unwrap();
    let scene = analyze(&doc).unwrap().into_scene().into_meshes();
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
