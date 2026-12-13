use std::collections::HashSet;

use puppet_core::Mesh;

// UV seams and hard edges can split a geometric point across several indices.
// Keep exact mesh coordinates, with one representation for both signs of zero.
fn vertex(point: [f32; 3]) -> [u32; 3] {
    point.map(|value| if value == 0. { 0 } else { value.to_bits() })
}

#[track_caller]
pub fn assert_closed(mesh: &Mesh, case: &str) {
    let (triangles, tail) = mesh.indices.as_chunks::<3>();
    assert!(tail.is_empty(), "{case}: incomplete triangle {tail:?}");
    assert!(!triangles.is_empty(), "{case}: no triangles");
    let mut edges = HashSet::with_capacity(mesh.indices.len());
    for triangle in triangles {
        let [a, b, c] = triangle.map(|i| {
            *mesh
                .positions
                .get(i as usize)
                .unwrap_or_else(|| panic!("{case}: missing vertex {i} on triangle {triangle:?}"))
        });
        for (from, to) in [(a, b), (b, c), (c, a)] {
            assert!(
                from.into_iter().all(f32::is_finite),
                "{case}: invalid point {from:?}"
            );
            assert_ne!(from, to, "{case}: collapsed edge on {triangle:?}");
            assert!(
                edges.insert((vertex(from), vertex(to))),
                "{case}: repeated edge {from:?} -> {to:?} on {triangle:?}"
            );
        }
    }
    // Report the same gap across runs regardless of hash iteration order.
    if let Some(&(from, to)) = edges
        .iter()
        .filter(|&&(a, b)| !edges.contains(&(b, a)))
        .min()
    {
        panic!(
            "{case}: open edge {:?} -> {:?}",
            from.map(f32::from_bits),
            to.map(f32::from_bits)
        );
    }
}
