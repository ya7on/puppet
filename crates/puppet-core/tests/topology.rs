mod common;

use common::topology::assert_closed;
use puppet_core::{Mesh, Vec3};

fn tetrahedron() -> Mesh {
    // The last face uses a separate vertex at the origin.
    Mesh {
        positions: vec![
            Vec3::ZERO,
            Vec3::X,
            Vec3::Y,
            Vec3::Z,
            Vec3::new(-0., 0., -0.),
        ],
        indices: vec![0, 2, 1, 0, 1, 3, 1, 2, 3, 4, 3, 2],
        normals: vec![],
        uvs: vec![],
    }
}

#[test]
fn split_vertices_with_signed_zero_share_an_endpoint() {
    assert_closed(&tetrahedron(), "split origin");
}

#[test]
#[should_panic(expected = "open edge")]
fn distinct_subnormal_endpoints_leave_an_open_edge() {
    let mut mesh = tetrahedron();
    mesh.positions[4][0] = f32::from_bits(1);
    assert_closed(&mesh, "gap at origin");
}

#[test]
#[should_panic(expected = "repeated edge")]
fn repeated_faces_fail_even_when_every_edge_has_a_reverse() {
    let mut mesh = tetrahedron();
    mesh.indices.extend_from_within(0..3);
    assert_closed(&mesh, "duplicate base");
}

#[test]
#[should_panic(expected = "incomplete triangle")]
fn trailing_indices_fail_closure() {
    let mut mesh = tetrahedron();
    mesh.indices.push(0);
    assert_closed(&mesh, "extra index");
}

#[test]
#[should_panic(expected = "collapsed edge")]
fn coincident_endpoints_fail_closure() {
    let mut mesh = tetrahedron();
    mesh.positions[2] = mesh.positions[0];
    assert_closed(&mesh, "collapsed side");
}

#[test]
#[should_panic(expected = "broken side: missing vertex 5 on triangle [0, 2, 5]")]
fn missing_vertices_identify_the_case_and_triangle() {
    let mut mesh = tetrahedron();
    mesh.indices[2] = 5;
    assert_closed(&mesh, "broken side");
}

#[test]
#[should_panic(expected = "invalid point")]
fn nonfinite_positions_fail_closure() {
    let mut mesh = tetrahedron();
    mesh.positions[0][2] = f32::NAN;
    assert_closed(&mesh, "nonfinite origin");
}

#[test]
#[should_panic(expected = "no triangles")]
fn empty_surfaces_fail_closure() {
    let mut mesh = tetrahedron();
    mesh.indices.clear();
    assert_closed(&mesh, "missing surface");
}
