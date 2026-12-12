use super::{Mesh, QUAD_INDICES};
use crate::geometry::{half_extent, polygon};

impl Mesh {
    pub(crate) fn extruded_polygon(mut points: Vec<[f32; 2]>, height: f32) -> Self {
        polygon::orient(&mut points);
        let n = points.len();
        let mut mesh = Self::with_capacity(6 * n, 6 * (n - 2) + 6 * n);
        let y = half_extent(height);
        let [u, v] = [0, 1].map(|axis| {
            let values = points.iter().map(|p| f64::from(p[axis]));
            let min = values.clone().fold(f64::INFINITY, f64::min);
            let max = values.fold(f64::NEG_INFINITY, f64::max);
            move |value: f32| ((f64::from(value) - min) / (max - min)) as f32
        });
        for &[x, z] in &points {
            mesh.vertex([x, -y, z], [0., -1., 0.], [u(x) * 0.5, 1. - v(z) * 0.5]);
            mesh.vertex(
                [x, y, z],
                [0., 1., 0.],
                [0.5 + u(x) * 0.5, 0.5 + v(z) * 0.5],
            );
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
            .map(|(&a, &b)| {
                let [dx, dz] = [0, 1].map(|i| f64::from(b[i]) - f64::from(a[i]));
                let length = dx.hypot(dz);
                let normal = [(dz / length) as f32, 0., (-dx / length) as f32];
                (a, b, length, normal)
            });
        let perimeter: f64 = edges.clone().map(|edge| edge.2).sum();
        let mut distance = 0.;
        for ([x, z], [next_x, next_z], length, normal) in edges {
            let base = self.positions.len() as u32;
            let start = (1. - distance / perimeter) as f32;
            distance += length;
            let end = (1. - distance / perimeter) as f32;
            self.vertex([x, -y, z], normal, [start, 0.5]);
            self.vertex([x, y, z], normal, [start, 0.]);
            self.vertex([next_x, y, next_z], normal, [end, 0.]);
            self.vertex([next_x, -y, next_z], normal, [end, 0.5]);
            self.indices.extend(QUAD_INDICES.map(|i| base + i));
        }
    }
}
