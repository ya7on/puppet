# The box block

A `box` is a solid rectangular shape with edges parallel to the coordinate
axes. Use one block per part. For a cube, give all three axes the same size.

```puppet
box shelf {
    size: [1.2, 0.04, 0.3]
    position: [0, 1.4, -0.15]
}
```

The optional [name](syntax.md#names) goes between `box` and `{`. Inside
the braces you can set two properties. Boxes cannot contain child blocks.

| Property | Components in meters | Default | Constraints |
| --- | --- | --- | --- |
| [`size`](#size) | `[width, height, depth]` | Required | All three numbers must be positive. |
| [`position`](#position) | `[x, y, z]` | `[0, 0, 0]` | Negative, zero and positive coordinates are allowed. |

## size

Each number gives the full length along one axis. X controls width, Y
controls height and Z controls depth. The shelf above is 1.2 m wide, 4 cm
thick and 30 cm deep. Doubling its thickness adds 2 cm above and 2 cm below
its center.

## position

The vector locates the **center** in the same coordinate system for every
box. Y points up. For each axis, subtract half the size to find one face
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
If even a very long decimal fraction rounds to zero, Puppet reports [`P005`](errors.md#P005).
You can write an exact zero as `0`, `0.0` or `-0.0` in a position.
Each dimension must still be positive when halved.

Each box becomes a separate top-level node in the GLB file, in source order.
It keeps its name, if supplied, and its position. Overlapping boxes stay
separate. Puppet has no rotation, material, texture or grouping properties.
