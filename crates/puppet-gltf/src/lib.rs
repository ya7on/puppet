//! Export a validated, meshed Puppet scene as a self-contained binary glTF 2.0 file.

mod builder;
mod textures;

pub use textures::{TextureInput, Textures};

use std::io::{self, Write};

use gltf::binary::{Glb, Header};
use puppet_core::{Mesh, Scene};

use builder::GltfBuilder;

/// Failures while encoding a scene or sending the GLB to the caller's writer.
#[derive(Debug, thiserror::Error)]
pub enum ExportError {
    #[error("GLB export failed")]
    Encode(#[source] gltf::Error),
    #[error("Scene exceeds the GLB size limit")]
    SizeLimit,
    #[error("Cannot export texture: {0}")]
    Texture(String),
    #[error("Cannot write GLB data")]
    Write(#[source] io::Error),
}

impl From<gltf::Error> for ExportError {
    fn from(error: gltf::Error) -> Self {
        match error {
            gltf::Error::Io(error) => Self::Write(error),
            error => Self::Encode(error),
        }
    }
}

/// Write the scene in declaration order, keeping node transforms separate from geometry.
pub fn write_glb(scene: &Scene<Mesh>, writer: impl Write) -> Result<(), ExportError> {
    write_glb_with_textures(scene, &Textures::default(), writer)
}

/// Embed maps from the supplied texture set using the scene's generated UVs.
pub fn write_glb_with_textures(
    scene: &Scene<Mesh>,
    textures: &Textures,
    writer: impl Write,
) -> Result<(), ExportError> {
    let (root, bin) = GltfBuilder::new().build(scene, textures)?;
    let json = root.to_vec().map_err(gltf::Error::from)?;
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
    .map_err(ExportError::from)
}

fn glb_length(json: usize, bin: usize) -> Result<u32, ExportError> {
    // Include the file header, both chunk headers and four-byte padding.
    let length = 12 + 8 + (json as u64).next_multiple_of(4) + 8 + (bin as u64).next_multiple_of(4);
    u32::try_from(length).map_err(|_| ExportError::SizeLimit)
}

#[cfg(test)]
mod tests {
    #[test]
    fn checks_padded_chunk_lengths_before_writing_the_header() {
        assert_eq!(super::glb_length(5, 4).unwrap(), 40);
        assert!(matches!(
            super::glb_length(5, u32::MAX as usize - 36),
            Err(super::ExportError::SizeLimit)
        ));
    }
}
