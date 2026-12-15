# Cylinder

[Object](object.md) → [Spatial](spatial.md) → **Cylinder**

A solid shape with independently sized ends along local Y.
Set one radius to zero to make a cone.

```puppet
Cylinder pillar { radius_top: 0.5 radius_bottom: 0.5 height: 2 }

Model { input: pillar output: "cylinder.glb" }
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| <a id="radius_top"></a>[`radius_top`](properties.md#radius_top) | [Float](types.md#numeric-types) | Nonnegative radius at +Y in meters | Required | `Cylinder` |
| <a id="radius_bottom"></a>[`radius_bottom`](properties.md#radius_bottom) | [Float](types.md#numeric-types) | Nonnegative radius at −Y in meters | Required | `Cylinder` |
| <a id="height"></a>[`height`](properties.md#height) | [Float](types.md#numeric-types) | Positive distance between ends in meters | Required | `Cylinder` |
| <a id="segments"></a>[`segments`](properties.md#segments) | [Int](types.md#numeric-types) | Number of sides, 3 to 256 inclusive | `32` | `Cylinder` |
| <a id="smooth_faces"></a>[`smooth_faces`](properties.md#smooth_faces) | [Bool](types.md#booleans) | Smooth the sides and keep the caps flat | `true` | `Cylinder` |
| <a id="material"></a>[`material`](properties.md#material) | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#default-material) | `Cylinder` |

**At least one radius must be positive.** Two zero radii produce [P005](errors.md#p005).

{{#include inherited.md}}

## Radii and end caps {#shape}

Each radius measures the distance from the local Y axis to a **corner**
of the end polygon. The [corners](coordinates.md#round-shapes) start
at the back (local −Z) and advance toward the left (−X). A radius of
zero replaces that end with a point. Every nonzero end is closed.
For rounded ends, use a [Capsule](capsule.md).
The [UV layout](uv.md#cylinder) reserves separate areas for the sides and the two ends.

| Shape | `radius_top` (m) | `radius_bottom` (m) | `segments` |
| --- | ---: | ---: | ---: |
| Straight column | 1 | 1 | 32 |
| Tapered column | 0.5 | 1 | 32 |
| Cone pointing up | 0 | 1 | 32 |
| Cone pointing down | 1 | 0 | 32 |
| Hexagonal prism | 1 | 1 | 6 |
| Square pyramid | 0 | 1 | 4 |

By default the sides look smooth, even on a cone. The rims stay sharp
where the sides meet the flat caps. Set `smooth_faces: false` for the
hexagonal prism or square pyramid to show the edges between sides.

For the square pyramid, opposite corners are 2 m apart. The base has
sides of approximately 1.414 m. Set `rotation_y: 45` to align those sides
with the world X and Z axes.

Increasing [`segments`](properties.md#segments) rounds the outline.
Write an integer such as `8`. A decimal
such as `8.0` produces [P005](errors.md#p005).

At the [Float precision limit](types.md#bounds-and-precision), the height
must stay positive when halved. If rounding merges adjacent corners,
increase the affected radius or reduce `segments`.

## A tower with a pointed roof {#example}

The center lies halfway between the ends, even for a cone. With the
default [rotation and scale](transforms.md), the bottom is at
`position_y − height / 2` and the top is at `position_y + height / 2`.

```puppet
{{#include ../../examples/cylinder.puppet}}
```

The roof has eight flat sides above the smooth tower. It starts at Y = 2.6 m, level with the tower's top. Its tip reaches
Y = 3.6 m. Each part occupies a separate GLB node.

```sh
cargo run -- bake examples/cylinder.puppet
```
