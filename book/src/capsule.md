# Capsule

[Object](object.md) → [Spatial](spatial.md) → **Capsule**

A straight middle with a hemisphere at each end. The long axis follows local Y.
The height includes both rounded ends.

```puppet
Capsule part { radius: 0.5 height: 1.4 }

Model { input: part output: "capsule.glb" }
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| [`radius`](#radius) | [Float](types.md#numeric-types) | Positive radius of each end in meters | Required | `Capsule` |
| [`height`](#height) | [Float](types.md#numeric-types) | Tip to tip in meters, at least twice the radius | Required | `Capsule` |
| [`segments`](#segments) | [Int](types.md#numeric-types) | Divisions around each ring, 3 to 256 inclusive | `32` | `Capsule` |
| <a id="smooth_faces"></a>[`smooth_faces`](properties.md#smooth_faces) | [Bool](types.md#booleans) | Smooth the middle and both ends | `true` | `Capsule` |
| <a id="material"></a>[`material`](properties.md#material) | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#default-material) | `Capsule` |

{{#include inherited.md}}

<a id="shape"></a>

## Height and radius {#height}

<a id="radius"></a>

Subtract the diameter from the total height to find the length of the
straight section. For a radius of 0.5 m, the two ends together take up 1 m.

![Front profile of a capsule 1.4 m tall. Each end has a radius of 0.5 m, leaving 0.4 m in the middle.](capsule-profile.svg)

| `height` | Result with `radius: 0.5` |
| --- | --- |
| `0.9` | [P005](errors.md#p005) because the two ends need at least 1 m. |
| `1` | A [sphere](sphere.md) with the same radius and segment count. |
| `1.4` | A straight section 0.4 m long between the ends. |

With default [rotation and scale](transforms.md), set `position_y` to
half the height to place the bottom tip on the ground.

## Segments and shading {#segments}

Each horizontal [ring](coordinates.md#round-shapes) starts at the back
(local −Z). The ends follow the same [subdivision rule](sphere.md#shape)
as a sphere. By default, shading stays smooth across the joins.
Set `smooth_faces: false` to show facets on both ends and the middle.
The [UV layout](uv.md#sphere-and-capsule) divides the image between
the ends and the middle in proportion to their surface lengths.

At the [precision limit](types.md#bounds-and-precision), rounding can
merge rings or sectors. Increase the radius or reduce `segments`.
If the straight section is too short to represent, increase the height
or use exactly twice the radius for a sphere.

## A body and head {#example}

```puppet
{{#include ../../examples/figure.puppet}}
```

The body reaches Y = 1.4 m. The head touches its top. Both shapes share
[one material](material.md#share-a-material).

```sh
cargo run -- bake examples/figure.puppet
```
