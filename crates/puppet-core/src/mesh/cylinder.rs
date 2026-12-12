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
        let mut mesh = Self {
            positions: Vec::with_capacity(vertices),
            normals: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(if cone { 6 * n } else { 12 * n }),
        };
        let top = mesh.cap(radius_top, half, segments);
        let bottom = mesh.cap(radius_bottom, -half, segments);

        for i in 0..segments {
            let next = (i + 1) % segments;
            let point = |ring: Option<u32>, index, y| {
                ring.map_or([0., y, 0.], |start| {
                    mesh.positions[(start + index) as usize]
                })
            };
            let a = point(bottom, next, -half);
            let b = point(bottom, i, -half);
            let c = point(top, i, half);
            let d = point(top, next, half);

            // Each nonzero rim contributes a triangle. Rounding to f32 can
            // make the two triangles noncoplanar even on a regular frustum.
            let base = mesh.positions.len() as u32;
            if bottom.is_some() {
                mesh.side_triangle([a, b, c], side_normal(a, b, c));
            }
            if top.is_some() {
                let normal = side_normal(c, d, a);
                if bottom.is_some() && mesh.normals[base as usize] == normal {
                    mesh.positions.push(d);
                    mesh.normals.push(normal);
                    mesh.indices.extend([base + 2, base + 3, base]);
                } else {
                    mesh.side_triangle([c, d, a], normal);
                }
            }
        }
        mesh
    }

    fn side_triangle(&mut self, points: [Point; 3], normal: Point) {
        let base = self.positions.len() as u32;
        self.positions.extend(points);
        self.normals.extend([normal; 3]);
        self.indices.extend([base, base + 1, base + 2]);
    }

    /// Return the first rim index, or None for a point.
    fn cap(&mut self, radius: f32, y: f32, segments: u32) -> Option<u32> {
        if radius == 0. {
            return None;
        }
        let center = self.positions.len() as u32;
        let start = center + 1;
        let normal = [0., y.signum(), 0.];
        self.positions.push([0., y, 0.]);
        self.normals.push(normal);
        for i in 0..segments {
            let [x, z] = ring_point(radius, i, segments);
            self.positions.push([x, y, z]);
            self.normals.push(normal);
            let current = start + i;
            let next = start + (i + 1) % segments;
            self.indices.extend(if y > 0. {
                [center, next, current]
            } else {
                [center, current, next]
            });
        }
        Some(start)
    }
}
