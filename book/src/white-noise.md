# WhiteNoise

[Object](object.md) → [TextureNode](texture-node.md) → [Noise](noise.md) → **WhiteNoise**

Generate a grid of gray values for grain or speckles. This source
creates no scene node. Export the same pattern at two resolutions
by naming the source once.

```puppet
WhiteNoise grain { seed: 12 scale: 64 }
Texture { input: grain width: 128 height: 128 output: "small.png" }
Texture { input: grain output: "large.png" }
```

Any [child blocks](syntax.md#nesting) are allowed.

## Properties

| Property | Type | Default | Defined by |
| --- | --- | --- | --- |
| [`seed`](noise.md#seed) | Int | 0 | [Noise](noise.md) |
| [`scale`](#scale) | Int | 256 | WhiteNoise |

## scale

Use an integer from 1 through 4294967295 cells per axis. Invalid values
give [P005](errors.md#p005). Each pixel takes the value of the cell at
its center. With `scale: 64` each cell covers 2 × 2 pixels in the small
image and 8 × 8 pixels in the large one. With `scale: 1` the whole image
has one color. If there are more cells than pixels, some cells are skipped.
