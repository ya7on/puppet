# Primitive

**Abstract class** · Extends [`Spatial`](spatial.md)

A primitive is a shape that Puppet turns into a triangle mesh when you
[bake a model](bake.md). The concrete shape defines its dimensions.

## Properties

| Property | Type | Meaning (lengths in meters) | Default | Defined by |
| --- | --- | --- | --- | --- |
| `x` | [Float](types.md) | Center along X | `0` | [`Spatial`](spatial.md#properties) |
| `y` | [Float](types.md) | Center along Y (up) | `0` | [`Spatial`](spatial.md#properties) |
| `z` | [Float](types.md) | Center along Z | `0` | [`Spatial`](spatial.md#properties) |
| `material` | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | None | [`Primitive`](primitive.md#properties) |

`Primitive` allows no child blocks. To color a shape, set `material` to the
name of a top-level [`Material`](material.md).

## Example

```puppet
Box slab { width: 3 height: 0.1 depth: 2 }
```

The [`height` property of `Box`](box.md#dimensions) makes the slab 10 cm thick.
With the default coordinates inherited from [`Spatial`](spatial.md#properties),
its top and bottom faces sit 5 cm above and below the origin.
