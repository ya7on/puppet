# Resource

[Object](object.md) → **Resource**

An abstract class defines properties that concrete classes inherit.
Writing a `Resource` block directly gives [P003](errors.md#p003).
Declare a concrete resource such as [Model](model.md) or [Texture](texture.md) to save a file.
The resource itself creates no scene node. Its name is optional and
its [child blocks](syntax.md#nesting) follow the normal nesting rules.

```puppet
Sphere ornament { radius: 0.1 }
Model { input: ornament output: "parts/ornament.glb" }
```

## Properties

| Property | Type | Default | Defined by |
| --- | --- | --- | --- |
| [`output`](#output) | [String](types.md#strings) | Required | Resource |

## output

Quote a nonempty filename relative to the directory containing the
`.puppet` file. [Bake](bake.md) creates missing directories.
Choose a separate output for each declaration. An absolute, empty or
repeated path gives [P005](errors.md#p005). Two different paths resolving
to the same destination or a protected input give [P006](errors.md#p006).
