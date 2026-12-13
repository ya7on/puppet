//! Validate scalar pairs before generated pixels are available.
use std::{collections::HashMap, io, sync::Arc};

use image::RgbImage;
use puppet_core::MaterialTextures;

/// A file to decode now or an image the caller will supply before export.
pub enum TextureInput {
    Encoded(Vec<u8>),
    Pending { width: u32, height: u32 },
}

enum Image {
    Ready(Arc<RgbImage>),
    Pending((u32, u32)),
}

impl Image {
    fn prepare(path: &str, input: TextureInput) -> Result<Self, String> {
        match input {
            TextureInput::Encoded(bytes) => {
                let image = image::load_from_memory(&bytes)
                    .map_err(|e| format!("Cannot decode '{path}' as PNG or JPEG: {e}"))?;
                Ok(Self::Ready(Arc::new(image.into_rgb8())))
            }
            TextureInput::Pending { width, height } if width > 0 && height > 0 => {
                Ok(Self::Pending((width, height)))
            }
            TextureInput::Pending { .. } => Err(format!("Empty texture '{path}'")),
        }
    }

    fn dimensions(&self) -> (u32, u32) {
        match self {
            Self::Ready(image) => image.dimensions(),
            Self::Pending(size) => *size,
        }
    }

    fn pixels(&self, path: &str) -> Result<&RgbImage, String> {
        match self {
            Self::Ready(image) => Ok(image),
            Self::Pending(_) => Err(format!("Missing pixels for texture '{path}'")),
        }
    }
}

#[derive(Default)]
pub struct Textures {
    images: HashMap<String, Image>,
}

impl Textures {
    /// Read each distinct path once. The caller resolves paths relative to the source.
    pub fn load(
        inputs: impl Iterator<Item = MaterialTextures>,
        mut read: impl FnMut(&str) -> io::Result<Vec<u8>>,
    ) -> Result<Self, String> {
        Self::prepare(inputs, |path| read(path).map(TextureInput::Encoded))
    }

    /// Validate all materials, including pairs containing deferred images.
    pub fn prepare(
        inputs: impl Iterator<Item = MaterialTextures>,
        mut resolve: impl FnMut(&str) -> io::Result<TextureInput>,
    ) -> Result<Self, String> {
        let mut textures = Self::default();
        for maps in inputs {
            for path in [&maps.albedo, &maps.metallic, &maps.roughness]
                .into_iter()
                .flatten()
            {
                if !textures.images.contains_key(path) {
                    let input = resolve(path).map_err(|e| format!("Cannot read '{path}': {e}"))?;
                    textures
                        .images
                        .insert(path.clone(), Image::prepare(path, input)?);
                }
            }
            textures.validate_pair(&maps)?;
        }
        Ok(textures)
    }

    /// Fill a declared input without copying shared pixels or changing dimensions.
    pub fn supply(&mut self, path: &str, pixels: Arc<RgbImage>) -> Result<(), String> {
        let Some(slot @ Image::Pending(_)) = self.images.get_mut(path) else {
            return Err(format!("No pending texture '{path}'"));
        };
        if slot.dimensions() != pixels.dimensions() {
            return Err(format!("Unexpected dimensions for texture '{path}'"));
        }
        *slot = Image::Ready(pixels);
        Ok(())
    }

    fn validate_pair(&self, maps: &MaterialTextures) -> Result<(), String> {
        if let (Some(m_path), Some(r_path)) = (&maps.metallic, &maps.roughness) {
            let (mw, mh) = self.images[m_path].dimensions();
            let (rw, rh) = self.images[r_path].dimensions();
            if (mw, mh) != (rw, rh) {
                return Err(format!(
                    "Metallic '{m_path}' ({mw} × {mh}) and roughness '{r_path}' ({rw} × {rh}) must have the same dimensions"
                ));
            }
        }
        Ok(())
    }

    pub(crate) fn get(&self, path: &str) -> Result<&RgbImage, String> {
        self.images
            .get(path)
            .ok_or_else(|| format!("Missing texture '{path}'"))?
            .pixels(path)
    }

    pub(crate) fn scalar_maps(
        &self,
        maps: &MaterialTextures,
    ) -> Result<[Option<&RgbImage>; 2], String> {
        let lookup = |path: &str| self.get(path);
        let metal = maps.metallic.as_deref().map(lookup).transpose()?;
        let rough = maps.roughness.as_deref().map(lookup).transpose()?;
        // Library callers can export a different pairing from the validated set.
        self.validate_pair(maps)?;
        Ok([metal, rough])
    }
}
