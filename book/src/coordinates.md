# Coordinates and orientation

Imagine looking straight at a model from the front. Puppet uses a right-handed
coordinate system with distances in meters.

| Axis | Positive | Negative |
| --- | --- | --- |
| X | Right | Left |
| Y | Up | Down |
| Z | Front, toward you | Back, away from you |

Each shape starts at its own local origin. A [box](box.md) has its front
face on +Z. A [plane](plane.md) lies flat with its visible side facing +Y.
Set `rotation_x: 90` to turn it into a wall facing +Z. The local axes turn
with the shape. [Position](spatial.md#position) uses the parent axes, or world axes at the root. See
[transform order](transforms.md#transform-order) for how the two systems interact.

## Round shapes

On a [cylinder](cylinder.md), [sphere](sphere.md), [capsule](capsule.md) or [torus](torus.md),
each horizontal ring starts at the back and advances toward the left.
With four segments the corners lie on −Z, −X, +Z and +X, in that order.

![Top view of rings starting at −Z and turning left toward −X. The triangle has a flat edge facing front (+Z), while the square has a corner there.](rings.svg)

A [Prism](prism.md) has triangular ends facing front and back.
For a triangular base on the ground, use a cylinder with three segments.

```puppet
Cylinder prism {
    radius_top: 1
    radius_bottom: 1
    height: 2
    segments: 3
}

Model { input: prism output: "coordinates.glb" }
```

Viewed from above, the back corner lies at Z = −1 and the opposite edge
runs parallel to X at Z = 0.5. Set `rotation_y: 180` to point the corner
toward the front.
