# Spatial

[Object](object.md) → **Spatial**

Use a `Spatial` block as a pivot for [child blocks](syntax.md#nesting).
It exports a named or anonymous GLB node without a mesh. Shapes also
provide a pivot. See [Turn a character’s head](hierarchy.md).

```puppet
Spatial pair {
    position_x: 3
    Sphere left { radius: 0.5 position_x: -1 }
    Sphere right { radius: 0.5 position_x: 1 }
}

Model { input: pair output: "spatial.glb" }
```

The centers lie at X = 2 m and X = 4 m. Moving `pair` moves both spheres.

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
{{#include spatial-properties.md}}

Each axis has its own [default](values.md#omitted-properties). Puppet always applies
[scale, rotation and position in that order](transforms.md#transform-order).

<a id="position_x"></a>
<a id="position_y"></a>
<a id="position_z"></a>

## Position

`position_x`, `position_y` and `position_z` locate the local origin in meters
along the [parent axes](transforms.md#local-and-world-axes). The nearest
enclosing shape or `Spatial` supplies these axes. Roots use the world axes.
Negative coordinates are valid.
For [ExtrudedPolygon](extruded-polygon.md), the origin is at `[0, 0]`
halfway between the ends. All other shapes are centered on their origin.

<a id="rotation_x"></a>
<a id="rotation_y"></a>
<a id="rotation_z"></a>

## Rotation

`rotation_x`, `rotation_y` and `rotation_z` give angles in degrees about
the local origin. Negative angles reverse the turn. Full turns preserve orientation,
so `450` and `90` have the same effect. Combined turns use
[local Y, then X, then Z](transforms.md#rotation-order).

<a id="scale_x"></a>
<a id="scale_y"></a>
<a id="scale_z"></a>

## Scale

`scale_x`, `scale_y` and `scale_z` are unitless multipliers along the
object's local axes. A factor of `0.5` halves the length along one axis
while keeping the local origin fixed. Zero and negative factors produce
[`P005`](errors.md#p005).

## Stretching a sphere {#example}

```puppet
Sphere bead { radius: 0.25 scale_x: 2 position_y: 0.25 }

Model { input: bead output: "spatial.glb" }
```

The bead is 1 m wide and 0.5 m tall. Its bottom touches Y = 0.
The [beam example](transforms.md#beam-example) also shows how a rotation
changes which dimension runs vertically.
