use glam::{Vec2, Vec3, vec2, vec3};

use super::{Mesh, QUAD_INDICES, face_normal};
use crate::geometry::{half_extent, polygon};

impl Mesh {
    pub(crate) fn extruded_polygon(mut points: Vec<Vec2>, height: f32) -> Self {
        polygon::orient(&mut points);
        let n = points.len();
        let mut mesh = Self::with_capacity(6 * n, 6 * (n - 2) + 6 * n);
        let y = half_extent(height);
        let mut min = points[0];
        let mut max = min;
        for &p in &points[1..] {
            min = min.min(p);
            max = max.max(p);
        }
        let min = min.as_dvec2();
        let size = max.as_dvec2() - min;
        for &p in &points {
            let uv = ((p.as_dvec2() - min) / size).as_vec2() * 0.5;
            mesh.vertex(vec3(p.x, -y, p.y), Vec3::NEG_Y, vec2(uv.x, 1. - uv.y));
            mesh.vertex(vec3(p.x, y, p.y), Vec3::Y, uv + Vec2::splat(0.5));
        }
        // Positive winding in XZ faces downward.
        for [a, b, c] in polygon::triangulate(&points) {
            mesh.indices
                .extend([2 * a, 2 * b, 2 * c, 2 * a + 1, 2 * c + 1, 2 * b + 1]);
        }
        mesh.polygon_sides(&points, y);
        mesh
    }

    fn polygon_sides(&mut self, points: &[Vec2], y: f32) {
        let edges = points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .map(|(&a, &b)| (a, b, a.as_dvec2().distance(b.as_dvec2())));
        let perimeter: f64 = edges.clone().map(|edge| edge.2).sum();
        let mut distance = 0.;
        for (a, b, length) in edges {
            let base = self.positions.len() as u32;
            let start = (1. - distance / perimeter) as f32;
            distance += length;
            let end = (1. - distance / perimeter) as f32;
            let bottom = vec3(a.x, -y, a.y);
            let top = vec3(a.x, y, a.y);
            let next = vec3(b.x, y, b.y);
            let normal = face_normal(bottom, top, next);
            self.vertex(bottom, normal, vec2(start, 0.5));
            self.vertex(top, normal, vec2(start, 0.));
            self.vertex(next, normal, vec2(end, 0.));
            self.vertex(vec3(b.x, -y, b.y), normal, vec2(end, 0.5));
            self.indices.extend(QUAD_INDICES.map(|i| base + i));
        }
    }
}
