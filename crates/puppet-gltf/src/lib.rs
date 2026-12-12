//! Export a validated, meshed Puppet scene as a self-contained binary glTF 2.0 file.

mod builder;

use std::{
    error::Error,
    fmt,
    io::{self, Write},
};

use gltf::binary::{Glb, Header};
use puppet_core::{Mesh, Scene};

use builder::GltfBuilder;

/// Failures while encoding a scene or sending the GLB to the caller's writer.
#[derive(Debug)]
pub enum ExportError {
    Encode(gltf::Error),
    SizeLimit,
    Write(io::Error),
}

impl From<gltf::Error> for ExportError {
    fn from(error: gltf::Error) -> Self {
        match error {
            gltf::Error::Io(error) => Self::Write(error),
            error => Self::Encode(error),
        }
    }
}

impl fmt::Display for ExportError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Encode(_) => "GLB export failed",
            Self::SizeLimit => "Scene exceeds the GLB size limit",
            Self::Write(_) => "Cannot write GLB data",
        })
    }
}

impl Error for ExportError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Encode(error) => Some(error),
            Self::SizeLimit => None,
            Self::Write(error) => Some(error),
        }
    }
}

/// Write the scene in declaration order, keeping node translations separate from geometry.
pub fn write_glb(scene: &Scene<Mesh>, writer: impl Write) -> Result<(), ExportError> {
    let (root, bin) = GltfBuilder::new().build(scene);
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
