use std::collections::{HashMap, hash_map::Entry};

use gltf::json::{self, Index, Texture, image::MimeType, texture::Info};
use image::{
    ImageEncoder, Rgb, RgbImage,
    codecs::png::{CompressionType, FilterType, PngEncoder},
};
use puppet_core::MaterialTextures;

use super::GltfBuilder;
use crate::Textures;

#[derive(PartialEq, Eq, Hash)]
enum Key<'a> {
    Albedo(&'a str),
    Surface(Option<&'a str>, Option<&'a str>),
}

#[derive(Default)]
pub(super) struct Cache<'a>(HashMap<Key<'a>, Index<Texture>>);

impl<'a> Cache<'a> {
    pub(super) fn encode(
        &mut self,
        builder: &mut GltfBuilder,
        textures: &Textures,
        maps: &'a MaterialTextures,
    ) -> Result<(Option<Info>, Option<Info>), String> {
        let base = maps
            .albedo
            .as_deref()
            .map(|path| self.texture(Key::Albedo(path), || builder.image(textures.get(path)?)))
            .transpose()?;
        let surface = match (maps.metallic.as_deref(), maps.roughness.as_deref()) {
            (None, None) => None,
            (m, r) => Some(self.texture(Key::Surface(m, r), || {
                let [metal, rough] = textures.scalar_maps(maps)?;
                let (width, height) = metal
                    .or(rough)
                    .expect("at least one scalar map")
                    .dimensions();
                // Grayscale samples are linear. White preserves a missing map's factor.
                let packed = RgbImage::from_fn(width, height, |x, y| {
                    let sample =
                        |map: Option<&RgbImage>| map.map_or(255, |img| img.get_pixel(x, y)[0]);
                    Rgb([255, sample(rough), sample(metal)])
                });
                builder.image(&packed)
            })?),
        };
        Ok((base, surface))
    }

    fn texture(
        &mut self,
        key: Key<'a>,
        create: impl FnOnce() -> Result<Index<Texture>, String>,
    ) -> Result<Info, String> {
        let index = match self.0.entry(key) {
            Entry::Occupied(entry) => *entry.get(),
            Entry::Vacant(entry) => *entry.insert(create()?),
        };
        Ok(Info {
            index,
            tex_coord: 0,
            extensions: None,
            extras: Default::default(),
        })
    }
}

impl GltfBuilder {
    fn image(&mut self, pixels: &RgbImage) -> Result<Index<Texture>, String> {
        let mut bytes = Vec::new();
        PngEncoder::new_with_quality(&mut bytes, CompressionType::Default, FilterType::Adaptive)
            .write_image(
                pixels,
                pixels.width(),
                pixels.height(),
                image::ExtendedColorType::Rgb8,
            )
            .map_err(|error| error.to_string())?;
        let view = self.view(None, bytes.into_iter());
        let source = self.root.push(json::Image {
            buffer_view: Some(view),
            mime_type: Some(MimeType("image/png".into())),
            uri: None,
            name: None,
            extensions: None,
            extras: Default::default(),
        });
        Ok(self.root.push(Texture {
            source,
            sampler: None,
            name: None,
            extensions: None,
            extras: Default::default(),
        }))
    }
}
