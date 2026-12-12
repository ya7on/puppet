use gltf::json::{
    accessor::{FLOAT, UNSIGNED_INT},
    buffer::{ARRAY_BUFFER, ELEMENT_ARRAY_BUFFER},
};
use serde_json::{Value, json};

/// One tightly packed buffer view per accessor. All components are four bytes.
#[derive(Default)]
pub(super) struct Buffer {
    pub bytes: Vec<u8>,
    pub views: Vec<Value>,
    pub accessors: Vec<Value>,
}

impl Buffer {
    fn append(
        &mut self,
        target: u32,
        data: impl Iterator<Item = [u8; 4]>,
        mut accessor: Value,
    ) -> usize {
        let offset = self.bytes.len();
        self.bytes.extend(data.flatten());
        accessor["bufferView"] = json!(self.views.len());
        self.views.push(json!({
            "buffer": 0,
            "byteOffset": offset,
            "byteLength": self.bytes.len() - offset,
            "target": target
        }));
        let index = self.accessors.len();
        self.accessors.push(accessor);
        index
    }

    pub fn vectors(&mut self, vectors: &[[f32; 3]]) -> usize {
        self.append(
            ARRAY_BUFFER,
            vectors.iter().flatten().copied().map(f32::to_le_bytes),
            json!({"componentType": FLOAT, "type": "VEC3", "count": vectors.len()}),
        )
    }

    pub fn positions(&mut self, positions: &[[f32; 3]]) -> usize {
        let mut min = positions[0];
        let mut max = min;
        for point in positions {
            for axis in 0..3 {
                min[axis] = min[axis].min(point[axis]);
                max[axis] = max[axis].max(point[axis]);
            }
        }
        let index = self.vectors(positions);
        self.accessors[index]["min"] = json!(min);
        self.accessors[index]["max"] = json!(max);
        index
    }

    pub fn indices(&mut self, indices: &[u32]) -> usize {
        self.append(
            ELEMENT_ARRAY_BUFFER,
            indices.iter().copied().map(u32::to_le_bytes),
            json!({"componentType": UNSIGNED_INT, "type": "SCALAR", "count": indices.len()}),
        )
    }
}
