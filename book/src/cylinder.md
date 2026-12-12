# Cylinder

**Concrete class** · Extends [`Primitive`](primitive.md)

Use a `Cylinder` for round columns, tapered supports, cones and polygonal
prisms. Choose a radius for each end and a count of flat sides.

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| [`radius_top`](#shape) | [Float](types.md) | Upper radius in meters, at least zero | Required | `Cylinder` |
| [`radius_bottom`](#shape) | [Float](types.md) | Lower radius in meters, at least zero | Required | `Cylinder` |
| `height` | [Float](types.md) | Positive length along Y in meters | Required | `Cylinder` |
| [`segments`](#shape) | [Int](types.md) | Number of sides, 3 through 256 | `32` | `Cylinder` |
| `x` | [Float](types.md) | Center along X in meters | `0` | [`Spatial`](spatial.md#properties) |
| `y` | [Float](types.md) | Center along Y (up) in meters | `0` | [`Spatial`](spatial.md#properties) |
| `z` | [Float](types.md) | Center along Z in meters | `0` | [`Spatial`](spatial.md#properties) |
| `material` | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | None | [`Primitive`](primitive.md#properties) |

Write each `Cylinder` at the top level. The optional [name](syntax.md#names)
goes between `Cylinder` and `{`. Cylinders cannot contain child blocks.

## Shape

Set both radii, even when they are equal. At least one must be positive.
A zero radius makes that end a point. Each positive radius measures the
distance from the vertical axis to a corner of the end polygon. The first
corner points along positive X.

| Shape | `radius_top` | `radius_bottom` | `segments` |
| --- | ---: | ---: | ---: |
| Straight column | 1 | 1 | 32 |
| Tapered column | 0.5 | 1 | 32 |
| Cone pointing up | 0 | 1 | 32 |
| Cone pointing down | 1 | 0 | 32 |
| Hexagonal prism | 1 | 1 | 6 |
| Square pyramid | 0 | 1 | 4 |

Write `segments` as a whole number such as `8`. A decimal like `8.0`
produces [P005](errors.md#p005). Increasing the count makes the outline
rounder. The mesh uses flat shading and every nonzero end is closed.

## Example

```puppet
{{#include ../../examples/cylinder.puppet}}
```

Build the tower with the following command.

```sh
cargo run -- bake examples/cylinder.puppet -o output/cylinder.glb
```

The center is halfway between the ends, including when one end is a
point. Subtract half the height from `y` to find the bottom and add it to
find the top. The roof starts at 2.6 m, level with the tower's top, and
its tip reaches 3.6 m. Each part becomes a separate GLB node.

At the [Float precision limit](types.md#bounds-and-precision), the height
must stay positive when halved. If rounding collapses a sector of an end
polygon, increase the radius or reduce `segments`.
