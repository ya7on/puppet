# Model

[Object](object.md) → [Resource](resource.md) → **Model**

Each `Model` writes one binary glTF file. This example exports the whole
stand and also saves the ball separately. The stand sits two meters to
the right. The ball alone keeps its local height and starts at X = 0.

```puppet
Spatial stand {
    position_x: 2
    Box base { width: 1 height: 0.2 depth: 1 }
    Sphere ball { radius: 0.3 position_y: 0.4 }
}
Model complete { input: stand output: "stand.glb" }
Model { input: ball output: "parts/ball.glb" }
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Default | Defined by |
| --- | --- | --- | --- |
| [`input`](#input) | `Ref<Spatial>` | Required | Model |
| [`animations`](#animations) | `Array<Ref<Animation>>` | None | Model |
| [`output`](resource.md#output) | [String](types.md#strings) | Required | [Resource](resource.md) |

## input

Use the unquoted name of a shape or [Spatial](spatial.md) group.
Puppet exports the selected node and its spatial descendants. Keep at
least one shape in the selection to avoid [P005](errors.md#p005).
Materials may be declared anywhere. Nesting a shape in a model never
selects it automatically. The model adds no node to the scene.

## animations

List [animation](animation.md) names in the desired GLB order.
Omit the property or use `[]` for a static model. Only listed clips
are exported. A repeated name or any track targeting a node outside
the selected branch gives [P005](errors.md#p005).

```puppet
Sphere bead { radius: 0.2 }
Track lift { target: bead parameter: "position_y" keys: [[0, 0.2], [1, 1]] }
Animation rise { tracks: [lift] }
Model { input: bead animations: [rise] output: "bead.glb" }
```
