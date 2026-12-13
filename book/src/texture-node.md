# TextureNode

[Object](object.md) → **TextureNode**

An image source supplies values to a [Texture](texture.md#input).
A source can also feed either input of a [Mix](mix.md).
TextureNode has no properties and creates no scene node. It is abstract, so
writing a `TextureNode` block gives [P003](errors.md#p003).

```puppet
Texture { input: dots output: "dots.png" }
WhiteNoise dots {}
```

Give the source a [name](names.md) to reference it. Any
[child blocks](syntax.md#nesting) are allowed. Nesting alone makes
no connection. Only the texture writes a file.
