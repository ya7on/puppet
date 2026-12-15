use std::f64::consts::FRAC_PI_2;

use glam::{Vec3, vec2, vec3};

use super::{Mesh, face_normal};
use crate::geometry::{Ring, ring_direction, ring_point, round::hemisphere, torus};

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
    pub(crate) fn torus(inner: f32, outer: f32, segments: u32, smooth_faces: bool) -> Self {
        let profile = torus::profile(inner, outer, segments);
        let sides = profile.len() - 1;
        let mut mesh = Self::with_capacity(
            profile.len() * (segments as usize + 1),
            6 * sides * segments as usize,
        );
        for (row, ring) in profile.enumerate() {
            mesh.push_ring(ring, segments, (sides - row) as f32 / sides as f32);
        }
        for i in 0..segments {
            mesh.connect_sector(i, sides as u32, segments);
        }
        mesh.shaded(smooth_faces)
    }

    // Keep the same triangles and UVs, including seams and pole copies.
    fn shaded(self, smooth_faces: bool) -> Self {
        if smooth_faces {
            return self;
        }
        let count = self.indices.len();
        let mut flat = Self::with_capacity(count, count);
        for triangle in self.indices.as_chunks::<3>().0 {
            let [a, b, c] = triangle.map(|i| self.positions[i as usize]);
            let normal = face_normal(a, b, c);
            for &i in triangle {
                flat.vertex(self.positions[i as usize], normal, self.uvs[i as usize]);
            }
        }
        flat.indices.extend(0..count as u32);
        flat
    }

    pub(super) fn push_ring(&mut self, ring: Ring, segments: u32, v: f32) {
        for i in 0..=segments {
            // Close the ring at the exact starting point, with U = 1.
            let direction = ring_direction(i % segments, segments);
            let [x, z] = ring_point(direction, ring.radius).to_array();
            let [nx, nz] = ring_point(direction, ring.normal_radius).to_array();
            self.vertex(
                vec3(x, ring.y, z),
                vec3(nx, ring.normal_y, nz),
                vec2(i as f32 / segments as f32, v),
            );
        }
    }

    pub(super) fn connect_sector(&mut self, mut a: u32, bands: u32, segments: u32) {
        for _ in 0..bands {
            let next = a + segments + 1;
            self.indices.extend([a, a + 1, next + 1, next + 1, next, a]);
            a = next;
        }
    }

    pub(crate) fn round(radius: f32, half: f32, segments: u32, smooth_faces: bool) -> Self {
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
            mesh.push_ring(ring, segments, v as f32);
        }
        mesh.connect_poles(rings, segments, half);
        mesh.shaded(smooth_faces)
    }

    /// Give each pole triangle its own tip at the midpoint of its U interval.
    fn connect_poles(&mut self, rings: u32, segments: u32, half: f32) {
        let stride = segments + 1;
        for i in 0..segments {
            let bottom = self.positions.len() as u32;
            let top = bottom + 1;
            let u = (i as f32 + 0.5) / segments as f32;
            self.vertex(vec3(0., -half, 0.), Vec3::NEG_Y, vec2(u, 1.));
            self.vertex(vec3(0., half, 0.), Vec3::Y, vec2(u, 0.));

            self.indices.extend([bottom, i + 1, i]);
            self.connect_sector(i, rings - 1, segments);
            let a = i + (rings - 1) * stride;
            self.indices.extend([top, a, a + 1]);
        }
    }
}
