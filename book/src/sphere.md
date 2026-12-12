# Sphere

**Concrete class** · Extends [`Primitive`](primitive.md)

Use a sphere for a ball, a joint or the head of a figure.

See the [UV layout](uv.md#sphere-and-capsule) for placing an image on this shape.

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| `radius` | [Float](types.md) | Positive radius in meters | Required | `Sphere` |
| `segments` | [Int](types.md) | Segments around the circumference, 3 through 256 | `32` | `Sphere` |
{{#include spatial-properties.md}}
| `material` | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#properties) | [`Primitive`](primitive.md#properties) |

Write `Sphere` at the top level with an optional [name](syntax.md#names).
Child blocks are forbidden.

## Shape

The radius is the distance from the center to the surface before scaling.
With default scale, the sphere extends from `position_y - radius` to
`position_y + radius`. Set `position_y` equal to the radius to rest the sphere
on the ground. Try `scale_x: 2` to make it twice as wide.

Increasing `segments` rounds the outline and automatically adds detail
along Y. Each horizontal [ring](coordinates.md#round-shapes) starts at the
back (local −Z). The surface uses smooth shading.

## Example

```puppet
Sphere ball { radius: 0.25 position_y: 0.25 segments: 16 }
```
