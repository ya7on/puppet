//! Deterministic CPU textures with a single RGB8 conversion at output.

mod graph;
pub use graph::{Graph, GraphError, Input, Node, Source};

use std::io::Write;

use glam::{U64Vec2, Vec3};
use image::Rgb;
pub use image::RgbImage;
pub use png::EncodingError;
use rand_philox::splitmix64;

/// Upper bound per side. A full RGB8 buffer uses at most 48 MiB.
pub const MAX_DIMENSION: i64 = 4096;
pub const MAX_SCALE: i64 = u32::MAX as i64;

/// A nonempty, bounded pixel grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Size {
    width: u32,
    height: u32,
}

impl Size {
    /// Both dimensions must be in 1..=MAX_DIMENSION.
    pub fn new(width: i64, height: i64) -> Option<Self> {
        let valid = 1..=MAX_DIMENSION;
        (valid.contains(&width) && valid.contains(&height)).then_some(Self {
            width: width as u32,
            height: height as u32,
        })
    }

    pub fn dimensions(self) -> (u32, u32) {
        (self.width, self.height)
    }

    fn rasterize(self, mut sample: impl FnMut(Pixel) -> Vec3) -> RgbImage {
        let extent = U64Vec2::new(self.width.into(), self.height.into()) * 2;
        RgbImage::from_fn(self.width, self.height, |x, y| {
            let center = U64Vec2::new(x.into(), y.into()) * 2 + U64Vec2::ONE;
            let rgb = sample(Pixel { center, extent });
            Rgb((rgb * 255.).round().as_u8vec3().to_array())
        })
    }
}

/// Half-pixel units keep centers exact even at cell boundaries.
#[derive(Clone, Copy)]
struct Pixel {
    center: U64Vec2,
    extent: U64Vec2,
}

/// A seeded grid of independent gray values in normalized image coordinates.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WhiteNoise {
    key: u64,
    scale: u32,
}

impl WhiteNoise {
    /// Scale counts cells along each axis and must be in 1..=MAX_SCALE.
    pub fn new(seed: i64, scale: i64) -> Option<Self> {
        (1..=MAX_SCALE).contains(&scale).then_some(Self {
            // The finalizer takes a raw word. Apply the SplitMix64 increment only to the seed.
            key: splitmix64((seed as u64).wrapping_add(0x9e37_79b9_7f4a_7c15)),
            scale: scale as u32,
        })
    }

    pub fn render(self, size: Size) -> RgbImage {
        size.rasterize(|pixel| self.sample(pixel))
    }

    fn sample(self, pixel: Pixel) -> Vec3 {
        let cell = pixel.center * u64::from(self.scale) / pixel.extent;
        let bits = splitmix64(self.key ^ (cell.x << 32 | cell.y)) >> 40;
        Vec3::splat(bits as f32 / 16_777_215.0)
    }
}

/// Encode opaque RGB pixels without taking ownership of the raster.
pub fn write_png(image: &RgbImage, output: impl Write) -> Result<(), EncodingError> {
    let mut encoder = png::Encoder::new(output, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header()?;
    // RgbImage can own extra bytes beyond the final pixel.
    let samples = image.as_flat_samples();
    writer.write_image_data(
        samples
            .image_slice()
            .expect("RgbImage covers its dimensions"),
    )?;
    writer.finish()
}
