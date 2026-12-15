# Sphere

[Object](object.md) → [Spatial](spatial.md) → **Sphere**

A round shape with a smooth surface by default. Its radius sets the distance
from the center to each vertex before scaling.

```puppet
Sphere ball { radius: 0.25 }

Model { input: ball output: "sphere.glb" }
```

Optional [name](names.md) · Any [child blocks](syntax.md#nesting)

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
| <a id="radius"></a>[`radius`](properties.md#radius) | [Float](types.md#numeric-types) | Positive radius in meters | Required | `Sphere` |
| <a id="segments"></a>[`segments`](properties.md#segments) | [Int](types.md#numeric-types) | Divisions around the equator, 3 to 256 inclusive | `32` | `Sphere` |
| <a id="smooth_faces"></a>[`smooth_faces`](properties.md#smooth_faces) | [Bool](types.md#booleans) | Smooth the surface across triangle edges | `true` | `Sphere` |
| <a id="material"></a>[`material`](properties.md#material) | [`Ref<Material>`](types.md#references) | Name of a [material](material.md) | Shared [default material](material.md#default-material) | `Sphere` |

{{#include inherited.md}}

## Segments and shading {#shape}

The poles lie on the local Y axis. Each horizontal [ring](coordinates.md#round-shapes)
starts at the back (local −Z) and advances toward the left (−X).
The [UV seam](uv.md#sphere-and-capsule) runs down the back.

[`segments`](properties.md#segments) controls both the outline around
the equator and the detail from the equator to each pole. Divide the segment count by four and round up
to get the number of bands per hemisphere.

| `segments` | Bands per hemisphere | Triangles |
| ---: | ---: | ---: |
| 4 | 1 | 8 |
| 16 | 4 | 224 |
| 32 | 8 | 960 |

Smooth shading softens the lighting across triangle edges. Set
`smooth_faces: false` to see each face, as in the octahedron below.
The outline still follows the triangles. At very small radii, rounding can merge
rings or sectors. If this produces [P005](errors.md#p005), increase
the radius or reduce `segments`.

## Placing a ball on the ground {#example}

With default [rotation and scale](transforms.md), the sphere extends from
`position_y − radius` to `position_y + radius`. This ball rests on the
ground and reaches Y = 0.5 m.

```puppet
Sphere ball { radius: 0.25 position_y: 0.25 segments: 16 }

Model { input: ball output: "sphere.glb" }
```

Set `scale_x: 2` to stretch the ball to twice its width. For a straight
middle with rounded ends, use a [Capsule](capsule.md).

### Ground contact after rotation

Rotating a coarse mesh can lift its lowest vertex off the ground.
With four segments the mesh is an octahedron. A 45° turn around Z
leaves its lowest vertices about 0.293 m above the ground in this example.

```puppet
Sphere tilted { radius: 1 segments: 4 smooth_faces: false position_y: 1 rotation_z: 45 }

Model { input: tilted output: "sphere.glb" }
```

Set `position_y: 0.707107` to bring those vertices back to ground level
within a micrometer.
