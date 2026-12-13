# Resource

[Object](object.md) → **Resource**

A `Resource` holds an output path. Only [Model](model.md) and
[Texture](texture.md) write files. A document containing just a Resource
gives [P004](errors.md#p004).
The resource itself creates no scene node. Its name is optional and
its [child blocks](syntax.md#nesting) follow the normal nesting rules.

```puppet
Resource draft { output: "draft.glb" }
Sphere ornament { radius: 0.1 }
Model { input: ornament output: "parts/ornament.glb" }
```

This example writes only `parts/ornament.glb`. The `draft` block
neither reserves `draft.glb` nor creates a directory.

## Properties

| Property | Type | Default | Defined by |
| --- | --- | --- | --- |
| [`output`](#output) | [String](types.md#strings) | Required | Resource |

## output

Quote a nonempty filename relative to the directory containing the
`.puppet` file. [Bake](bake.md) creates missing directories.
Choose a separate output for each Model and Texture. Empty, rooted or
repeated output paths give [P005](errors.md#p005). On Windows, a drive
prefix such as `C:ornament.glb` also gives P005. Use `parts/ornament.glb`
to save the model under the source directory.

Two different paths resolving to the same destination or a protected input
give [P006](errors.md#p006).
