# TextureNode

[Object](object.md) → **TextureNode**

An image source supplies values to a [Texture](texture.md#input).
Use a plain `TextureNode` for solid black, for example as one input
of a [Mix](mix.md). It has no properties and creates no scene node.

```puppet
TextureNode black {}
Texture { input: black output: "black.png" }
```

Give the source a [name](names.md) to reference it. Any
[child blocks](syntax.md#nesting) are allowed. Nesting alone makes
no connection. Only the texture writes a file.
