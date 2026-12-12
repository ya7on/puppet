# Box

**Concrete class** · Extends [`Primitive`](primitive.md)

A `Box` is a solid rectangular shape with edges parallel to the coordinate
axes. Use one block per part. For a cube, set all three dimensions equal.

## Properties

| Property | Type | Meaning (lengths in meters) | Default | Defined by |
| --- | --- | --- | --- | --- |
| [`width`](#dimensions) | [Float](types.md) | Positive length along X | Required | `Box` |
| [`height`](#dimensions) | [Float](types.md) | Positive length along Y | Required | `Box` |
| [`depth`](#dimensions) | [Float](types.md) | Positive length along Z | Required | `Box` |
| `x` | [Float](types.md) | Center along X | `0` | [`Spatial`](spatial.md#properties) |
| `y` | [Float](types.md) | Center along Y (up) | `0` | [`Spatial`](spatial.md#properties) |
| `z` | [Float](types.md) | Center along Z | `0` | [`Spatial`](spatial.md#properties) |
| `material` | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | None | [`Primitive`](primitive.md#properties) |

Write each `Box` at the top level. The optional [name](syntax.md#names)
goes between `Box` and `{`. Boxes cannot contain child blocks.

## Example

```puppet
Box shelf {
    width: 1.2
    height: 0.04
    depth: 0.3
    y: 1.4
    z: -0.15
}
```

## Dimensions

Set `width`, `height` and `depth` once each, in any order. Each takes one
[positive number](types.md#bounds-and-precision) giving the full length
along its axis in meters. Half that length must still be positive after
rounding.

The shelf above is 1.2 m wide, 4 cm thick and 30 cm deep. Changing
`height` to `0.08` adds 2 cm above and 2 cm below its center.

## Center and faces

The [coordinates inherited from `Spatial`](spatial.md#properties) locate
the **center** of the box. Y points up. Negative, zero and positive coordinates
are allowed. For each axis, subtract half the length to find one face
and add half to find the opposite face.

| Shelf axis | Center | Half length | Extent in meters |
| --- | ---: | ---: | --- |
| X | 0 | 0.6 | −0.6 to 0.6 |
| Y | 1.4 | 0.02 | 1.38 to 1.42 |
| Z | −0.15 | 0.15 | −0.3 to 0 |

To place another part on this shelf, use 1.42 m as the surface height in
[the stacking formula](tower.md).

## Export

Each box becomes a separate top-level node in the GLB file, in source order.
It keeps its name, if supplied, and its position. Overlapping boxes stay
separate. The optional material covers all six faces.
