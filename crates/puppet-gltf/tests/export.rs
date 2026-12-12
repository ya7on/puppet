use gltf::{Gltf, mesh::Mode};
use puppet_core::analyze;
use puppet_gltf::write_glb;
use puppet_parser::parse;

#[test]
fn multiple_meshes_round_trip_through_the_binary_container() {
    let ast =
        parse("box floor { size:[4,0.5,8] position:[0,-0.25,0] } box {size:[1,2,3]}").unwrap();
    let scene = analyze(&ast).unwrap().into_meshes();
    let mut bytes = Vec::new();
    write_glb(&scene, &mut bytes).unwrap();

    assert_eq!(&bytes[0..4], b"glTF");
    assert_eq!(u32::from_le_bytes(bytes[4..8].try_into().unwrap()), 2);
    assert_eq!(
        u32::from_le_bytes(bytes[8..12].try_into().unwrap()) as usize,
        bytes.len()
    );
    let glb = Gltf::from_slice(&bytes).unwrap();
    let bin = glb.blob.as_deref().unwrap();
    assert_eq!(glb.buffers().len(), 1);
    assert_eq!(glb.buffers().next().unwrap().length(), bin.len());
    let nodes = glb.default_scene().unwrap().nodes();
    assert_eq!(nodes.len(), 2);
    for (node, expected) in nodes.zip(scene.nodes()) {
        assert_eq!(node.name(), expected.name.as_deref());
        assert_eq!(node.transform().decomposed().0, expected.position);
        let mesh = node.mesh().unwrap();
        let primitive = mesh.primitives().next().unwrap();
        assert_eq!(primitive.mode(), Mode::Triangles);
        let reader = primitive.reader(|_| Some(bin));
        let data = &expected.geometry;
        assert!(
            reader
                .read_positions()
                .unwrap()
                .eq(data.positions.iter().copied())
        );
        assert!(
            reader
                .read_normals()
                .unwrap()
                .eq(data.normals.iter().copied())
        );
        assert!(
            reader
                .read_indices()
                .unwrap()
                .into_u32()
                .eq(data.indices.iter().copied())
        );
        let bounds = primitive.bounding_box();
        let half = if node.index() == 0 {
            [2., 0.25, 4.]
        } else {
            [0.5, 1., 1.5]
        };
        assert_eq!(bounds.min, half.map(|x| -x));
        assert_eq!(bounds.max, half);
    }
}

#[test]
fn propagates_write_failures() {
    let scene = analyze(&parse("box {size:[1,1,1]}").unwrap())
        .unwrap()
        .into_meshes();
    let mut tiny = [0; 4];
    assert!(matches!(
        write_glb(&scene, &mut tiny[..]),
        Err(gltf::Error::Io(_))
    ));
}
