# Primitive

**Abstract class** · Extends [`Spatial`](spatial.md) · Extended by [`Box`](box.md) and [`Cylinder`](cylinder.md)

A primitive is a shape that Puppet turns into a triangle mesh when you
[bake a model](bake.md). Choose a concrete shape to specify its dimensions.
Use [`Box`](box.md) for rectangular parts or [`Cylinder`](cylinder.md) for
round, polygonal or tapered parts.

## Properties

| Property | Type | Meaning in meters | Default | Defined by |
| --- | --- | --- | --- | --- |
| `x` | [Float](types.md) | Center along X | `0` | [`Spatial`](spatial.md#properties) |
| `y` | [Float](types.md) | Center along Y (up) | `0` | [`Spatial`](spatial.md#properties) |
| `z` | [Float](types.md) | Center along Z | `0` | [`Spatial`](spatial.md#properties) |

`Primitive` adds no properties and allows no child blocks.

## Example

```puppet
Box slab { width: 3 height: 0.1 depth: 2 }
```

The [`height` property of `Box`](box.md#dimensions) makes the slab 10 cm thick.
With the default coordinates inherited from [`Spatial`](spatial.md#properties),
its top and bottom faces sit 5 cm above and below the origin.
