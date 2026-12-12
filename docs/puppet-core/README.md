# puppet-core

`analyze(&document)` checks an ordered Puppet AST and returns either a typed
`Scene<Primitive>` or a list of diagnostics. Call `scene.nodes()` to inspect it.

## Built-in classes

The [class declarations](../../crates/puppet-core/src/classes.rs) define a
single inheritance chain. The abstract root `Object` has no properties.
`Spatial` introduces `position` and `Primitive` inherits it unchanged. Both
are abstract. The concrete class `Box` adds `width`, `height` and `depth`.
Built-in class names use PascalCase and lookup is case-sensitive. Only `Box`
can appear in source. A document requires at least one root box. Instance
names are optional and must be unique. All built-in child lists are empty.

| Parameter | Required | Meaning |
| --- | --- | --- |
| `width` | Yes | Positive length along X in meters |
| `height` | Yes | Positive length along Y in meters |
| `depth` | Yes | Positive length along Z in meters |
| `position` | No | Center in meters, default `[0, 0, 0]` |

Dimensions and coordinates must fit finite 32-bit floats. A nonzero decimal that
rounds to zero during parsing or conversion to `f32` produces an invalid value
diagnostic. Half of each dimension must remain positive.

## Diagnostics

[Source diagnostics](../../crates/puppet-core/src/diagnostics.rs) keep the
wording and help for built-in classes separate from the validation algorithm.
When several concrete classes are available, unknown block diagnostics list
their names. Empty documents and duplicate names get box-specific help when
`Box` is the sole concrete class.

- `P002` marks a duplicate name or property and references its first declaration.
- `P003` covers unknown blocks, nested blocks and unknown properties.
- `P004` covers an empty document or a missing required property.
- `P005` covers vector shape, component types, coordinate range and dimensions.
  Labels distinguish rounding to zero during conversion from a dimension
  that becomes zero only when halved.

## Class resolution

The [registry](../../crates/puppet-core/src/registry.rs) resolves parents
before their descendants, regardless of registration order. Each resolved class
has a registry-local `ClassId` and stores its ancestry, ordered parameters and
inherited child permissions. The order assigns each property a numeric slot.
`is_a` includes the class itself. A child must be concrete and satisfy
`is_a` for at least one permitted class.
Duplicate classes, unknown parents or children, cycles, repeated or shadowed
parameters and invalid defaults produce a `RegistryError`. These are programming
errors in the built-ins and fail registry initialization independently of
source diagnostics. During the same initialization, [lowering](../../crates/puppet-core/src/lowering.rs)
binds each concrete class explicitly to a conversion plan. A subclass must
select a conversion even if its parent already has one. The box plan requires
a vector position, three positive dimensions and no permitted children.
It records all four property slots and rejects any additional property, including
inherited and optional ones. An unsupported class or an incompatible layout
produces a `BindingError` during initialization.

## Object tree and lowering

[Parameter declarations](../../crates/puppet-core/src/parameter.rs) pair a type
with either a required marker or a typed default. `Vec3` takes a three-number array
and produces a vector. `PositiveNumber` takes a single number and checks that
the dimension remains positive when halved. Defaults must match the declared
type and satisfy the same constraints. Explicit arguments borrow their
source spans from the AST. Defaults have no source location. An invalid explicit value
counts as present, so it never triggers a missing-property diagnostic.

The [validator](../../crates/puppet-core/src/semantic.rs) checks each block
against its resolved class. Abstract top-level classes, unknown classes
and forbidden child blocks produce `P003`. For known properties the
validator reuses slot storage across sibling blocks. It tracks unknown names
separately so repeated misspellings still point to the first occurrence.

The resulting [object tree](../../crates/puppet-core/src/hir.rs) is the
high-level intermediate representation (HIR). Each instance has a tree-local
`InstanceId`, its original `ClassId`, an optional name borrowed from the AST,
and an ordered list of child IDs. Root IDs preserve source order. Each
instance's arguments occupy a contiguous range in the tree's value array.
The tree borrows the registry used for validation. Lowering returns
`RegistryMismatch` if the tree came from another registry, before reading any
class ID or property slot. This is an internal error independent of source diagnostics.

Lowering reads the plan for each root's class. The box plan reads
`position` and assembles `Primitive::Box::size` in `[width, height, depth]`
order regardless of source or registry order. Classes can share a
conversion plan while retaining distinct identities in the HIR.
To add a primitive using existing parameter types, declare and register its
class, implement lowering and mesh generation for its geometry, and test it.
The parser and exporter remain independent of the class hierarchy.

## Geometry

`scene.into_meshes()` returns a `Scene<Mesh>` with the same names and positions.
Each box is centered on its local origin. Its six faces have four independent
vertices each, flat outward normals, and two counterclockwise triangles as
viewed from outside. Translation stays on the node.

Run `cargo test -p puppet-core` for registry, validation, lowering and mesh tests.
