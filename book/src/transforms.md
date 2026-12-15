# Transforms

Every shape and [Spatial](spatial.md) group has its own **local axes**.
Puppet applies scale, rotation and translation relative to its spatial parent.

## Local and world axes

The nearest enclosing shape or `Spatial` is the spatial parent.
`Object`, `Material`, `Track` and `Animation` have no transform, so you can group declarations
inside them without changing the coordinate system. If there is no
spatial parent, position uses the [world axes](coordinates.md).

```puppet
Spatial pivot {
    position_x: 10
    scale_x: 2
    rotation_z: 90
    Object parts {
        Sphere ball { radius: 0.5 position_x: 1 }
    }
}

Model { input: pivot output: "transforms.glb" }
```

The ball starts 1 m along the pivot's X axis. Scaling doubles that offset,
rotation turns it toward +Y and translation moves the pivot 10 m along
world X. The ball's world center is (10, 2, 0). Scaling also stretches
the ball. Changing a parent shape's dimensions alone leaves children in place.

The [`Box`](box.md) dimensions `width`, `height` and `depth` follow local X,
Y and Z respectively. If you turn a tall box on its side, increasing
`height` makes it longer horizontally. Increasing `position_y` still
moves the center along the parent Y axis.

## Transform order

The order of properties inside a block has no effect on the result.
Each omitted axis takes its own default.

| Step | [Spatial properties](spatial.md#properties) | Effect | Default per axis |
| --- | --- | --- | --- |
| 1. Scale | [`scale_x`, `scale_y`, `scale_z`](spatial.md#scale) | Multiply lengths along local axes | `1` |
| 2. Rotate | [`rotation_x`, `rotation_y`, `rotation_z`](spatial.md#rotation) | Turn about the local origin in degrees | `0` |
| 3. Translate | [`position_x`, `position_y`, `position_z`](spatial.md#position) | Place the local origin in parent coordinates | `0` |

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

Model { input: wall output: "transforms.glb" }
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

Measure both heights in the same parent coordinate system.
For a shape that extends equally above and below its center, use half its
**final vertical span**. For an upright box this span is `height × scale_y`.
For the rotated beam above it is `width × scale_x`.

```text
center Y = surface Y + vertical span / 2
```

Use [constants](constants.md) to write `position_y: surface_y + span / 2`. See
[Stack boxes into a tower](tower.md) for a worked example.
