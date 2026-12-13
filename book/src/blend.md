# Blend

[Object](object.md) → [TextureNode](texture-node.md) → **Blend**

This abstract class defines two required image inputs. A direct `Blend`
block gives [P003](errors.md#p003). A blend contributes pixels to a
[Texture](texture.md) and adds no scene node.

```puppet
WhiteNoise large { scale: 8 }
WhiteNoise small { scale: 128 }
Mix combined { a: large b: small }
Texture { input: combined output: "combined.png" }
```

Give the blend a [name](names.md) to use its result. Any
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
