# Spatial

**Abstract class** · [Object](object.md) → **Spatial**

`Spatial` defines a shape's position, rotation and scale. Set these properties
directly on the shape. A `Spatial` block or a nested child block produces
[`P003`](errors.md#p003).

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
along the [world axes](transforms.md#local-and-world-axes). Positive
`position_y` places it above Y = 0, even after a turn. Negative coordinates
are valid. Moving one shape leaves every other shape in place.
For [ExtrudedPolygon](extruded-polygon.md), the origin is at `[0 0]`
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
shape's local axes. A factor of `0.5` halves the length along one axis
while keeping the local origin fixed. Zero and negative factors produce
[`P005`](errors.md#p005).

## Stretching a sphere {#example}

```puppet
Sphere bead { radius: 0.25 scale_x: 2 position_y: 0.25 }
```

The bead is 1 m wide and 0.5 m tall. Its bottom touches Y = 0.
The [beam example](transforms.md#beam-example) also shows how a rotation
changes which dimension runs vertically.
