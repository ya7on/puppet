# Prism

[Object](object.md) → [Spatial](spatial.md) → **Prism**

A solid roof or wedge. The front and back are triangles. The ridge runs
along Z and the base lies parallel to the XZ plane.

```puppet
{{#include ../../examples/prism.puppet}}
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| <a id="width"></a>[`width`](properties.md#width) | [Float](types.md#numeric-types) | Positive base width along X in meters | Required | `Prism` |
| <a id="height"></a>[`height`](properties.md#height) | [Float](types.md#numeric-types) | Positive rise along Y in meters | Required | `Prism` |
| <a id="depth"></a>[`depth`](properties.md#depth) | [Float](types.md#numeric-types) | Positive ridge length along Z in meters | Required | `Prism` |
| [`left_to_right`](#left_to_right) | [Float](types.md#numeric-types) | Fraction of the width from the left edge, 0 to 1 inclusive | `0.5` | `Prism` |
| <a id="material"></a>[`material`](properties.md#material) | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#default-material) | `Prism` |

{{#include inherited.md}}

## Moving the ridge {#left_to_right}

Look from the front (+Z). On the 2 m wide roof above, the base runs
from X = −1 to X = 1. Moving the ridge leaves the base in place.

| `left_to_right` | Ridge X (m) | Result |
| --- | ---: | --- |
| `0` | −1 | Vertical left wall |
| `0.25` | −0.5 | Shorter left slope |
| `0.5` or omitted | 0 | Equal slopes |
| `1` | 1 | Vertical right wall |

A fraction outside this range gives [P005](errors.md#p005).
All lengths must stay positive [when halved](types.md#bounds-and-precision).

## Placing a roof

The local origin is the center of the bounding box. To put a 1 m high
roof on a 2 m high wall, place the roof center at Y = 2.5 m.

```puppet
Spatial assembly {
    Box wall { width: 2 height: 2 depth: 3 position_y: 1 }
    Prism roof {
        width: 2
        height: 1
        depth: 3
        position_y: 2.5
        left_to_right: 0.25
    }
}

Model { input: assembly output: "prism.glb" }
```

The five flat faces use separate [UV regions](uv.md#prism). To bake
the centered roof on its own, run

```sh
cargo run -- bake examples/prism.puppet
```
