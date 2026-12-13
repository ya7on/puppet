# Noise

[Object](object.md) → [TextureNode](texture-node.md) → **Noise**

This abstract class supplies a seed for repeatable patterns. It adds
no scene node. A direct `Noise` block gives [P003](errors.md#p003).

```puppet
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
changes the pattern. The same source and dimensions reproduce the same pixels.
