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
  have no samples. The grid starts at the upper left. The rasterizer stores
  centers and dimensions in half-pixel units with `glam::U64Vec2` so the
  multiplication and integer division stay exact at the maximum scale.
- `rand_philox::splitmix64` applies the SplitMix64 finalizer. Puppet adds
  the wrapping increment once to the seed before mixing it. Each cell
  mixes that key XOR the packed coordinates without another increment. The
  upper 24 bits give an intensity in [0, 1] shared by all three channels.
  Rendering rounds each channel to its nearest byte without gamma correction.

## Combining sources

`Node::Black` produces `[0, 0, 0]` at every pixel. A `Node::Mix` with factor
zero passes through its first input and still validates its second input.

`Graph::new` accepts nodes in declaration order. Inputs are zero-based
indices and may point forward. The constructor returns a shared graph
or a `GraphError` for an invalid factor, missing input or cycle. For
an input error, the index and `Input::A` or `Input::B` identify the edge.

```rust
use puppet_texture::{Graph, Node, Size, WhiteNoise};

let graph = Graph::new(vec![
    Node::Mix { a: 1, b: 2, factor: 0.25 },
    Node::WhiteNoise(WhiteNoise::new(0, 16).unwrap()),
    Node::WhiteNoise(WhiteNoise::new(1, 256).unwrap()),
]).unwrap();
let source = graph.source(0).unwrap();
let image = source.render(Size::new(512, 512).unwrap());
```

`source` returns `None` for an unknown root. Each source stores a shared
graph handle and a root index. An iterative traversal checks all nodes
and orders inputs before consumers. Rendering selects the contributing
subset once per output and reuses one floating point RGB slot per node
across pixels. A zero-weight input is skipped unless another node needs it.
A shared input runs once per pixel. `glam::Vec3::lerp` mixes all three channels
before the rasterizer rounds the final RGB sample to bytes. Each channel uses
`a * (1 - factor) + b * factor` with a finite factor from 0 through 1.

## Output

`render` returns an `image::RgbImage`. Call `write_png` with a borrowed
raster and any `std::io::Write`. The encoder uses only samples inside the
image dimensions, ignoring any trailing bytes in the backing buffer.
It returns `EncodingError` on failure,
including `EncodingError::IoError` for a failed write or flush. The caller
handles partial streams. Compare decoded pixels for reproducibility.
Compressed bytes may change with the encoder version.
