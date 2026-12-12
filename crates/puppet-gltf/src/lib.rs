//! Export a validated, meshed Puppet scene as a self-contained binary glTF 2.0 file.

mod buffer;

use std::io::{self, Write};

use gltf::binary::{Glb, Header};
use puppet_core::{Mesh, Scene};
use serde_json::json;

use buffer::Buffer;

/// Write the scene in declaration order, keeping node translations separate from geometry.
pub fn write_glb(scene: &Scene<Mesh>, writer: impl Write) -> Result<(), gltf::Error> {
    let mut buffer = Buffer::default();
    let mut nodes = Vec::new();
    let mut meshes = Vec::new();

    for node in scene.nodes() {
        let mut descriptor = json!({"mesh": meshes.len(), "translation": node.position});
        if let Some(name) = &node.name {
            descriptor["name"] = json!(name);
        }
        nodes.push(descriptor);

        let mesh = &node.geometry;
        let positions = buffer.positions(&mesh.positions);
        let normals = buffer.vectors(&mesh.normals);
        let indices = buffer.indices(&mesh.indices);
        meshes.push(json!({
            "primitives": [{
                "attributes": {"POSITION": positions, "NORMAL": normals},
                "indices": indices
            }]
        }));
    }

    let json = serde_json::to_vec(&json!({
        "asset": {"version": "2.0", "generator": "puppet"},
        "scene": 0,
        "scenes": [{"nodes": (0..nodes.len()).collect::<Vec<_>>()}],
        "nodes": nodes,
        "meshes": meshes,
        "accessors": buffer.accessors,
        "bufferViews": buffer.views,
        "buffers": [{"byteLength": buffer.bytes.len()}]
    }))?;

    let header = Header {
        magic: *b"glTF",
        version: 2,
        length: glb_length(json.len(), buffer.bytes.len())?,
    };
    Glb {
        header,
        json: json.into(),
        bin: Some(buffer.bytes.into()),
    }
    .to_writer(writer)
}

fn glb_length(json: usize, bin: usize) -> io::Result<u32> {
    // Include the file header, both chunk headers and four-byte padding.
    let length = 12 + 8 + (json as u64).next_multiple_of(4) + 8 + (bin as u64).next_multiple_of(4);
    u32::try_from(length).map_err(|_| io::Error::other("Scene exceeds the GLB size limit"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn checks_padded_chunk_lengths_before_writing_the_header() {
        assert_eq!(super::glb_length(5, 4).unwrap(), 40);
        assert!(super::glb_length(5, u32::MAX as usize - 36).is_err());
    }
}
