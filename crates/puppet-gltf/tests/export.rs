use gltf::{
    Gltf, Semantic,
    accessor::{DataType, Dimensions},
    buffer::{Source, Target},
    mesh::Mode,
};
use puppet_core::analyze_scene;
use puppet_gltf::{ExportError, write_glb};
use puppet_parser::parse;

#[test]
fn multiple_meshes_round_trip_through_the_binary_container() {
    let ast = parse(
        "Box floor { width:4 height:0.5 depth:8 position_x:2.5 position_y:-0.25 position_z:1.4 }
         Box { depth:3 width:1 height:2 }
         Cylinder spire { radius_top:0 radius_bottom:1 height:6 segments:8 position_y:4 }
         Sphere ball { radius:0.25 position_y:7.25 }
         Capsule post { radius:0.5 height:3 segments:12 position_x:1 }
         Plane ground { width:10 depth:6 material:sand }
         ExtrudedPolygon step { points:[[-2, -1], [2, -1], [2, 0], [0, 0], [0, 1], [-2, 1]] height:1 material:sand }
         Torus ring { radius_inner:0.5 radius_outer:1 material:sand segments:16 }
         Sphere gem { radius:1 segments:4 smooth_faces:false }
         Prism roof { width:2 height:1 depth:3 material:sand left_to_right:0.25 position_y:1 }
         Material sand { albedo_color:#E8CD97 }",
    )
    .unwrap();
    let scene = analyze_scene(&ast).unwrap().into_scene().into_meshes();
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
    assert_eq!(glb.as_json().asset.version, "2.0");
    assert_eq!(glb.as_json().asset.generator.as_deref(), Some("puppet"));
    assert_eq!(glb.buffers().len(), 1);
    let buffer = glb.buffers().next().unwrap();
    assert!(matches!(buffer.source(), Source::Bin));
    assert_eq!(buffer.length(), bin.len());
    assert_eq!(glb.scenes().len(), 1);
    let half_extents = [
        [2., 0.25, 4.],
        [0.5, 1., 1.5],
        [1., 3., 1.],
        [0.25; 3],
        [0.5, 1.5, 0.5],
        [5., 0., 3.],
        [2., 0.5, 1.],
        [1., 0.25, 1.],
        [1.; 3],
        [1., 0.5, 1.5],
    ];
    assert_eq!(glb.nodes().len(), half_extents.len(), "exported nodes");
    assert_eq!(glb.meshes().len(), half_extents.len(), "exported meshes");
    let nodes = glb.default_scene().unwrap().nodes();
    assert_eq!(nodes.len(), half_extents.len(), "scene roots");
    for (node, expected) in nodes.zip(scene.nodes()) {
        assert_eq!(node.name(), expected.name.as_deref());
        assert_eq!(node.children().len(), 0);
        assert_eq!(
            node.transform().decomposed(),
            (
                expected.transform.position.to_array(),
                [0., 0., 0., 1.],
                [1.; 3]
            )
        );
        let mesh = node.mesh().unwrap();
        assert_eq!(mesh.primitives().len(), 1);
        let primitive = mesh.primitives().next().unwrap();
        assert_eq!(primitive.mode(), Mode::Triangles);
        let material = primitive.material();
        assert_eq!(
            material.index(),
            Some(expected.material().unwrap().index()),
            "material on {:?}",
            node.name()
        );
        assert!(
            !material.double_sided(),
            "front faces only on {:?}",
            node.name()
        );
        let reader = primitive.reader(|_| Some(bin));
        let data = expected.geometry().unwrap();
        assert!(
            reader
                .read_positions()
                .unwrap()
                .eq(data.positions.iter().map(|v| v.to_array()))
        );
        assert!(
            reader
                .read_normals()
                .unwrap()
                .eq(data.normals.iter().map(|v| v.to_array()))
        );
        assert!(
            reader
                .read_indices()
                .unwrap()
                .into_u32()
                .eq(data.indices.iter().copied())
        );
        assert!(
            reader
                .read_tex_coords(0)
                .unwrap()
                .into_f32()
                .eq(data.uvs.iter().map(|v| v.to_array())),
            "UV stream on node {}",
            node.index()
        );
        let bounds = primitive.bounding_box();
        let half = half_extents[node.index()];
        assert_eq!(bounds.min, half.map(|x| -x));
        assert_eq!(bounds.max, half);
    }
}

#[test]
fn offset_polygon_bounds_keep_local_extrema_and_the_sign_of_zero() {
    let ast = parse(
        "ExtrudedPolygon { points:[[-0, -7], [6, -7], [6, -2], [0, -2]] height:3 position_x:10 }",
    )
    .unwrap();
    let scene = analyze_scene(&ast).unwrap().into_scene().into_meshes();
    let mut bytes = Vec::new();
    write_glb(&scene, &mut bytes).unwrap();

    let glb = Gltf::from_slice(&bytes).unwrap();
    let mesh = glb.meshes().next().unwrap();
    let bounds = mesh.primitives().next().unwrap().bounding_box();
    assert_eq!(bounds.min, [0., -1.5, -7.], "local minimum");
    assert!(
        bounds.min[0].is_sign_negative(),
        "negative zero at the closing wall"
    );
    assert_eq!(bounds.max, [6., 1.5, -2.], "local maximum");
}

#[test]
fn each_stream_has_its_own_tightly_packed_aligned_view() {
    let ast = parse(include_str!("../../../examples/box.puppet")).unwrap();
    let scene = analyze_scene(&ast).unwrap().into_scene().into_meshes();
    let mut bytes = Vec::new();
    write_glb(&scene, &mut bytes).unwrap();
    let glb = Gltf::from_slice(&bytes).unwrap();
    assert_eq!(
        glb.views().len(),
        4 * scene
            .nodes()
            .iter()
            .filter(|n| n.geometry().is_some())
            .count()
    );
    assert_eq!(glb.accessors().len(), glb.views().len());

    let mut offset = 0;
    for mesh in glb.meshes() {
        let primitive = mesh.primitives().next().unwrap();
        let positions = primitive.get(&Semantic::Positions).unwrap();
        let normals = primitive.get(&Semantic::Normals).unwrap();
        let uvs = primitive.get(&Semantic::TexCoords(0)).unwrap();
        assert_eq!(uvs.count(), positions.count(), "one UV per vertex");
        let indices = primitive.indices().unwrap();
        for (accessor, component, dimensions, target) in [
            (
                positions,
                DataType::F32,
                Dimensions::Vec3,
                Target::ArrayBuffer,
            ),
            (
                normals,
                DataType::F32,
                Dimensions::Vec3,
                Target::ArrayBuffer,
            ),
            (uvs, DataType::F32, Dimensions::Vec2, Target::ArrayBuffer),
            (
                indices,
                DataType::U32,
                Dimensions::Scalar,
                Target::ElementArrayBuffer,
            ),
        ] {
            assert_eq!(accessor.data_type(), component);
            assert_eq!(accessor.dimensions(), dimensions);
            assert_eq!(accessor.offset(), 0);
            let view = accessor.view().unwrap();
            assert_eq!(view.target(), Some(target));
            assert_eq!(view.stride(), None);
            assert_eq!(view.offset() % 4, 0);
            assert_eq!(view.offset(), offset);
            assert_eq!(view.length(), accessor.count() * accessor.size());
            offset += view.length();
        }
    }
    assert_eq!(offset, glb.blob.unwrap().len());
}

#[test]
fn propagates_write_failures() {
    let scene = analyze_scene(&parse("Box {width:1 height:1 depth:1}").unwrap())
        .unwrap()
        .into_scene()
        .into_meshes();
    let mut tiny = [0; 4];
    let error = write_glb(&scene, &mut tiny[..]).unwrap_err();
    assert!(matches!(error, ExportError::Write(_)));
    let cause = std::error::Error::source(&error).unwrap();
    assert_eq!(
        cause.downcast_ref::<std::io::Error>().unwrap().kind(),
        std::io::ErrorKind::WriteZero
    );
}

#[test]
fn exported_node_scales_then_rotates_in_intrinsic_yxz_then_translates() {
    let ast = parse(
        "Box { width:1 height:2 depth:3
               rotation_z:-90 rotation_x:30 rotation_y:450
               position_x:5 position_y:-6 position_z:7
               scale_x:2 scale_y:3 scale_z:4 }",
    )
    .unwrap();
    let scene = analyze_scene(&ast).unwrap().into_scene().into_meshes();
    let mut bytes = Vec::new();
    write_glb(&scene, &mut bytes).unwrap();
    let glb = Gltf::from_slice(&bytes).unwrap();
    let node = glb.nodes().next().unwrap();
    // Columns are the transformed local basis vectors and the center.
    let root_three = 3_f32.sqrt();
    let expected = [
        [-1., -root_three, 0., 0.],
        [0., 0., -3., 0.],
        [2. * root_three, -2., 0., 0.],
        [5., -6., 7., 1.],
    ];
    let matrix = node.transform().matrix();
    for (column, target) in matrix.iter().zip(expected) {
        for (actual, value) in column.iter().zip(target) {
            assert!(
                (actual - value).abs() < 1e-6,
                "matrix {matrix:?}, expected {expected:?}"
            );
        }
    }
}

#[test]
fn large_exact_angles_export_the_same_orientation_as_their_remainder() {
    // 2^64 is exactly representable by a Float and leaves 16 degrees after full turns.
    let ast = parse(
        "Sphere { radius:1 rotation_y:18446744073709551616 }
         Sphere { radius:1 rotation_y:16 }",
    )
    .unwrap();
    let scene = analyze_scene(&ast).unwrap().into_scene().into_meshes();
    let mut bytes = Vec::new();
    write_glb(&scene, &mut bytes).unwrap();
    let glb = Gltf::from_slice(&bytes).unwrap();
    let mut nodes = glb.nodes();
    let large = nodes.next().unwrap().transform().matrix();
    let reduced = nodes.next().unwrap().transform().matrix();
    assert_eq!(large, reduced, "the full turns must preserve orientation");
}
