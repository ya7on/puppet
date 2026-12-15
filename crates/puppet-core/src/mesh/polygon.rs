use glam::{DVec2, Vec2};

use super::{Mesh, QUAD_INDICES, face_normal};
use crate::geometry::{half_extent, polygon};

fn point(p: [f32; 2]) -> DVec2 {
    Vec2::from_array(p).as_dvec2()
}

impl Mesh {
    pub(crate) fn extruded_polygon(mut points: Vec<[f32; 2]>, height: f32) -> Self {
        polygon::orient(&mut points);
        let n = points.len();
        let mut mesh = Self::with_capacity(6 * n, 6 * (n - 2) + 6 * n);
        let y = half_extent(height);
        let mut min = point(points[0]);
        let mut max = min;
        for p in points[1..].iter().copied().map(point) {
            min = min.min(p);
            max = max.max(p);
        }
        let size = max - min;
        for &[x, z] in &points {
            let [u, v] = ((point([x, z]) - min) / size).as_vec2().to_array();
            mesh.vertex([x, -y, z], [0., -1., 0.], [u * 0.5, 1. - v * 0.5]);
            mesh.vertex([x, y, z], [0., 1., 0.], [0.5 + u * 0.5, 0.5 + v * 0.5]);
        }
        // Positive winding in XZ faces downward.
        for [a, b, c] in polygon::triangulate(&points) {
            mesh.indices
                .extend([2 * a, 2 * b, 2 * c, 2 * a + 1, 2 * c + 1, 2 * b + 1]);
        }
        mesh.polygon_sides(&points, y);
        mesh
    }

    fn polygon_sides(&mut self, points: &[[f32; 2]], y: f32) {
        let edges = points
            .iter()
            .zip(points.iter().cycle().skip(1))
            .map(|(&a, &b)| (a, b, point(a).distance(point(b))));
        let perimeter: f64 = edges.clone().map(|edge| edge.2).sum();
        let mut distance = 0.;
        for ([x, z], [next_x, next_z], length) in edges {
            let base = self.positions.len() as u32;
            let start = (1. - distance / perimeter) as f32;
            distance += length;
            let end = (1. - distance / perimeter) as f32;
            let normal = face_normal([x, -y, z], [x, y, z], [next_x, y, next_z]);
            self.vertex([x, -y, z], normal, [start, 0.5]);
            self.vertex([x, y, z], normal, [start, 0.]);
            self.vertex([next_x, y, next_z], normal, [end, 0.]);
            self.vertex([next_x, -y, next_z], normal, [end, 0.5]);
            self.indices.extend(QUAD_INDICES.map(|i| base + i));
        }
    }
}
