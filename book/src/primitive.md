# Primitive

**Abstract class** · Extends [`Spatial`](spatial.md) · Extended by [`Box`](box.md)

A primitive is a shape that Puppet turns into a triangle mesh when you
[bake a model](bake.md). Choose a concrete shape to specify its dimensions.
The only built-in shape is [`Box`](box.md).

## Properties

| Property | Value in meters | Default | Defined by |
| --- | --- | --- | --- |
| [`position`](spatial.md#position) | `[x, y, z]` | `[0, 0, 0]` | [`Spatial`](spatial.md) |

`Primitive` adds no properties and allows no child blocks.

## Example

```puppet
Box slab { width: 3 height: 0.1 depth: 2 }
```

The [`height` property of `Box`](box.md#dimensions) makes the slab 10 cm thick.
With the default position inherited from [`Spatial`](spatial.md#position),
its top and bottom faces sit 5 cm above and below the origin.
