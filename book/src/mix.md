# Mix

[Object](object.md) → [TextureNode](texture-node.md) → [Blend](blend.md) → **Mix**

Mix combines two image sources at each pixel. Use its name in another
Mix or as the [input](texture.md#input) of a texture. Intermediate
results stay in memory. A Mix adds no scene node.

```puppet
{{#include ../../examples/mix.puppet}}
```

```sh
cargo run -- bake examples/mix.puppet
```

Open `examples/mix.png`. The first Mix gives the fine grain a 25% share.
The second averages that result with the fine grain, bringing its share
to 62.5%. Only the final result is rounded to bytes.

Name a Mix to reference it. Any [child blocks](syntax.md#nesting) are allowed.

## Properties

| Property | Type | Default | Defined by |
| --- | --- | --- | --- |
| [`a`](blend.md#a) | `Ref<TextureNode>` | Required | [Blend](blend.md) |
| [`b`](blend.md#b) | `Ref<TextureNode>` | Required | [Blend](blend.md) |
| [`factor`](#factor) | Float | 0.5 | Mix |

## factor

Set the share of `b` from 0 through 1. At 0 you get `a`. At 1 you get
`b`. Omit the property for equal shares. A value outside the range gives
[P005](errors.md#p005). Both references must be valid at every setting.
