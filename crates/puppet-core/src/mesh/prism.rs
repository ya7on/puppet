use super::{Mesh, Point, QUAD_INDICES, face_normal, grid_uv};
use crate::geometry::half_extent;

impl Mesh {
    pub(crate) fn prism(size: [f32; 3], left_to_right: f32) -> Self {
        let [x, y, z] = size.map(half_extent);
        let ridge = (2. * left_to_right - 1.) * x;
        let end = |z| [[-x, -y, z], [x, -y, z], [ridge, y, z]];
        let [left, right, top] = end(z);
        let [back_left, back_right, back_top] = end(-z);

        // Split vertices at every edge for flat shading and separate UV cells.
        let mut mesh = Self::with_capacity(2 * 3 + 3 * 4, 8 * 3);
        mesh.prism_end([left, right, top], 0., left_to_right);
        mesh.prism_end([back_right, back_left, back_top], 2., 1. - left_to_right);
        mesh.prism_quad([right, back_right, back_top, top], [1., 0.]);
        mesh.prism_quad([back_left, left, top, back_top], [0., 1.]);
        mesh.prism_quad([back_left, back_right, right, left], [2., 1.]);
        mesh
    }

    fn prism_end(&mut self, [a, b, c]: [Point; 3], column: f32, peak_u: f32) {
        let base = self.positions.len() as u32;
        let normal = face_normal(a, b, c);
        let cell = [column, 0.];
        self.vertex(a, normal, grid_uv(cell, [0., 1.]));
        self.vertex(b, normal, grid_uv(cell, [1., 1.]));
        self.vertex(c, normal, grid_uv(cell, [peak_u, 0.]));
        self.indices.extend([base, base + 1, base + 2]);
    }

    fn prism_quad(&mut self, corners: [Point; 4], cell: [f32; 2]) {
        let base = self.positions.len() as u32;
        let [a, b, c, _] = corners;
        let normal = face_normal(a, b, c);
        let uvs = [[0., 1.], [1., 1.], [1., 0.], [0., 0.]];
        for (point, uv) in corners.into_iter().zip(uvs) {
            self.vertex(point, normal, grid_uv(cell, uv));
        }
        self.indices.extend(QUAD_INDICES.map(|i| base + i));
    }
}
