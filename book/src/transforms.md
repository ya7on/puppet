# Transforms

Every shape has its own **local axes** for dimensions, scale and rotation.
All shapes share the same **world axes** for position. Puppet scales a shape,
rotates it about its local origin, then places that origin in the world.

## Local and world axes

The [world axes](coordinates.md) give every shape a common frame of
reference. Lengths and coordinates use meters. Each shape starts at the
origin with its local axes aligned to the world axes.

The [`Box`](box.md) dimensions `width`, `height` and `depth` follow local X,
Y and Z respectively. If you turn a tall box on its side, increasing
`height` makes it longer horizontally. Increasing `position_y` still
moves the center upward.

## Transform order

The order of properties inside a block has no effect on the result.
Each omitted axis takes its own default.

| Step | [Spatial properties](spatial.md#properties) | Effect | Default per axis |
| --- | --- | --- | --- |
| 1. Scale | [`scale_x`, `scale_y`, `scale_z`](spatial.md#scale) | Multiply lengths along local axes | `1` |
| 2. Rotate | [`rotation_x`, `rotation_y`, `rotation_z`](spatial.md#rotation) | Turn about the local origin in degrees | `0` |
| 3. Translate | [`position_x`, `position_y`, `position_z`](spatial.md#position) | Place the local origin in world coordinates | `0` |

## Rotation order

Positive angles follow the right-hand rule. Point your right thumb along
the positive axis. Your fingers curl in the direction of a positive turn.

| Single turn | Direction before → after |
| --- | --- |
| `rotation_x: 90` | +Y → +Z |
| `rotation_y: 90` | +Z → +X |
| `rotation_z: 90` | +X → +Y |

When several angles are set, Puppet turns around **local Y, then the
rotated X, then the rotated Z**. This is called intrinsic YXZ rotation.
Each turn carries the other local axes with it.

This [wall](plane.md) faces +X. The first turn aligns the plane's local +Z
with world +X. The next turn tips the front of the plane toward that direction.

```puppet
Plane wall { width: 4 depth: 2 rotation_y: 90 rotation_x: 90 position_y: 1 }
```

## Beam example

A vertical 2 m post becomes a horizontal 3 m beam resting on the ground.

```puppet
{{#include ../../examples/beam.puppet}}
```

![Front view. The beam grows to 3 m, rotates clockwise about its center, then rises 0.1 m until its bottom meets Y = 0.](beam.svg)

The scale stretches local Y to 2 × 1.5 = 3 m. The −90° turn about Z sends
local +Y to world +X, so the beam spans X = −1.5 to +1.5 m. Its original
width of 0.2 m now runs vertically. Placing the center at Y = 0.1 m puts
the bottom at Y = 0 and the top at Y = 0.2 m.

## Placing a shape on a surface

For a shape that extends equally above and below its center, use half its
**final vertical span**. For an upright box this span is `height × scale_y`.
For the rotated beam above it is `width × scale_x`.

```text
center Y = surface Y + vertical span / 2
```

Calculate the number before setting `position_y`. See
[Stack boxes into a tower](tower.md) for a worked example.
