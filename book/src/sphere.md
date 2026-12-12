# Sphere

**Concrete class** · Extends [`Primitive`](primitive.md)

Use a sphere for a ball, a joint or the head of a figure.

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| `radius` | [Float](types.md) | Positive radius in meters | Required | `Sphere` |
| `segments` | [Int](types.md) | Segments around the circumference, 3 through 256 | `32` | `Sphere` |
| `x` | [Float](types.md) | Center along X in meters | `0` | [`Spatial`](spatial.md#properties) |
| `y` | [Float](types.md) | Center along Y (up) in meters | `0` | [`Spatial`](spatial.md#properties) |
| `z` | [Float](types.md) | Center along Z in meters | `0` | [`Spatial`](spatial.md#properties) |
| `material` | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | None | [`Primitive`](primitive.md#properties) |

Write `Sphere` at the top level with an optional [name](syntax.md#names).
Child blocks are forbidden.

## Shape

The radius is the distance from the center to the surface. The sphere
extends from `y - radius` to `y + radius`. Set `y` equal to the radius
to rest the sphere on the ground.

Increasing `segments` rounds the outline and automatically adds detail
along Y. The surface uses smooth shading.

## Example

```puppet
Sphere ball { radius: 0.25 y: 0.25 segments: 16 }
```
