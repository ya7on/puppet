use glam::{Vec2, Vec3, vec2, vec3};

mod cylinder;
mod polygon;
mod prism;
mod round;

const QUAD_INDICES: [u32; 6] = [0, 1, 2, 0, 2, 3];

/// Local-space indexed triangles. Hard edges and UV seams split vertices.
#[derive(Debug, PartialEq)]
pub struct Mesh {
    pub positions: Vec<Vec3>,
    pub normals: Vec<Vec3>,
    /// One texture coordinate per position, with (0, 0) at the top left.
    pub uvs: Vec<Vec2>,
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

    fn vertex(&mut self, position: Vec3, normal: Vec3, uv: Vec2) {
        self.positions.push(position);
        self.normals.push(normal);
        self.uvs.push(uv);
    }

    pub(super) fn plane(size: Vec2) -> Self {
        let [x, z] = size.map(crate::geometry::half_extent).to_array();
        Self {
            positions: vec![
                vec3(-x, 0., -z),
                vec3(-x, 0., z),
                vec3(x, 0., z),
                vec3(x, 0., -z),
            ],
            normals: vec![Vec3::Y; 4],
            uvs: vec![Vec2::ZERO, Vec2::Y, Vec2::ONE, Vec2::X],
            indices: QUAD_INDICES.to_vec(),
        }
    }

    pub(super) fn cuboid(size: Vec3) -> Self {
        let half = size.map(crate::geometry::half_extent);
        let mut mesh = Self::with_capacity(24, 36);
        for axis in 0..3 {
            // Cyclic axes form a right-handed basis. Reverse one tangent on negative faces.
            let u = (axis + 1) % 3;
            let v = (axis + 2) % 3;
            for sign in [-1.0, 1.0] {
                let base = mesh.positions.len() as u32;
                let mut normal = Vec3::ZERO;
                normal[axis] = sign;
                for (s, t) in [(-1., -1.), (1., -1.), (1., 1.), (-1., 1.)] {
                    let mut corner = normal;
                    corner[u] = sign * s;
                    corner[v] = t;
                    mesh.vertex(corner * half, normal, box_uv(normal, corner));
                }
                mesh.indices.extend(QUAD_INDICES.map(|i| base + i));
            }
        }
        mesh
    }
}

/// Use the rounded mesh positions. Widen before subtracting or multiplying.
fn face_normal(a: Vec3, b: Vec3, c: Vec3) -> Vec3 {
    let [a, b, c] = [a, b, c].map(|p| p.as_dvec3());
    (b - a).cross(c - a).normalize().as_vec3()
}

/// Project unit corners onto a 3 by 2 grid as seen from outside each face.
fn box_uv(normal: Vec3, Vec3 { x, y, z }: Vec3) -> Vec2 {
    let (column, row, right, down) = match normal.to_array() {
        [0., 0., 1.] => (0., 0., x, -y),
        [1., 0., 0.] => (1., 0., -z, -y),
        [0., 0., -1.] => (2., 0., -x, -y),
        [-1., 0., 0.] => (0., 1., z, -y),
        [0., 1., 0.] => (1., 1., x, z),
        [0., -1., 0.] => (2., 1., x, -z),
        _ => unreachable!("box faces are axis-aligned"),
    };
    grid_uv(vec2(column, row), (vec2(right, down) + Vec2::ONE) * 0.5)
}

fn grid_uv(cell: Vec2, uv: Vec2) -> Vec2 {
    (cell + uv) / vec2(3., 2.)
}
