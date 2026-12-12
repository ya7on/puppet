# Spatial

**Abstract class** · Extends [`Object`](object.md)

`Spatial` defines how a shape is scaled, rotated and placed. Set any of
these properties directly on a shape. Each axis has its own default.
`Spatial` allows no child blocks.

## Properties

| Property | Type | Meaning | Default | Defined by |
| --- | --- | --- | --- | --- |
{{#include spatial-properties.md}}

## Example

Turn a vertical post into a horizontal beam that rests on the ground.

```puppet
{{#include ../../examples/beam.puppet}}
```

```sh
cargo run -- bake examples/beam.puppet -o output/beam.glb
```

Puppet applies the following steps in order, regardless of property order.

1. **Scale** along the shape's own axes. The beam's local Y length becomes
   2 × 1.5 = 3 m. Each factor must be greater than zero.
2. **Rotate** around the center. The −90° turn around Z points the beam's
   long axis along X. Its original width of 0.2 m now runs vertically.
3. **Move** the center to (0, 0.1, 0) in meters. The bottom touches Y = 0.
   The beam extends from X = −1.5 to X = 1.5.

Angles are in degrees. Positive turns follow the right-hand rule, so a
positive 90° turn around Z sends +X to +Y. When combining angles, Puppet
turns around local Y, then the rotated X, then the rotated Z (intrinsic YXZ).
All parts share the same [world axes](coordinates.md) for position, with Y pointing up.
