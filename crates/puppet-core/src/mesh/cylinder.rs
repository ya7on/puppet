use glam::{DVec2, Vec3, vec2, vec3};
use itertools::Itertools;

use super::{Mesh, face_normal};
use crate::geometry::{Ring, half_extent, ring_direction, ring_point};

fn side_profile(bottom: f32, top: f32, half: f32) -> [Ring; 2] {
    // Normalize in f64 before narrowing so even extreme cones have finite normals.
    let height = 2. * f64::from(half);
    let taper = f64::from(bottom) - f64::from(top);
    let normal = DVec2::new(height, taper).normalize().as_vec2();
    [(bottom, -half), (top, half)].map(|(radius, y)| Ring {
        radius,
        y,
        normal_radius: normal.x,
        normal_y: normal.y,
    })
}

// The final sector ends at U = 1. Cone tips sample halfway between the stored edges.
fn sector_u(i: u32, segments: u32) -> [f32; 3] {
    let [left, right] = [i, i + 1].map(|j| j as f32 / segments as f32);
    [left, (left + right) * 0.5, right]
}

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
            mesh.smooth_sides(side_profile(radius_bottom, radius_top, half), segments);
            return mesh;
        }
        for (i, next) in (0..segments).circular_tuple_windows() {
            let edge = |start: u32| [i, next].map(|j| mesh.positions[(start + j) as usize]);
            mesh.flat_side(bottom.map(edge), top.map(edge), half, sector_u(i, segments));
        }
        mesh
    }

    fn smooth_sides(&mut self, [bottom, top]: [Ring; 2], segments: u32) {
        let start = self.positions.len() as u32;
        if top.radius == 0. {
            self.push_ring(bottom, segments, 0.5);
            self.connect_cone(start, top, segments);
        } else if bottom.radius == 0. {
            self.push_ring(top, segments, 0.);
            self.connect_cone(start, bottom, segments);
        } else {
            self.push_ring(bottom, segments, 0.5);
            self.push_ring(top, segments, 0.);
            for i in 0..segments {
                self.connect_sector(start + i, 1, segments);
            }
        }
    }

    fn connect_cone(&mut self, rim: u32, tip: Ring, segments: u32) {
        let pointed_up = tip.y > 0.;
        let v = if pointed_up { 0. } else { 0.5 };
        for i in 0..segments {
            // Odd steps at twice the resolution bisect the rim sectors.
            let direction = ring_direction(2 * i + 1, 2 * segments);
            let [x, z] = ring_point(direction, tip.normal_radius).to_array();
            let [_, u, _] = sector_u(i, segments);
            let apex = self.positions.len() as u32;
            self.vertex(vec3(0., tip.y, 0.), vec3(x, tip.normal_y, z), vec2(u, v));
            let edge = rim + i;
            self.indices.extend(if pointed_up {
                [edge, edge + 1, apex]
            } else {
                [edge + 1, edge, apex]
            });
        }
    }

    fn flat_side(
        &mut self,
        bottom: Option<[Vec3; 2]>,
        top: Option<[Vec3; 2]>,
        half: f32,
        [left, middle, right]: [f32; 3],
    ) {
        let [a, b] = bottom.unwrap_or([vec3(0., -half, 0.); 2]);
        let [d, c] = top.unwrap_or([vec3(0., half, 0.); 2]);
        let uv_a = vec2(if bottom.is_some() { left } else { middle }, 0.5);
        let uv_c = vec2(if top.is_some() { right } else { middle }, 0.);

        // Start each normal with a rim edge. Subtracting long diagonals can
        // lose that edge when the radii differ by many orders of magnitude.
        // Rounding a tapered side can leave its two triangles noncoplanar.
        let base = self.positions.len() as u32;
        if bottom.is_some() {
            let normal = face_normal(a, b, c);
            self.vertex(a, normal, uv_a);
            self.vertex(b, normal, vec2(right, 0.5));
            self.vertex(c, normal, uv_c);
            self.indices.extend([base, base + 1, base + 2]);
        }
        if top.is_some() {
            let normal = face_normal(c, d, a);
            if bottom.is_some() && self.normals[base as usize] == normal {
                self.vertex(d, normal, vec2(left, 0.));
                self.indices.extend([base + 2, base + 3, base]);
            } else {
                let start = self.positions.len() as u32;
                self.vertex(c, normal, uv_c);
                self.vertex(d, normal, vec2(left, 0.));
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
        let normal = vec3(0., y.signum(), 0.);
        let u = if y > 0. { 0.25 } else { 0.75 };
        self.vertex(vec3(0., y, 0.), normal, vec2(u, 0.75));
        for (i, successor) in (0..segments).circular_tuple_windows() {
            let direction = ring_direction(i, segments);
            let [x, z] = ring_point(direction, radius).to_array();
            // Derive the disk from the angle. A subnormal rim can round
            // diagonal positions all the way to the corners of its bounds.
            let uv = vec2(u, 0.75) + vec2(0.25, y.signum() * 0.25) * direction.as_vec2();
            self.vertex(vec3(x, y, z), normal, uv);
            let current = start + i;
            let next = start + successor;
            self.indices.extend(if y > 0. {
                [center, current, next]
            } else {
                [center, next, current]
            });
        }
        Some(start)
    }
}
