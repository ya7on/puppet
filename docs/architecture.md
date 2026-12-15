# Puppet architecture

The root [Cargo.toml](../Cargo.toml) defines the Rust workspace and dependency versions.

| Crate | Responsibility |
| --- | --- |
| [puppet-cli](puppet-cli/README.md) | Resolves paths, drives compilation, prints diagnostics, publishes files and optionally opens the first model. |
| [puppet-parser](puppet-parser/README.md) | Tokenizes source text, builds a generic AST, and renders source diagnostics. |
| [puppet-core](puppet-core/README.md) | Resolves built-in classes, validates and lints the object tree, prepares texture recipes, builds a typed scene, and generates triangle meshes. |
| [puppet-gltf](puppet-gltf/README.md) | Encodes meshed scenes as self-contained GLB files. |
| [puppet-texture](puppet-texture/README.md) | Samples deterministic CPU textures into RGB images and writes PNG streams. |

The CLI calls each stage through its typed API. The parser owns source spans,
keeps duplicate properties, decodes quoted strings, preserves numeric spellings and decodes six-digit
color literals into three sRGB bytes. The parser enforces comma separators
in arrays and retains nested element spans. Identifier values stay unresolved.
The parser represents numeric expressions as flat postfix terms with
source spans. Top-level constants share the file namespace with objects.
[Constant resolution](../crates/puppet-core/src/constants.rs) evaluates
them in dependency order. Property expressions become typed numbers
before constraint checking. The HIR and exporters see only the results.

The core crate matches block types exactly against the PascalCase names of
built-in classes. Its immutable class registry resolves single inheritance for
parameters and checks their types, constraints and defaults once.
Every class accepts child blocks of any class. The validator dispatches numeric, boolean and color literals to
[conversion functions](../crates/puppet-core/src/types.rs) and references to
the symbol table. Array elements use the same conversion recursively.
[Constraints](../crates/puppet-core/src/constraints.rs)
check strict and inclusive numeric bounds. Each primitive's conversion plan
selects [geometry checks](../crates/puppet-core/src/geometry.rs) by resolved
slot. These run on each valid argument and then on the instance after
defaults are applied. Instance checks can compare arguments, such as the
two radii of a cylinder or torus or the height and diameter of a capsule, before insertion into the object tree.
The validator allocates identities at every depth before checking bodies. The
[symbol table](../crates/puppet-core/src/symbols.rs) resolves typed references
against named blocks in either declaration order. The registry, typed values and
object tree share [ID types](../crates/puppet-core/src/ids.rs).
The validator builds an `ObjectTree`, the
high-level intermediate representation (HIR). It preserves each object's
identity, declaration span, class and argument origins without constructing geometry.
The [motion compiler](../crates/puppet-core/src/lowering/motion.rs) resolves
explicit track lists, validates local components and samples corresponding
XYZ channels after all declarations have values. It samples each key's
outgoing curve before converting rotation intervals to short arcs. No parser or exporter code
needs to resolve property names. The [resource collector](../crates/puppet-core/src/lowering/resource.rs)
checks shared outputs, builds typed CPU texture recipes and validates model selections.
The [texture compiler](../crates/puppet-core/src/lowering/resource/sources.rs)
maps HIR references to dense indices and graph errors back to source spans.
The CPU library owns dependency order, sampling and mixing.
After checking [model exports](../crates/puppet-core/src/lowering/model.rs) and their animation targets, [lint rules](../crates/puppet-core/src/lint/mod.rs)
inspect the complete tree. They report warnings before lowering drops unused resources.

Lowering owns the registry and binds a conversion for every registered class.
Each class can appear as a block and serve as a reference type.
Validation and lowering share the same plan and property slots.
Lowering assembles the nine spatial properties into a node
`Transform` with position, rotation in degrees and positive scale.
The HIR borrows that registry so lowering can check its identity before
reading class IDs or property slots. The [scene builder](../crates/puppet-core/src/lowering/scene.rs)
projects this tree onto spatial nodes. Each shape and `Spatial` group attaches
to its nearest spatial ancestor. Non-spatial blocks preserve grouping in
the HIR but contribute no nodes. The resulting `Scene<Primitive>` stores an
ordered root list and a flat node table linked by scene-local `NodeId` values.
Scene construction maps animation targets to those same IDs and supplies
the original values of unanimated components. Meshing preserves the channels.
For a named subtree, the same builder starts at the selected spatial node.
It assigns fresh scene-local IDs and binds only the requested animations.
Only geometry nodes carry a `MaterialId`. Lowering assigns IDs in
first-use order, sharing one default material across shapes with no explicit
reference and preserving each referenced declaration separately. The registry, HIR and
lowering stay private to `puppet-core` behind the validation and analysis APIs.

Both commands run the same validation, motion sampler and lint rules.
The CLI prints warnings and [resolves material paths](../crates/puppet-cli/src/assets.rs)
against the PNG outputs. It supplies deferred dimensions or external
bytes to `puppet_gltf::Textures::prepare`. The exporter validates image
pairs without filesystem access. The `check` command calls
`puppet_core::check_with_textures` to get warnings and paths while the
sampler discards each generated key after checking it. The `bake` command
calls `analyze` to retain the sampled channels, collects paths from
`Analysis::material_textures()` and `Analysis::generated_textures()`, then
iterates over `Analysis::resources()`. It supplies rendered RGB8 buffers
to the texture cache before GLB encoding and converts
each selected scene to meshes. Each primitive generates its own UV layout
alongside the positions and normals. Round shapes select smooth or flat
normals from their `smooth_faces` property. The exporter writes the resulting
coordinates as `TEXCOORD_0`.
The scene API uses `glam` vectors for transforms, primitive dimensions, polygon
points and mesh attributes. Core re-exports these types and keeps animation
samples in `DVec3` with rotations in degrees until export to preserve full turns.
The exporter maps `Scene<Mesh>`
to a typed `gltf::json::Root` and an embedded buffer. It preserves root and child links and encodes each node's
intrinsic YXZ rotation as a unit quaternion. It converts sRGB colors
to linear factors, copies metallic and roughness unchanged and assigns
material indices to mesh primitives. It embeds opaque albedo images and
packs linear roughness and metallic maps into green and blue channels.
The exporter uses the same `puppet-texture` PNG writer as standalone texture outputs.
It writes the GLB to a
caller-supplied stream without interpreting Puppet block types. Animation samplers use typed channels and the same YXZ conversion as static nodes.
Only the CLI accesses files. Its [output module](../crates/puppet-cli/src/output.rs)
validates destinations together and stages files before publication.

[`DiagnosticCode`](../crates/puppet-parser/src/diagnostics.rs) defines the
seven error codes, the `W001` warning and their severities. Use the most relevant class for a new validation
rule and describe its specific failure in the message, label and help text.
The parser and core report source diagnostics through `Diagnostic` with byte spans.
Core uses the registry and bound plans to list accepted properties and shapes
in diagnostics. It labels reference targets with their declared class.
The parser renders the labels in source order.
The exporter returns `ExportError` to distinguish encoding, size and writer
failures. The CLI maps these and filesystem errors to diagnostic codes in
[`CliError`](../crates/puppet-cli/src/error.rs) and adds the relevant paths.

See [runtime behavior](runtime.md) for the execution order.
