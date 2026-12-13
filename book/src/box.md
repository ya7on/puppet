# Box

[Object](object.md) → [Spatial](spatial.md) → **Box**

A solid rectangular shape centered on its local origin. Equal dimensions form a cube.

```puppet
Box cube { width: 1 height: 1 depth: 1 }

Model { input: cube output: "box.glb" }
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| <a id="width"></a>[`width`](properties.md#width) | [Float](types.md#numeric-types) | Positive length along local X in meters | Required | `Box` |
| <a id="height"></a>[`height`](properties.md#height) | [Float](types.md#numeric-types) | Positive length along local Y in meters | Required | `Box` |
| <a id="depth"></a>[`depth`](properties.md#depth) | [Float](types.md#numeric-types) | Positive length along local Z in meters | Required | `Box` |
| <a id="material"></a>[`material`](properties.md#material) | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#default-material) | `Box` |

{{#include inherited.md}}

## Dimensions

Each dimension extends equally on both sides of the center. Doubling the
height of a shelf from 4 cm to 8 cm adds 2 cm above its center and 2 cm below.
To keep the top in place, lower the center by 2 cm.

All three lengths must remain positive [when halved](types.md#bounds-and-precision).
A zero length produces [P005](errors.md#p005). For a surface without thickness,
use a [Plane](plane.md).

## A shelf {#example}

```puppet
Box shelf {
    width: 1.2
    height: 0.04
    depth: 0.3
    position_y: 1.4
    position_z: -0.15
}

Model { input: shelf output: "box.glb" }
```

## Center and faces

With the default [rotation and scale](transforms.md), subtract half the
length from the center coordinate to locate one face. Add half the length
to locate the opposite face.

| Shelf axis | Center (m) | Half length (m) | Extent (m) |
| --- | ---: | ---: | --- |
| X | 0 | 0.6 | −0.6 to 0.6 |
| Y | 1.4 | 0.02 | 1.38 to 1.42 |
| Z | −0.15 | 0.15 | −0.3 to 0 |

To [stack another part](tower.md) on the shelf, use 1.42 m as the surface height.

## Export

Each box becomes a separate GLB node in source order. It keeps its name
and transform. Overlapping boxes stay separate. An assigned
[material](material.md) covers all six faces.
The [UV layout](uv.md#plane-and-box) gives each face one cell in a 3 × 2 grid.
