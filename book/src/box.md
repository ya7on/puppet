# Box

**Concrete class** · Extends [`Primitive`](primitive.md)

A `Box` is a solid rectangular shape with edges parallel to the coordinate
axes. Use one block per part. For a cube, give all three axes the same size.

## Properties

| Property | Value in meters | Default | Defined by |
| --- | --- | --- | --- |
| [`size`](#size) | `[width, height, depth]` | Required | `Box` |
| [`position`](#position) | `[x, y, z]` | `[0, 0, 0]` | [`Spatial`](spatial.md#position) |

Write each `Box` at the top level. The optional [name](syntax.md#names)
goes between `Box` and `{`. Boxes cannot contain child blocks.

## Example

```puppet
Box shelf {
    size: [1.2, 0.04, 0.3]
    position: [0, 1.4, -0.15]
}
```

## size

Supply [three positive numbers](syntax.md#numbers-and-vectors). Each gives
the full length along one axis. X controls width, Y controls height and Z
controls depth. The shelf above is 1.2 m wide, 4 cm
thick and 30 cm deep. Doubling its thickness adds 2 cm above and 2 cm below
its center.

## position

The [position inherited from `Spatial`](spatial.md#position) locates the
**center** of the box. Y points up. Negative, zero and positive coordinates
are allowed. For each axis, subtract half the size to find one face
and add half to find the opposite face.

| Shelf axis | Center | Half of size | Extent in meters |
| --- | ---: | ---: | --- |
| X | 0 | 0.6 | −0.6 to 0.6 |
| Y | 1.4 | 0.02 | 1.38 to 1.42 |
| Z | −0.15 | 0.15 | −0.3 to 0 |

To place another part on this shelf, use 1.42 m as the surface height in
[the stacking formula](tower.md).

## Limits and export

Puppet stores coordinates as 32-bit floating-point numbers. They must be
finite, and nonzero values must survive conversion without rounding to zero.
If even a very long decimal fraction rounds to zero, Puppet reports [`P005`](errors.md#p005).
You can write an exact zero as `0`, `0.0` or `-0.0` in a position.
Each dimension must still be positive when halved.

Each box becomes a separate top-level node in the GLB file, in source order.
It keeps its name, if supplied, and its position. Overlapping boxes stay
separate. Puppet has no rotation, material, texture or grouping properties.
