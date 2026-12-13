# Texture

[Object](object.md) → [Resource](resource.md) → **Texture**

Write one opaque RGB8 PNG from a named image source. A texture can be
the only output in a file. It adds no geometry or scene node.

```puppet
{{#include ../../examples/grain.puppet}}
```

From the repository root, run the following commands.

```sh
cargo run -- check examples/grain.puppet
cargo run -- bake examples/grain.puppet
```

Open `examples/grain.png`. Its 128 cells along each axis are four pixels
wide and two pixels high. Increase `scale` to make the grain finer.

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Default | Defined by |
| --- | --- | --- | --- |
| [`input`](#input) | `Ref<TextureNode>` | Required | Texture |
| [`width`](#width) | Int | 512 | Texture |
| [`height`](#height) | Int | 512 | Texture |
| [`output`](resource.md#output) | String | Required | [Resource](resource.md) |

## input

Give the unquoted name of a [TextureNode](texture-node.md). It can
appear before or after the texture. A missing or incompatible target
gives [P005](errors.md#p005). Several exports can use the same input.
To use the result on a [material](material.md#generate-a-map-in-the-same-file),
set a map to the same quoted path as `output`. Both blocks can live in one file.

## width

Number of columns in pixels. Use an integer from 1 through 4096.
Out-of-range values give [P005](errors.md#p005).

## height

Number of rows in pixels. The same limits apply. Omitting both dimensions
produces a square 512 × 512 image.
