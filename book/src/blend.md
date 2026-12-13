# Blend

[Object](object.md) → [TextureNode](texture-node.md) → **Blend**

A plain `Blend` returns its first input, `a`. Both inputs are required
and checked for cycles. To combine their pixels, use [Mix](mix.md).
A blend adds no scene node.

```puppet
WhiteNoise grain { scale: 8 }
TextureNode black {}
Blend selected { a: grain b: black }
Texture { input: selected output: "grain.png" }
```

The PNG contains the grain pattern unchanged. Give the blend a [name](names.md) to use its result. Any
[child blocks](syntax.md#nesting) are allowed.

## Properties

| Property | Type | Default | Defined by |
| --- | --- | --- | --- |
| [`a`](#a) | `Ref<TextureNode>` | Required | Blend |
| [`b`](#b) | `Ref<TextureNode>` | Required | Blend |

## a

Name the first [image source](texture-node.md). Both inputs may refer to
blocks declared later in the file.

## b

Name the second source. Both inputs can share a source. Direct and
indirect cycles give [P005](errors.md#p005), even in unused blends.
