# puppet-texture

This library renders deterministic CPU textures and encodes opaque RGB8 PNGs.
It is independent of the parser, scene tree, filesystem and glTF encoder.

```rust
use puppet_texture::{Size, WhiteNoise, write_png};

let size = Size::new(512, 256).unwrap();
let grain = WhiteNoise::new(-7, 128).unwrap();
let pixels = grain.render(size);
let mut bytes = Vec::new();
write_png(&pixels, &mut bytes).unwrap();
assert_eq!(pixels.dimensions(), size.dimensions());
```

## Sampling

- `Size::new(width, height)` accepts integers from 1 through
  `MAX_DIMENSION` (4096) per side. A single RGB8 raster uses up to 48 MiB.
- `WhiteNoise::new(seed, scale)` accepts any signed 64-bit seed and a cell
  count from 1 through `MAX_SCALE` (4294967295). Both constructors return
  `None` for out-of-range inputs.
- Scale counts cells along each axis. On a rectangular image the cells
  can be rectangular. The cell at a pixel center is
  `floor((index + 0.5) * scale / length)`. At high scales some cells
  have no samples. The grid starts at the upper left.
- The SplitMix64 finalizer scrambles the seeded cell coordinates. The
  upper 24 bits give an intensity in [0, 1] shared by all three channels.
  Rendering rounds each channel to its nearest byte without gamma correction.

## Output

`render` returns an `image::RgbImage`. Call `write_png` with a borrowed
raster and any `std::io::Write`. It returns `EncodingError` on failure,
including `EncodingError::IoError` for a failed write or flush. The caller
handles partial streams. Compare decoded pixels for reproducibility.
Compressed bytes may change with the encoder version.
