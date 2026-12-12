use std::f64::consts::FRAC_PI_2;

use super::Mesh;
use crate::geometry::{ring_point, round::hemisphere};

/// Fraction of the meridian per latitude band. Compute in f64 to keep
/// arc lengths finite even at the largest radius. At the other extreme,
/// leave at least one representable step below the bottom pole (V = 1).
fn latitude_step(radius: f32, half: f32, bands: u32) -> f64 {
    let arc = FRAC_PI_2 * f64::from(radius);
    let straight = 2. * (f64::from(half) - f64::from(radius));
    let step = arc / (2. * arc + straight) / f64::from(bands);
    step.max(f64::from(1. - 1_f32.next_down()))
}

impl Mesh {
    pub(crate) fn round(radius: f32, half: f32, segments: u32) -> Self {
        let upper = hemisphere(radius, half, segments);
        let bands = upper.len() as u32;
        let shared_equator = half == radius;
        let rings = 2 * bands - u32::from(shared_equator);
        let vertices = rings * (segments + 1) + 2 * segments;
        let mut mesh = Self::with_capacity(vertices as usize, (6 * rings * segments) as usize);

        let step = latitude_step(radius, half, bands);
        let lower = hemisphere(radius, half, segments).rev().map(|mut ring| {
            ring.y = -ring.y;
            ring.normal_y = -ring.normal_y;
            ring
        });
        let profile = lower.chain(upper.skip(usize::from(shared_equator)));
        for (row, ring) in (0..rings).zip(profile) {
            let v = if row < bands {
                1. - f64::from(row + 1) * step
            } else {
                f64::from(rings - row) * step
            };
            for i in 0..=segments {
                // Close the ring at the exact starting point, with U = 1.
                let [x, z] = ring_point(ring.radius, i % segments, segments);
                let [nx, nz] = ring_point(ring.normal_radius, i % segments, segments);
                mesh.vertex(
                    [x, ring.y, z],
                    [nx, ring.normal_y, nz],
                    [i as f32 / segments as f32, v as f32],
                );
            }
        }
        mesh.connect_rings(rings, segments, half);
        mesh
    }

    /// Give each pole triangle its own tip at the midpoint of its U interval.
    fn connect_rings(&mut self, rings: u32, segments: u32, half: f32) {
        let stride = segments + 1;
        for i in 0..segments {
            let bottom = self.positions.len() as u32;
            let top = bottom + 1;
            let u = (i as f32 + 0.5) / segments as f32;
            self.vertex([0., -half, 0.], [0., -1., 0.], [u, 1.]);
            self.vertex([0., half, 0.], [0., 1., 0.], [u, 0.]);

            let mut a = i;
            self.indices.extend([bottom, a + 1, a]);
            for _ in 1..rings {
                let next = a + stride;
                self.indices.extend([a, a + 1, next + 1, next + 1, next, a]);
                a = next;
            }
            self.indices.extend([top, a, a + 1]);
        }
    }
}
