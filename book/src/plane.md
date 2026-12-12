# Plane

**Concrete class** · Extends [`Primitive`](primitive.md)

A `Plane` is a one-sided rectangle with no thickness. Use it for a floor,
a wall or a ceiling. Use a [box](box.md) if you need solid edges.

See the [UV layout](uv.md#plane-and-box) for placing an image on this shape.

## Properties

| Property | Type | Meaning (lengths in meters) | Default | Defined by |
| --- | --- | --- | --- | --- |
| `width` | [Float](types.md) | Positive length along X | Required | `Plane` |
| `depth` | [Float](types.md) | Positive length along Z | Required | `Plane` |
{{#include spatial-properties.md}}
| `material` | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#properties) | [`Primitive`](primitive.md#properties) |

Write `Plane` at the top level with an optional [name](syntax.md#names).
It cannot contain child blocks. Both lengths must remain positive
[when halved](types.md#bounds-and-precision).

## Facing direction

The rectangle is centered at the local origin in the XZ plane. Its front
faces +Y. A viewer that culls back faces hides it from below.
Use `rotation_x: 180` to face down for a ceiling. Scaling along local Y
has no visible effect.

## A floor and a wall

```puppet
{{#include ../../examples/plane.puppet}}
```

The floor extends from −2 to +2 m along Z. Rotating the wall 90 degrees
around X turns its front toward +Z and makes its depth the vertical span.
Its center is 1.5 m above the floor, so its bottom edge meets the floor
at Z = −2 m.

```sh
cargo run -- bake examples/plane.puppet -o output/plane.glb
```
