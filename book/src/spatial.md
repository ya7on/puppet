# Spatial

**Abstract class** · Extends [`Object`](object.md)

`Spatial` locates the center of an object using `x`, `y` and `z`. All parts
share the same origin and axes.

## Properties

| Property | Type | Meaning in meters | Default | Defined by |
| --- | --- | --- | --- | --- |
| `x` | [Float](types.md) | Center along X | `0` | `Spatial` |
| `y` | [Float](types.md) | Center along Y (up) | `0` | `Spatial` |
| `z` | [Float](types.md) | Center along Z | `0` | `Spatial` |

Each coordinate accepts negative, zero and positive values. Omitting all
three centers the object at the origin. `Spatial` allows no child blocks.

## Example

```puppet
Box post { width: 0.2 height: 2 depth: 0.2 x: -1 y: 1 }
```

The post is centered at X = −1, Y = 1 and Z = 0. Its bottom is at Y = 0
and its top is at Y = 2. To move it along Z, add `z: 0.5` inside the braces.
