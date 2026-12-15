use super::{Mesh, Point, face_normal};
use crate::geometry::{half_extent, ring_point};

impl Mesh {
    pub(crate) fn cylinder(
        radius_top: f32,
        radius_bottom: f32,
        height: f32,
        segments: u32,
        smooth_faces: bool,
    ) -> Self {
        let half = half_extent(height);
        let n = segments as usize;
        let cone = radius_top == 0. || radius_bottom == 0.;
        let vertices = if smooth_faces {
            if cone { 3 * n + 2 } else { 4 * n + 4 }
        } else if cone {
            4 * n + 1
        } else if radius_top == radius_bottom {
            6 * n + 2
        } else {
            // Tapered sides may need two independent triangles.
            8 * n + 2
        };
        let mut mesh = Self::with_capacity(vertices, if cone { 6 * n } else { 12 * n });
        let top = mesh.cap(radius_top, half, segments);
        let bottom = mesh.cap(radius_bottom, -half, segments);

        if smooth_faces {
            let taper = f64::from(radius_bottom) - f64::from(radius_top);
            mesh.smooth_sides(bottom, top, half, taper, segments);
            return mesh;
        }
        for i in 0..segments {
            let edge =
                |start: u32| [i, (i + 1) % segments].map(|j| mesh.positions[(start + j) as usize]);
            // Only the positions wrap. The last sector reaches U = 1.
            let interval = [i, i + 1].map(|j| j as f32 / segments as f32);
            mesh.flat_side(bottom.map(edge), top.map(edge), half, interval);
        }
        mesh
    }

    fn smooth_sides(
        &mut self,
        bottom: Option<u32>,
        top: Option<u32>,
        half: f32,
        taper: f64,
        segments: u32,
    ) {
        // Normalize in f64 before narrowing so even extreme cones have finite normals.
        let height = 2. * f64::from(half);
        let length = height.hypot(taper);
        let radial = (height / length) as f32;
        let vertical = (taper / length) as f32;
        // Even steps land on rim vertices, odd steps bisect cone sectors.
        let normal = |i| {
            let [x, z] = ring_point(radial, i, 2 * segments);
            [x, vertical, z]
        };
        let mut rim = |start: u32, v| {
            let base = self.positions.len() as u32;
            for i in 0..=segments {
                let j = i % segments;
                let p = self.positions[(start + j) as usize];
                self.vertex(p, normal(2 * j), [i as f32 / segments as f32, v]);
            }
            base
        };
        let lower = bottom.map(|start| rim(start, 0.5));
        let upper = top.map(|start| rim(start, 0.));
        for i in 0..segments {
            // Each cone tip uses the direction and UV at the sector midpoint.
            let mut tip = |y, v| {
                let index = self.positions.len() as u32;
                let [left, right] = [i, i + 1].map(|j| j as f32 / segments as f32);
                let u = (left + right) * 0.5;
                self.vertex([0., y, 0.], normal(2 * i + 1), [u, v]);
                index
            };
            let a = lower.map_or_else(|| tip(-half, 0.5), |start| start + i);
            let c = upper.map_or_else(|| tip(half, 0.), |start| start + i + 1);
            if lower.is_some() {
                self.indices.extend([a, a + 1, c]);
            }
            if upper.is_some() {
                self.indices.extend([c, c - 1, a]);
            }
        }
    }

    fn flat_side(
        &mut self,
        bottom: Option<[Point; 2]>,
        top: Option<[Point; 2]>,
        half: f32,
        [left, right]: [f32; 2],
    ) {
        let [a, b] = bottom.unwrap_or([[0., -half, 0.]; 2]);
        let [d, c] = top.unwrap_or([[0., half, 0.]; 2]);
        let middle = (left + right) * 0.5;
        let uv_a = [if bottom.is_some() { left } else { middle }, 0.5];
        let uv_c = [if top.is_some() { right } else { middle }, 0.];

        // Start each normal with a rim edge. Subtracting long diagonals can
        // lose that edge when the radii differ by many orders of magnitude.
        // Rounding a tapered side can leave its two triangles noncoplanar.
        let base = self.positions.len() as u32;
        if bottom.is_some() {
            let normal = face_normal(a, b, c);
            self.vertex(a, normal, uv_a);
            self.vertex(b, normal, [right, 0.5]);
            self.vertex(c, normal, uv_c);
            self.indices.extend([base, base + 1, base + 2]);
        }
        if top.is_some() {
            let normal = face_normal(c, d, a);
            if bottom.is_some() && self.normals[base as usize] == normal {
                self.vertex(d, normal, [left, 0.]);
                self.indices.extend([base + 2, base + 3, base]);
            } else {
                let start = self.positions.len() as u32;
                self.vertex(c, normal, uv_c);
                self.vertex(d, normal, [left, 0.]);
                self.vertex(a, normal, uv_a);
                self.indices.extend([start, start + 1, start + 2]);
            }
        }
    }

    /// Return the first rim index, or None for a point.
    fn cap(&mut self, radius: f32, y: f32, segments: u32) -> Option<u32> {
        if radius == 0. {
            return None;
        }
        let center = self.positions.len() as u32;
        let start = center + 1;
        let normal = [0., y.signum(), 0.];
        let u = if y > 0. { 0.25 } else { 0.75 };
        self.vertex([0., y, 0.], normal, [u, 0.75]);
        for i in 0..segments {
            let [x, z] = ring_point(radius, i, segments);
            // Derive the disk from the angle. A subnormal rim can round
            // diagonal positions all the way to the corners of its bounds.
            let [dx, dz] = ring_point(1., i, segments);
            let uv = [u + 0.25 * dx, 0.75 + y.signum() * 0.25 * dz];
            self.vertex([x, y, z], normal, uv);
            let current = start + i;
            let next = start + (i + 1) % segments;
            self.indices.extend(if y > 0. {
                [center, current, next]
            } else {
                [center, next, current]
            });
        }
        Some(start)
    }
}
