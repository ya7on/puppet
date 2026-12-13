# Noise

[Object](object.md) → [TextureNode](texture-node.md) → **Noise**

A plain `Noise` produces solid black for every seed. Use
[WhiteNoise](white-noise.md) for a repeatable grain pattern.
Neither source adds a scene node.

```puppet
Noise base { seed: -4 }
Texture { input: base output: "black.png" }
WhiteNoise grain { seed: -4 }
Texture { input: grain output: "sample.png" }
```

Name a source when using it as an input. Any [child blocks](syntax.md#nesting)
are allowed.

## Properties

| Property | Type | Default | Defined by |
| --- | --- | --- | --- |
| [`seed`](#seed) | Int | 0 | Noise |

## seed

Use a [signed 64-bit integer](types.md#numeric-types). Changing the seed
changes the pattern produced by `WhiteNoise`. The same source and dimensions reproduce the same pixels.
