# Spatial

**Abstract class** · Extends [`Object`](object.md) · Extended by [`Primitive`](primitive.md)

`Spatial` gives an object a location in the model. Set `position` on a
concrete class such as [`Box`](box.md). All objects share the same origin
and axes.

## Properties

| Property | Value in meters | Default | Defined by |
| --- | --- | --- | --- |
| [`position`](#position) | `[x, y, z]` | `[0, 0, 0]` | `Spatial` |

`Spatial` allows no child blocks.

## Example

```puppet
Box post {
    width: 0.2
    height: 2
    depth: 0.2
    position: [-1, 1, 0]
}
```

## position

Supply [three numbers](syntax.md#numbers-and-vectors) in X, Y, Z order.
Y points up. Each coordinate can be positive, negative or zero. If you
omit `position`, the object sits at the origin.

For a [`Box`](box.md#position), the position marks its center. Here the
center is at X = −1, one meter above the ground. The two-meter post
extends from Y = 0 to Y = 2.
