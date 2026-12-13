//! Decode source images once and validate each pair of scalar maps before export.
use std::{collections::HashMap, io};

use image::RgbImage;
use puppet_core::MaterialTextures;

#[derive(Default)]
pub struct Textures {
    images: HashMap<String, RgbImage>,
}

impl Textures {
    /// Read each distinct path once. The caller resolves paths relative to the source.
    pub fn load(
        inputs: impl Iterator<Item = MaterialTextures>,
        mut read: impl FnMut(&str) -> io::Result<Vec<u8>>,
    ) -> Result<Self, String> {
        let mut textures = Self::default();
        for maps in inputs {
            for path in [&maps.albedo, &maps.metallic, &maps.roughness]
                .into_iter()
                .flatten()
            {
                if !textures.images.contains_key(path) {
                    let bytes = read(path).map_err(|e| format!("Cannot read '{path}': {e}"))?;
                    let image = image::load_from_memory(&bytes)
                        .map_err(|e| format!("Cannot decode '{path}' as PNG or JPEG: {e}"))?;
                    textures.images.insert(path.clone(), image.into_rgb8());
                }
            }
            textures.scalar_maps(&maps)?;
        }
        Ok(textures)
    }

    pub(crate) fn get(&self, path: &str) -> Result<&RgbImage, String> {
        self.images
            .get(path)
            .ok_or_else(|| format!("Missing texture '{path}'"))
    }

    pub(crate) fn scalar_maps(
        &self,
        maps: &MaterialTextures,
    ) -> Result<[Option<&RgbImage>; 2], String> {
        let lookup = |path: &str| self.get(path);
        let metal = maps.metallic.as_deref().map(lookup).transpose()?;
        let rough = maps.roughness.as_deref().map(lookup).transpose()?;
        if let (Some((m, m_path)), Some((r, r_path))) = (
            metal.zip(maps.metallic.as_deref()),
            rough.zip(maps.roughness.as_deref()),
        ) && m.dimensions() != r.dimensions()
        {
            return Err(format!(
                "Metallic '{m_path}' ({} × {}) and roughness '{r_path}' ({} × {}) must have the same dimensions",
                m.width(),
                m.height(),
                r.width(),
                r.height(),
            ));
        }
        Ok([metal, rough])
    }
}
