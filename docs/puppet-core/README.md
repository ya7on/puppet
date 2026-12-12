# puppet-core

`analyze(&document)` checks an ordered Puppet AST and returns either a typed
`Scene<Primitive>` or a list of diagnostics. Call `scene.nodes()` to inspect it.

## Built-in classes

The [class declarations](../../crates/puppet-core/src/classes.rs) define a
single inheritance chain. Abstract `Object3D` declares `position`. Abstract
`Primitive` inherits it unchanged. Concrete `Box` adds `size`. Only `box` can
appear in source. A document requires at least one root box. Names are
optional and must be unique. All built-in child lists are empty.

| Parameter | Required | Meaning |
| --- | --- | --- |
| `size` | Yes | Three positive dimensions along X, Y and Z in meters |
| `position` | No | Center in meters, default `[0, 0, 0]` |

Coordinates must fit finite 32-bit floats. A nonzero decimal that rounds to zero
during parsing or conversion to `f32` produces `P0408`. Half of each dimension must remain
positive. Duplicate declarations reference the first occurrence. Name errors
use code `P0300`. Class and value errors use `P0400` through `P0409`.

## Validation and lowering

The [registry](../../crates/puppet-core/src/registry.rs) resolves parents
before their descendants, regardless of registration order. Each resolved class
stores its ancestry, ordered parameters and inherited child permissions.
`is_a` includes the class itself. A child must be concrete and satisfy
`is_a` for at least one permitted class.
Duplicate classes, unknown parents or children, cycles, repeated or shadowed
parameters and invalid defaults produce a `RegistryError`. These are programming
errors in the built-ins and fail registry initialization independently of
source diagnostics.

[Parameter declarations](../../crates/puppet-core/src/parameter.rs) pair a type
with either a required marker or a typed default. Both `Vec3` and
`PositiveVec3` produce a three-component value. Explicit arguments keep their
source spans. Defaults have no source location. An invalid explicit value
counts as present, so it never triggers a missing-property diagnostic.

The [validator](../../crates/puppet-core/src/semantic.rs) checks each block
against its resolved class. Abstract and unknown top-level classes both
produce `P0401`. Forbidden children produce `P0402`. After validation succeeds,
the built-in lowering code converts instances to `Node<Primitive>` values.
To add a primitive using existing parameter types, declare and register its
class, implement lowering and mesh generation for its geometry, and test it.
The parser and exporter remain independent of the class hierarchy.

## Geometry

`scene.into_meshes()` returns a `Scene<Mesh>` with the same names and positions.
Each box is centered on its local origin. Its six faces have four independent
vertices each, flat outward normals, and two counterclockwise triangles as
viewed from outside. Translation stays on the node.

Run `cargo test -p puppet-core` for registry, validation, lowering and mesh tests.
