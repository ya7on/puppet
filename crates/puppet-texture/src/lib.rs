//! Deterministic CPU textures with a single RGB8 conversion at output.

mod graph;
pub use graph::{Graph, GraphError, Input, Node, Source};

use std::io::Write;

use image::Rgb;
pub use image::RgbImage;
pub use png::EncodingError;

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

    fn rasterize(self, mut sample: impl FnMut(Pixel) -> [f32; 3]) -> RgbImage {
        RgbImage::from_fn(self.width, self.height, |x, y| {
            let rgb = sample(Pixel { x, y, size: self });
            Rgb(rgb.map(|channel| (channel * 255.0).round() as u8))
        })
    }
}

#[derive(Clone, Copy)]
struct Pixel {
    x: u32,
    y: u32,
    size: Size,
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
            key: scramble((seed as u64).wrapping_add(0x9e37_79b9_7f4a_7c15)),
            scale: scale as u32,
        })
    }

    pub fn render(self, size: Size) -> RgbImage {
        size.rasterize(|pixel| self.sample(pixel))
    }

    fn sample(self, pixel: Pixel) -> [f32; 3] {
        // floor((index + 0.5) * scale / length), exact even at cell boundaries.
        let cell = |index: u32, length: u32| {
            u64::from(2 * index + 1) * u64::from(self.scale) / u64::from(2 * length)
        };
        let x = cell(pixel.x, pixel.size.width);
        let y = cell(pixel.y, pixel.size.height);
        let bits = scramble(self.key ^ (x << 32 | y)) >> 40;
        [bits as f32 / 16_777_215.0; 3]
    }
}

// SplitMix64 finalizer. Wrapping operations make the mapping build-independent.
fn scramble(mut n: u64) -> u64 {
    n = (n ^ (n >> 30)).wrapping_mul(0xbf58_476d_1ce4_e5b9);
    n = (n ^ (n >> 27)).wrapping_mul(0x94d0_49bb_1331_11eb);
    n ^ (n >> 31)
}

/// Encode opaque RGB pixels without taking ownership of the raster.
pub fn write_png(image: &RgbImage, output: impl Write) -> Result<(), EncodingError> {
    let mut encoder = png::Encoder::new(output, image.width(), image.height());
    encoder.set_color(png::ColorType::Rgb);
    let mut writer = encoder.write_header()?;
    writer.write_image_data(image.as_raw())?;
    writer.finish()
}
