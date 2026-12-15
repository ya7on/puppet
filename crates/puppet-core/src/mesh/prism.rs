use glam::{Vec2, Vec3, vec2, vec3};

use super::{Mesh, QUAD_INDICES, face_normal, grid_uv};
use crate::geometry::half_extent;

impl Mesh {
    pub(crate) fn prism(size: Vec3, left_to_right: f32) -> Self {
        let Vec3 { x, y, z } = size.map(half_extent);
        let ridge = (2. * left_to_right - 1.) * x;
        let end = |z| [vec3(-x, -y, z), vec3(x, -y, z), vec3(ridge, y, z)];
        let [left, right, top] = end(z);
        let [back_left, back_right, back_top] = end(-z);

        // Split vertices at every edge for flat shading and separate UV cells.
        let mut mesh = Self::with_capacity(2 * 3 + 3 * 4, 8 * 3);
        mesh.prism_end([left, right, top], 0., left_to_right);
        mesh.prism_end([back_right, back_left, back_top], 2., 1. - left_to_right);
        mesh.prism_quad([right, back_right, back_top, top], Vec2::X);
        mesh.prism_quad([back_left, left, top, back_top], Vec2::Y);
        mesh.prism_quad([back_left, back_right, right, left], vec2(2., 1.));
        mesh
    }

    fn prism_end(&mut self, [a, b, c]: [Vec3; 3], column: f32, peak_u: f32) {
        let base = self.positions.len() as u32;
        let normal = face_normal(a, b, c);
        let cell = vec2(column, 0.);
        self.vertex(a, normal, grid_uv(cell, Vec2::Y));
        self.vertex(b, normal, grid_uv(cell, Vec2::ONE));
        self.vertex(c, normal, grid_uv(cell, vec2(peak_u, 0.)));
        self.indices.extend([base, base + 1, base + 2]);
    }

    fn prism_quad(&mut self, corners: [Vec3; 4], cell: Vec2) {
        let base = self.positions.len() as u32;
        let [a, b, c, _] = corners;
        let normal = face_normal(a, b, c);
        let uvs = [Vec2::Y, Vec2::ONE, Vec2::X, Vec2::ZERO];
        for (point, uv) in corners.into_iter().zip(uvs) {
            self.vertex(point, normal, grid_uv(cell, uv));
        }
        self.indices.extend(QUAD_INDICES.map(|i| base + i));
    }
}
