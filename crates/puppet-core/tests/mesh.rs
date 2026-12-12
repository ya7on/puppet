use puppet_core::analyze;
use puppet_parser::parse;

#[test]
fn cuboid_has_six_outward_faces_with_flat_normals() {
    let doc = parse("box tower { size: [2,4,6] position: [4,5,6] }").unwrap();
    let scene = analyze(&doc).unwrap().into_meshes();
    let node = &scene.nodes()[0];
    assert_eq!(node.name.as_deref(), Some("tower"));
    assert_eq!(node.position, [4., 5., 6.]);
    let mesh = &node.geometry;
    assert_eq!(mesh.positions.len(), 24);
    assert_eq!(mesh.normals.len(), 24);
    assert_eq!(mesh.indices.len(), 36);

    let mut face_triangles = [0; 6];
    for face in mesh.indices.chunks_exact(3) {
        let [a, b, c] = [face[0], face[1], face[2]].map(|idx| idx as usize);
        let n = mesh.normals[a];
        assert_eq!(mesh.normals[b], n);
        assert_eq!(mesh.normals[c], n);
        assert_eq!(n.map(f32::abs).iter().sum::<f32>(), 1.);
        let axis = n.iter().position(|x| x.abs() == 1.).unwrap();
        face_triangles[axis * 2 + usize::from(n[axis] > 0.)] += 1;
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
    }
    assert_eq!(face_triangles, [2; 6]);
}
