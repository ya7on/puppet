use std::f64::consts::PI;

use super::Mesh;
use crate::geometry::{half_extent, ring_point};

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
        let vertices = if cone { 4 * n + 1 } else { 6 * n + 2 };
        let mut mesh = Self {
            positions: Vec::with_capacity(vertices),
            normals: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(if cone { 6 * n } else { 12 * n }),
        };
        let top = mesh.cap(radius_top, half, segments);
        let bottom = mesh.cap(radius_bottom, -half, segments);

        // The side slopes between polygon edges, whose distance from the axis
        // is the apothem. Use f64 so extreme Float dimensions stay finite.
        let half_angle = PI / f64::from(segments);
        let rise = 2. * f64::from(half);
        let run = (f64::from(radius_bottom) - f64::from(radius_top)) * half_angle.cos();
        let length = rise.hypot(run);
        for i in 0..segments {
            let next = (i + 1) % segments;
            let (sin, cos) = (f64::from(2 * i + 1) * half_angle).sin_cos();
            let normal = [rise * cos, run, rise * sin].map(|v| (v / length) as f32);
            let base = mesh.positions.len() as u32;
            // Duplicate rim positions at hard edges. A tip needs only one
            // vertex per side, so neither orientation emits a collapsed quad.
            let mut side = |ring: Option<u32>, y, first, second| {
                if let Some(start) = ring {
                    for index in [first, second] {
                        mesh.positions
                            .push(mesh.positions[(start + index) as usize]);
                        mesh.normals.push(normal);
                    }
                } else {
                    mesh.positions.push([0., y, 0.]);
                    mesh.normals.push(normal);
                }
            };
            side(bottom, -half, next, i);
            side(top, half, i, next);
            mesh.indices.extend([base, base + 1, base + 2]);
            if !cone {
                mesh.indices.extend([base, base + 2, base + 3]);
            }
        }
        mesh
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
