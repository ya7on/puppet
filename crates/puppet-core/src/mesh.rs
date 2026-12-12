mod cylinder;
mod round;

const QUAD_INDICES: [u32; 6] = [0, 1, 2, 0, 2, 3];

/// Local-space indexed triangles. Flat faces split vertices at hard edges.
#[derive(Debug, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    pub indices: Vec<u32>,
}

impl Mesh {
    pub(super) fn plane(size: [f32; 2]) -> Self {
        let [x, z] = size.map(crate::geometry::half_extent);
        Self {
            positions: vec![[-x, 0., -z], [-x, 0., z], [x, 0., z], [x, 0., -z]],
            normals: vec![[0., 1., 0.]; 4],
            indices: QUAD_INDICES.to_vec(),
        }
    }

    pub(super) fn cuboid(size: [f32; 3]) -> Self {
        let half = size.map(crate::geometry::half_extent);
        let mut positions = Vec::with_capacity(24);
        let mut normals = Vec::with_capacity(24);
        let mut indices = Vec::with_capacity(36);
        for axis in 0..3 {
            // Cyclic axes form a right-handed basis. Reverse one tangent on negative faces.
            let u = (axis + 1) % 3;
            let v = (axis + 2) % 3;
            for sign in [-1.0, 1.0] {
                let base = positions.len() as u32;
                let mut normal = [0.0; 3];
                normal[axis] = sign;
                for (s, t) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    let mut point = [0.0; 3];
                    point[axis] = sign * half[axis];
                    point[u] = sign * s * half[u];
                    point[v] = t * half[v];
                    positions.push(point);
                    normals.push(normal);
                }
                indices.extend(QUAD_INDICES.map(|i| base + i));
            }
        }
        Self {
            positions,
            normals,
            indices,
        }
    }
}
