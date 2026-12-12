mod cylinder;
mod polygon;
mod round;

const QUAD_INDICES: [u32; 6] = [0, 1, 2, 0, 2, 3];

/// Local-space indexed triangles. Hard edges and UV seams split vertices.
#[derive(Debug, PartialEq)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub normals: Vec<[f32; 3]>,
    /// One texture coordinate per position, with (0, 0) at the top left.
    pub uvs: Vec<[f32; 2]>,
    pub indices: Vec<u32>,
}

impl Mesh {
    fn with_capacity(vertices: usize, indices: usize) -> Self {
        Self {
            positions: Vec::with_capacity(vertices),
            normals: Vec::with_capacity(vertices),
            uvs: Vec::with_capacity(vertices),
            indices: Vec::with_capacity(indices),
        }
    }

    fn vertex(&mut self, position: [f32; 3], normal: [f32; 3], uv: [f32; 2]) {
        self.positions.push(position);
        self.normals.push(normal);
        self.uvs.push(uv);
    }

    pub(super) fn plane(size: [f32; 2]) -> Self {
        let [x, z] = size.map(crate::geometry::half_extent);
        Self {
            positions: vec![[-x, 0., -z], [-x, 0., z], [x, 0., z], [x, 0., -z]],
            normals: vec![[0., 1., 0.]; 4],
            uvs: vec![[0., 0.], [0., 1.], [1., 1.], [1., 0.]],
            indices: QUAD_INDICES.to_vec(),
        }
    }

    pub(super) fn cuboid(size: [f32; 3]) -> Self {
        let half = size.map(crate::geometry::half_extent);
        let mut mesh = Self::with_capacity(24, 36);
        for axis in 0..3 {
            // Cyclic axes form a right-handed basis. Reverse one tangent on negative faces.
            let u = (axis + 1) % 3;
            let v = (axis + 2) % 3;
            for sign in [-1.0, 1.0] {
                let base = mesh.positions.len() as u32;
                let mut normal = [0.0; 3];
                normal[axis] = sign;
                for (s, t) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    let mut corner = normal;
                    corner[u] = sign * s;
                    corner[v] = t;
                    let point = [0, 1, 2].map(|i| corner[i] * half[i]);
                    mesh.vertex(point, normal, box_uv(normal, corner));
                }
                mesh.indices.extend(QUAD_INDICES.map(|i| base + i));
            }
        }
        mesh
    }
}

/// Project unit corners onto a 3 by 2 grid as seen from outside each face.
fn box_uv(normal: [f32; 3], [x, y, z]: [f32; 3]) -> [f32; 2] {
    let (column, row, right, down) = match normal {
        [0., 0., 1.] => (0., 0., x, -y),
        [1., 0., 0.] => (1., 0., -z, -y),
        [0., 0., -1.] => (2., 0., -x, -y),
        [-1., 0., 0.] => (0., 1., z, -y),
        [0., 1., 0.] => (1., 1., x, z),
        [0., -1., 0.] => (2., 1., x, -z),
        _ => unreachable!("box faces are axis-aligned"),
    };
    [
        (column + (right + 1.) * 0.5) / 3.,
        (row + (down + 1.) * 0.5) / 2.,
    ]
}
