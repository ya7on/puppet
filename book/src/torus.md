# Torus

[Object](object.md) → [Spatial](spatial.md) → **Torus**

A ring with a circular tube. It lies in the XZ plane with the hole facing up.
Turn it upright with `rotation_x: 90`.

```puppet
{{#include ../../examples/torus.puppet}}
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| <a id="radius_inner"></a>[`radius_inner`](properties.md#radius_inner) | [Float](types.md#numeric-types) | Positive hole radius in meters | Required | `Torus` |
| <a id="radius_outer"></a>[`radius_outer`](properties.md#radius_outer) | [Float](types.md#numeric-types) | Outside radius in meters, larger than the hole radius | Required | `Torus` |
| [`segments`](#segments) | [Int](types.md#numeric-types) | Divisions around the hole, 3 to 256 inclusive | `32` | `Torus` |
| <a id="smooth_faces"></a>[`smooth_faces`](properties.md#smooth_faces) | [Bool](types.md#booleans) | Smooth the surface around the tube | `true` | `Torus` |
| <a id="material"></a>[`material`](properties.md#material) | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#default-material) | `Torus` |

{{#include inherited.md}}

## Measuring the ring

Measure both radii from the center of the hole. In the example, the hole
is 0.8 m across and the whole ring is 1 m across. The tube diameter is
the difference between the radii, 0.1 m. Set `position_y: 0.05` to rest
the ring on the ground.

## Segments and shading {#segments}

The tube uses half the segment count rounded up to a multiple of four.
With `segments: 16`, the mesh has 16 divisions around the hole and 8
around the tube. By default, shading stays smooth across both [UV seams](uv.md#torus).
Set `smooth_faces: false` to show facets around the ring and the tube.

If the hole is too small or the tube is too thin to retain the requested
detail, [P005](errors.md#p005) marks the radii. Try fewer segments or a
thicker tube.

```sh
cargo run -- bake examples/torus.puppet
```
