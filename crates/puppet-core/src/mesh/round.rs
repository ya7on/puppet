use super::Mesh;
use crate::geometry::{ring_point, round::hemisphere};

impl Mesh {
    pub(crate) fn round(radius: f32, half: f32, segments: u32) -> Self {
        let upper = hemisphere(radius, half, segments);
        let shared_equator = usize::from(half == radius);
        let rings = (2 * upper.len() - shared_equator) as u32;
        let vertices = (rings * segments + 2) as usize;
        let mut mesh = Self {
            positions: Vec::with_capacity(vertices),
            normals: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(6 * (vertices - 2)),
        };
        let lower = hemisphere(radius, half, segments).rev().map(|mut ring| {
            ring.y = -ring.y;
            ring.normal_y = -ring.normal_y;
            ring
        });
        for ring in lower.chain(upper.skip(shared_equator)) {
            for i in 0..segments {
                let [x, z] = ring_point(ring.radius, i, segments);
                let [nx, nz] = ring_point(ring.normal_radius, i, segments);
                mesh.positions.push([x, ring.y, z]);
                mesh.normals.push([nx, ring.normal_y, nz]);
            }
        }
        mesh.connect_rings(rings, segments, half);
        mesh
    }

    /// Rings run from bottom to top. Each pole needs just one vertex.
    fn connect_rings(&mut self, rings: u32, segments: u32, half: f32) {
        let bottom = rings * segments;
        let top = bottom + 1;
        for sign in [-1., 1.] {
            self.positions.push([0., sign * half, 0.]);
            self.normals.push([0., sign, 0.]);
        }
        for i in 0..segments {
            let mut a = i;
            let mut b = (i + 1) % segments;
            self.indices.extend([bottom, b, a]);
            for _ in 1..rings {
                self.indices
                    .extend([a, b, b + segments, b + segments, a + segments, a]);
                a += segments;
                b += segments;
            }
            self.indices.extend([top, a, b]);
        }
    }
}
