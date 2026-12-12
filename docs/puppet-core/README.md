# puppet-core

`analyze(&document)` checks an ordered Puppet AST and returns either a typed
`Scene<Primitive>` or a list of diagnostics. Call `scene.nodes()` to inspect it.

## Box schema

The [box schema](../../crates/puppet-core/src/schema.rs) defines property names,
value types and allowed children. Validation resolves the required size and
default position into typed `BoxParameters` before node construction.
A document requires at least one root box.
Names are optional and must be unique. Boxes cannot contain child blocks.

| Parameter | Required | Meaning |
| --- | --- | --- |
| `size` | Yes | Three positive dimensions along X, Y and Z in meters |
| `position` | No | Center in meters, default `[0, 0, 0]` |

Coordinates must fit finite 32-bit floats. A nonzero decimal that rounds to zero
during parsing or conversion to `f32` produces `P0408`. Half of each dimension must remain
positive. Duplicate declarations reference the first occurrence. Name errors
use code `P0300`. Schema and value errors use `P0400` through `P0409`.

## Geometry

`scene.into_meshes()` returns a `Scene<Mesh>` with the same names and positions.
Each box is centered on its local origin. Its six faces have four independent
vertices each, flat outward normals, and two counterclockwise triangles as
viewed from outside. Translation stays on the node.

Run `cargo test -p puppet-core` for schema and mesh tests.
