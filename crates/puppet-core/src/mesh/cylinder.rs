use super::Mesh;
use crate::geometry::{half_extent, ring_point};

type Point = [f32; 3];

/// Start with the edge on one rim. Subtracting two long diagonals can
/// lose that edge entirely when the radii differ by many orders of magnitude.
fn side_normal(a: Point, b: Point, c: Point) -> Point {
    let edge = |p: Point| [0, 1, 2].map(|i| f64::from(p[i]) - f64::from(a[i]));
    let [x, y, z] = edge(b);
    let [u, v, w] = edge(c);
    let normal = [y * w - z * v, z * u - x * w, x * v - y * u];
    let length = normal[0].hypot(normal[1]).hypot(normal[2]);
    normal.map(|component| (component / length) as f32)
}

impl Mesh {
    pub(crate) fn cylinder(
        radius_top: f32,
        radius_bottom: f32,
        height: f32,
        segments: u32,
    ) -> Self {
        let half = half_extent(height);
        let n = segments as usize;
        let cone = radius_top == 0. || radius_bottom == 0.;
        let vertices = if cone {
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

        for i in 0..segments {
            let edge =
                |start: u32| [i, (i + 1) % segments].map(|j| mesh.positions[(start + j) as usize]);
            // Only the positions wrap. The last sector reaches U = 1.
            let interval = [i, i + 1].map(|j| j as f32 / segments as f32);
            mesh.side(bottom.map(edge), top.map(edge), half, interval);
        }
        mesh
    }

    fn side(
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

        // Rounding a tapered side can leave its two triangles noncoplanar.
        let base = self.positions.len() as u32;
        if bottom.is_some() {
            let normal = side_normal(a, b, c);
            self.vertex(a, normal, uv_a);
            self.vertex(b, normal, [right, 0.5]);
            self.vertex(c, normal, uv_c);
            self.indices.extend([base, base + 1, base + 2]);
        }
        if top.is_some() {
            let normal = side_normal(c, d, a);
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
