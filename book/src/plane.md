# Plane

[Object](object.md) → [Spatial](spatial.md) → **Plane**

A one-sided rectangle with no thickness. It lies in the local XZ plane,
centered on the origin, with its front facing +Y.

```puppet
Plane floor { width: 6 depth: 4 }

Model { input: floor output: "plane.glb" }
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| <a id="width"></a>[`width`](properties.md#width) | [Float](types.md#numeric-types) | Positive length along local X in meters | Required | `Plane` |
| <a id="depth"></a>[`depth`](properties.md#depth) | [Float](types.md#numeric-types) | Positive length along local Z in meters | Required | `Plane` |
| <a id="material"></a>[`material`](properties.md#material) | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#default-material) | `Plane` |

{{#include inherited.md}}

## Facing direction

A viewer that hides back faces shows a horizontal floor from above.
To see it from below, turn it over. These [rotations](transforms.md)
assume zero rotation around the other axes.

| Surface | `rotation_x` (degrees) | Front faces | `depth` measures |
| --- | ---: | --- | --- |
| Floor | `0` | +Y | Span along Z |
| Wall | `90` | +Z | Vertical span |
| Wall | `-90` | −Z | Vertical span |
| Ceiling | `180` | −Y | Span along Z |

A plane has no `height` property. Supplying one produces [P003](errors.md#p003).
Scaling along local Y has no visible effect, even after rotation.
A plane uses the [entire image](uv.md#plane-and-box) for each [texture](material.md#texture-files).
For thickness or visible edges, use a [Box](box.md).
Both plane dimensions must stay positive [when halved](types.md#bounds-and-precision).

## A floor and a wall

```puppet
{{#include ../../examples/plane.puppet}}
```

The floor extends from Z = −2 m to Z = 2 m. The wall faces +Z at the
floor's negative Z edge. Its depth of 3 m becomes its vertical span.
A center at Y = 1.5 m puts its bottom edge on the floor.

```sh
cargo run -- bake examples/plane.puppet
```
