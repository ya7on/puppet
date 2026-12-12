//! Export a validated, meshed Puppet scene as a self-contained binary glTF 2.0 file.

mod builder;

use std::io::{self, Write};

use gltf::binary::{Glb, Header};
use puppet_core::{Mesh, Scene};

use builder::GltfBuilder;

/// Write the scene in declaration order, keeping node translations separate from geometry.
pub fn write_glb(scene: &Scene<Mesh>, writer: impl Write) -> Result<(), gltf::Error> {
    let (root, bin) = GltfBuilder::new().build(scene);
    let json = root.to_vec()?;
    let header = Header {
        magic: *b"glTF",
        version: 2,
        length: glb_length(json.len(), bin.len())?,
    };
    Glb {
        header,
        json: json.into(),
        bin: Some(bin.into()),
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
