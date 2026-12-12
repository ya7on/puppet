use gltf::Gltf;
use puppet_core::analyze;
use puppet_gltf::write_glb;
use puppet_parser::parse;

fn bake(source: &str) -> Gltf {
    let scene = analyze(&parse(source).unwrap())
        .unwrap()
        .into_scene()
        .into_meshes();
    let mut bytes = Vec::new();
    write_glb(&scene, &mut bytes).unwrap();
    Gltf::from_slice(&bytes).unwrap()
}

#[test]
fn red_cube_has_one_opaque_nonmetallic_material_and_no_textures() {
    let glb = bake(include_str!("../../../examples/red_cube.puppet"));
    assert_eq!(glb.materials().len(), 1);
    assert_eq!(glb.textures().len(), 0);
    let mesh = glb.meshes().next().unwrap();
    let material = mesh.primitives().next().unwrap().material();
    assert_eq!(material.name(), Some("red"));
    assert_eq!(material.alpha_mode(), gltf::material::AlphaMode::Opaque);
    let pbr = material.pbr_metallic_roughness();
    assert_eq!(pbr.base_color_factor(), [1., 0., 0., 1.]);
    assert_eq!(pbr.metallic_factor(), 0.);
    assert_eq!(pbr.roughness_factor(), 1.);
}

#[test]
fn shared_colors_are_linearized_once_and_unused_resources_are_omitted() {
    let glb = bake(
        "Box a {width:1 height:1 depth:1 material:tint}
         Material unused {}
         Material {}
         Material white {}
         Box b {width:1 height:1 depth:1 material:white}
         Material tint {albedo_color:#0a0B80}
         Cylinder c {radius_top:0.5 radius_bottom:1 height:1 material:tint}
         Box d {width:1 height:1 depth:1}",
    );
    assert_eq!(glb.materials().len(), 2);
    assert_eq!(glb.nodes().len(), 4);
    let ids: Vec<_> = glb
        .meshes()
        .map(|m| m.primitives().next().unwrap().material().index())
        .collect();
    assert_eq!(ids, [Some(0), Some(1), Some(0), None]);
    let mut materials = glb.materials();
    let tint = materials.next().unwrap();
    assert_eq!(tint.name(), Some("tint"));
    let rgba = tint.pbr_metallic_roughness().base_color_factor();
    for (actual, expected) in rgba
        .into_iter()
        .zip([0.00303527, 0.00334654, 0.2158605, 1.])
    {
        assert!((actual - expected).abs() < 1e-7, "{rgba:?}");
    }
    assert_eq!(
        materials
            .next()
            .unwrap()
            .pbr_metallic_roughness()
            .base_color_factor(),
        [1.; 4]
    );
}

#[test]
fn unpainted_boxes_keep_the_default_gltf_material() {
    let glb = bake(include_str!("../../../examples/cube.puppet"));
    assert_eq!(glb.materials().len(), 0);
    assert_eq!(
        glb.meshes()
            .next()
            .unwrap()
            .primitives()
            .next()
            .unwrap()
            .material()
            .index(),
        None
    );
}
