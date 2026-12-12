# Box

**Concrete class** · Extends [`Primitive`](primitive.md)

A `Box` is a solid rectangular shape with edges parallel to the coordinate
axes. Use one block per part. For a cube, set all three dimensions equal.

## Properties

| Property | Value in meters | Default | Defined by |
| --- | --- | --- | --- |
| [`width`](#dimensions) | Positive length along X | Required | `Box` |
| [`height`](#dimensions) | Positive length along Y | Required | `Box` |
| [`depth`](#dimensions) | Positive length along Z | Required | `Box` |
| [`position`](#position) | `[x, y, z]` | `[0, 0, 0]` | [`Spatial`](spatial.md#position) |

Write each `Box` at the top level. The optional [name](syntax.md#names)
goes between `Box` and `{`. Boxes cannot contain child blocks.

## Example

```puppet
Box shelf {
    width: 1.2
    height: 0.04
    depth: 0.3
    position: [0, 1.4, -0.15]
}
```

## Dimensions

Set `width`, `height` and `depth` once each, in any order. Each takes one
[positive number](syntax.md#numbers-and-vectors) giving the full length
along its axis in meters.

The shelf above is 1.2 m wide, 4 cm thick and 30 cm deep. Changing
`height` to `0.08` adds 2 cm above and 2 cm below its center.

## position

The [position inherited from `Spatial`](spatial.md#position) locates the
**center** of the box. Y points up. Negative, zero and positive coordinates
are allowed. For each axis, subtract half the length to find one face
and add half to find the opposite face.

| Shelf axis | Center | Half length | Extent in meters |
| --- | ---: | ---: | --- |
| X | 0 | 0.6 | −0.6 to 0.6 |
| Y | 1.4 | 0.02 | 1.38 to 1.42 |
| Z | −0.15 | 0.15 | −0.3 to 0 |

To place another part on this shelf, use 1.42 m as the surface height in
[the stacking formula](tower.md).

## Limits and export

Puppet rounds each dimension and coordinate to the nearest 32-bit
floating-point number. The largest finite magnitude is about 3.4 × 10³⁸.
The smallest positive value is about 1.4 × 10⁻⁴⁵. Puppet reports
[`P005`](errors.md#p005) if a number overflows or a nonzero value rounds
to zero. You can write an exact zero as `0`, `0.0` or `-0.0` in a position.

Each box face sits half a dimension from the center. That half-length must
stay positive after rounding so opposite faces remain distinct. The smallest
usable stored dimension is about 2.8 × 10⁻⁴⁵ meters.

Older versions rounded numbers twice. For a dimension just below the
rounding boundary of about 2.1 × 10⁻⁴⁵ meters, that could allow a box
that now produces `P005`. If this happens, increase the dimension or
rescale the model.

Each box becomes a separate top-level node in the GLB file, in source order.
It keeps its name, if supplied, and its position. Overlapping boxes stay
separate. Puppet has no rotation, material, texture or grouping properties.
