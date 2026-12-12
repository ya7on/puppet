# Capsule

**Concrete class** · Extends [`Primitive`](primitive.md)

A capsule has a straight middle and a hemisphere at each end along Y.

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| `radius` | [Float](types.md) | Positive radius in meters | Required | `Capsule` |
| `height` | [Float](types.md) | Total length along Y in meters, at least twice the radius | Required | `Capsule` |
| `segments` | [Int](types.md) | Segments around the circumference, 3 through 256 | `32` | `Capsule` |
| `x` | [Float](types.md) | Center along X in meters | `0` | [`Spatial`](spatial.md#properties) |
| `y` | [Float](types.md) | Center along Y (up) in meters | `0` | [`Spatial`](spatial.md#properties) |
| `z` | [Float](types.md) | Center along Z in meters | `0` | [`Spatial`](spatial.md#properties) |
| `material` | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | None | [`Primitive`](primitive.md#properties) |

Write `Capsule` at the top level with an optional [name](syntax.md#names).
Child blocks are forbidden.

## Shape

Measure `height` from the bottom tip to the top tip. The straight section
has length `height - 2 × radius`. When the height equals the diameter,
the mesh matches a [sphere](sphere.md) with the same radius and segment
count. A smaller height produces [P005](errors.md#p005).

Set `y` to half the height to place the bottom tip on the ground.

Increasing `segments` rounds the outline and automatically adds detail
along Y. The surface uses smooth shading.

## Example

```puppet
{{#include ../../examples/figure.puppet}}
```

The body reaches 1.4 m. The head touches its top and shares its color.

```sh
cargo run -- bake examples/figure.puppet -o output/figure.glb
```
