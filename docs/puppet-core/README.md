# puppet-core

`analyze(&document)` validates and lints an ordered Puppet AST. It returns
`Result<Analysis<'_>, Vec<Diagnostic>>`. The analysis borrows the document.
Inspect `analysis.warnings()` for non-fatal diagnostics. To build a typed
`Scene<Primitive>`, call `analysis.into_scene()` and inspect `scene.roots()`, `scene.nodes()`
and `scene.materials()`. Callers that only check a document can stop before
constructing the scene.

For validation alone, `check(&document)` returns
`Result<Vec<Diagnostic>, Vec<Diagnostic>>`. Success contains warnings and
failure contains the same errors as `analyze`. Both paths keep the source
tracks and merge their time grids. Only `analyze` collects generated samples
for scene construction. Call it directly when a scene is needed.

Use `check_with_textures(&document)` for validation with external files.
The returned `CheckReport` contains the same warnings as `check` plus
the texture paths from all materials and the declared outputs in bake order.
The `generated` field supplies the name and validated size of each PNG.
The caller resolves material names against those outputs before reading files. This path also discards generated animation samples.

## Built-in classes

The [class declarations](../../crates/puppet-core/src/classes.rs) define a
single-inheritance hierarchy. Every class can start a block. `Object` groups
declarations and defines no properties. `Spatial` extends `Object` with
position, rotation and scale. `Box`, `Plane`, `Cylinder`, `Sphere`, `Capsule`,
`Torus`, `Prism` and `ExtrudedPolygon` extend `Spatial` directly. Each declares
the shared `material` parameter alongside its shape parameters.
`Animation` and `Track` extend `Object` directly and contribute no spatial node.
`Material` extends `Object` directly and defines color, surface factors and texture paths.
Lookup is case-sensitive. Any block can contain any class. Nesting does
not supply property values. A document requires at least one Model or Texture.
Both inherit output from Resource. Validation rejects paths starting with a
root or a platform-specific prefix, including `C:part.glb` on Windows.
A plain Resource validates its output
without reserving a destination or creating a file. A Model selects a
subtree with geometry. A Texture selects a TextureNode. TextureNode and
Noise both produce black. WhiteNoise uses the seed it inherits from Noise.
Blend passes through its first input. Mix inherits both inputs from Blend.
Optional instance names are unique across the document.

| Parameter | Type | Omission | Meaning |
| --- | --- | --- | --- |
| `output` | String | Required | Source-relative file path inherited from Resource |
| `input` | `Ref<Spatial>` | Required | Model root |
| `input` | `Ref<TextureNode>` | Required | Texture source |
| `width`, `height` | Int | Default `512` | Texture dimensions in pixels from 1 through 4096 |
| `a`, `b` | `Ref<TextureNode>` | Required | Blend inputs |
| `factor` | Float | Default `0.5` | Contribution of b to Mix from 0 through 1 |
| `seed` | Int | Default `0` | Signed 64-bit noise seed |
| `scale` | Int | Default `256` | WhiteNoise cells per axis from 1 through 4294967295 |
| `animations` | `Array<Ref<Animation>>` | Optional | Ordered clips selected for this model |
| `tracks` | `Array<Ref<Track>>` | Required | Nonempty explicit membership |
| `target` | `Ref<Object>` | Required | Object whose local transform changes |
| `parameter` | String | Required | Case-sensitive component name |
| `keys` | `Array<Array<Any>>` | Required | Nonempty list of times and values with optional outgoing modes |
| `points` | `Array<Array<Float>>` | Required | One simple contour of local XZ pairs in meters |
| `width` | Float | Required | Positive box, prism or plane length along X in meters |
| `height` | Float | Required | Positive length along Y in meters |
| `depth` | Float | Required | Positive box, prism or plane length along Z in meters |
| `left_to_right` | Float | Default `0.5` | Prism ridge position from 0 at the left edge to 1 at the right edge |
| `radius_top`, `radius_bottom` | Float | Required | Nonnegative cylinder radii in meters, at least one positive |
| `radius` | Float | Required | Positive sphere or capsule radius in meters |
| `radius_inner`, `radius_outer` | Float | Required | Positive torus radii in meters, inner smaller than outer |
| `segments` | Int | Default `32` | Segments around a cylinder, sphere, capsule or torus, 3 through 256 |
| `smooth_faces` | Bool | Default `true` | Smooth sphere, capsule, torus and cylinder surfaces except cylinder caps |
| `position_x`, `position_y`, `position_z` | Float | Default `0` per axis | Local origin in meters |
| `rotation_x`, `rotation_y`, `rotation_z` | Float | Default `0` per axis | Intrinsic YXZ rotation in degrees |
| `scale_x`, `scale_y`, `scale_z` | Float | Default `1` per axis | Positive local scale factors |
| `material` | `Ref<Material>` | Optional | Surface shared by primitives |
| `albedo_color` | Color | Default `#FFFFFF` | Opaque sRGB color |
| `albedo_texture`, `metallic_texture`, `roughness_texture` | String | Optional | Nonempty image path for the corresponding factor |
| `metallic` | Float | Default `0`, or `1` with a metallic texture | Nonmetal to metal, 0 through 1 |
| `roughness` | Float | Default `1` | Smooth to rough, 0 through 1 |

## Parameter types and constraints

Each [parameter](../../crates/puppet-core/src/parameter.rs) declares a name,
a semantic `Type`, a `Requirement` and a list of constraints.
The validator selects a [literal conversion](../../crates/puppet-core/src/types.rs)
for numbers, booleans and colors. References and named constants require symbol lookup. All paths
produce a typed `Value`. The [ID types](../../crates/puppet-core/src/ids.rs)
let values identify an instance independently of the tree's storage layout.

| Type | Accepted syntax | Representation |
| --- | --- | --- |
| `Array<T>` | Comma-separated elements in square brackets | Tree-local index into spanned, converted elements |
| String | Double-quoted UTF-8 | Index into borrowed strings in the tree |
| Any | Any literal, expression or reference | Concrete value, recursively for arrays |
| Float | Numeric literal, constant or expression | Finite IEEE 754 binary32 (`f32`) |
| Bool | Lowercase identifiers `true` and `false` in Bool slots | Rust `bool` |
| Color | `#RRGGBB` | `Color([u8; 3])` in sRGB |
| `Ref<T>` | File-wide identifier | Tree-local `InstanceId` |
| Int | Int literal, constant or expression | Exact signed `i64`, −9223372036854775808 through 9223372036854775807 |

Float conversion rounds once to the nearest representable value, breaking
ties toward an even significand. It accepts signed zero and subnormal results.
The smallest positive result is 2⁻¹⁴⁹ and the largest magnitude is
(2 − 2⁻²³) × 2¹²⁷. A non-finite result or a nonzero literal rounded to zero
is an error. Integer spellings for Float go directly to `f32` without an
intermediate `i64` or `f64`.

## Numeric expressions

[Constant resolution](../../crates/puppet-core/src/constants.rs) uses an
explicit stack to visit dependencies before their users. Each definition
moves from pending to visiting to a cached result or failure. A reference
to a visiting definition closes a cycle. Dependencies can appear in
either source order. Constants have no instance IDs or HIR entries.

The evaluator reads postfix operands and operators using a value stack.
Integer spellings within expressions use Int. [Arithmetic](../../crates/puppet-core/src/constants/number.rs)
checks Int addition, subtraction, multiplication and negation for overflow.
Division and mixed arithmetic use Float operands and results. Division by
zero, nonfinite results and nonzero products or quotients rounded to zero
give P005. Int results can fill Float slots. Array elements and animation
keys follow the same rules. Operators carry the span for arithmetic errors
and constraints keep the full span of the use.

## Constraints

[Constraints](../../crates/puppet-core/src/constraints.rs) run on converted
values. Each bound must be finite and match the parameter type exactly.
`Gt` and `Lt` exclude their endpoint. `Gte` and `Lte` include it. All constraints
must hold. The first violation explains the failure. The registry checks that
at least one value is representable by testing the greatest permitted value
against all bounds. For a strict upper bound it uses the preceding integer
or the next lower Float. For example, no Int satisfies both `Gt(3)` and `Lt(4)`.

A required parameter must be supplied. An omitted optional parameter has no
value. A defaulted parameter uses its declared value on omission. Defaults
already have a runtime type and must match it exactly, contain only finite
numbers and pass every constraint. For example, `Cylinder.segments` takes an Int with a
default of 32. Writing `32.0` produces `P005`.
Array, Bool, color and reference parameters cannot have numeric bounds. Arrays, strings and references
cannot have registry defaults because their indices belong to one document.

## Diagnostics

[Source diagnostics](../../crates/puppet-core/src/diagnostics.rs) keep the
wording and help for built-in classes separate from the validation algorithm.
When several classes are available, unknown block diagnostics list
their names. A model needs at least one primitive.

- `P002` marks a duplicate name or property and references its first declaration.
- `P003` covers unknown classes and properties at any depth. Property
  hints use the resolved class's ordered parameters, including inherited ones.
- `P004` covers a file without exports or a missing required property.
  When no shape exists, the diagnostic lists classes whose conversion
  plan emits geometry and points to the first block or the start of an empty file.
- `P005` covers missing targets, type mismatches, numeric range errors and constraint failures.
  Each failing property points to its own literal. A reference to an object of
  the wrong class also marks the declaration with its class name. Underflow during conversion
  and during halving have distinct diagnostics.

## Lint rules

After semantic validation, each rule in
[`lint::RULES`](../../crates/puppet-core/src/lint/mod.rs) reads the same
immutable tree and appends warnings. The runner orders warnings by source
position. To add a rule, implement a `check` function in its own module,
register it in `RULES` and add its diagnostic code and catalog entry.

`W001` collects resolved reference targets by `InstanceId`. It reports each
unreferenced material at its name or, for an anonymous material, at the
class keyword. Forward and shared references count as uses.

## Class resolution

The [registry](../../crates/puppet-core/src/registry.rs) resolves parents
before their descendants, regardless of registration order. Each resolved class
has a registry-local `ClassId` and stores its ancestry and ordered parameters.
The registry keeps resolved classes in an append-only `IndexMap` keyed by
name. Its parent-first positions are the class IDs used to index plans.
The order assigns each property a numeric slot. `is_a` includes the class itself.
Duplicate classes, unknown parents or reference targets, cycles, repeated or shadowed
parameters, incompatible constraints, contradictory bounds and invalid
defaults produce a `RegistryError`. These are programming
errors in the built-ins and fail registry initialization independently of
source diagnostics. During the same initialization, [lowering](../../crates/puppet-core/src/lowering.rs)
binds each class to a conversion plan. A subclass inherits properties
and has its own conversion. The texture compiler maps TextureNode and
Noise to the same black sample. It represents Blend as a mix with factor
zero so both inputs participate in cycle checks. All primitive plans require
the nine Float transform parameters with their declared defaults and
constraints. Widths, heights and depths must be
required positive Floats whose bounds allow a representable positive half-extent.
Each plan checks the geometry roles of
its own slots. The cylinder plan tests the allowed intervals for radii and
segment counts at their boundaries, so equivalent constraints bind regardless
of declaration order. All shapes bind the shared material reference.
The material plan binds color, both factors and three texture slots by name, checking
their types, defaults and constraints. Binding records the
property slots. Every plan checks each resolved slot against the ones it
consumes. An unhandled property reports its class and name, even when
inherited, optional or defaulted. An unsupported class or an incompatible layout
produces a `BindingError` during initialization.

## Class-specific validation

After conversion and general constraints succeed, the validator passes the
argument and its source span to the bound class plan. The plan selects
width, height and depth by slot, including inherited slots, and invokes
[geometry validation](../../crates/puppet-core/src/geometry.rs). It shares
the half-extent calculation with mesh generation. Zero and negative lengths
fail `Gt(Float(0))` first. A positive length whose half rounds to zero produces
one `P005` on the literal. Transform components and radii skip this check.

After defaults are applied, the cylinder plan checks both radii together.
Two zero radii produce one `P005` on the later literal. For subnormal
positive radii the plan also checks whether rounding ring positions to
`f32` collapses any sector at the given segment count. Each ring depends
only on its own radius and the segment count. Both rings can produce
diagnostics in source order. An invalid segment count skips the ring checks
but still permits the check for two zero radii.

The sphere and capsule plan checks the [hemisphere profile](../../crates/puppet-core/src/geometry/round.rs)
used by the mesh. Each ring must retain its sectors and a distinct height
after rounding. Capsule height includes both ends. A height below twice the
radius produces `P005` with labels on both values. A taller capsule must
retain two separate equators after rounding the half-height.

The [torus profile](../../crates/puppet-core/src/geometry/torus.rs) starts
at the inner wall. After checking the radius order, validation requires each
ring to keep all sectors and adjacent rings to differ in radius and height
after rounding. The mesh uses the same profile.

**Compatibility at the Box size limit.** The smallest usable stored dimension
is 2 × 2⁻¹⁴⁹. An input exactly at the midpoint 3 × 2⁻¹⁵⁰ rounds up to that
value by the ties-to-even rule. A decimal just below the midpoint can round
to the midpoint in `f64`, then up in `f32`. Earlier builds accepted such
dimensions. Direct conversion rounds them down to 2⁻¹⁴⁹, whose half rounds
to zero, so validation reports `P005`. This also explains why the same input
remains valid as a coordinate.

## Object tree and lowering

Each resolved slot holds an `Option<Argument>`. `None` preserves the slot of an
omitted optional parameter. `Explicit` borrows the value span from the AST,
even when the value equals the default. `Default` carries no source location.
An invalid explicit value counts as present, so it never triggers a missing
property diagnostic or falls back to a default.

The [validator](../../crates/puppet-core/src/semantic.rs) checks each block
against its resolved class. Unknown classes produce `P003`. For known properties the
validator reuses slot storage across sibling blocks. It tracks unknown names
separately so repeated misspellings still point to the first occurrence.

The [symbol table](../../crates/puppet-core/src/symbols.rs) records each named
object and top-level constant before any body is checked. Duplicate names produce
`P002` before body errors. Unresolved or ambiguous declarations suppress
secondary reference errors. The target class must satisfy `is_a` for the
declared reference type. Anonymous objects have identities but no symbol.

The resulting [object tree](../../crates/puppet-core/src/hir.rs) is the
high-level intermediate representation (HIR). Each instance has a tree-local
`InstanceId`, its original `ClassId`, a declaration span, an optional name borrowed from the AST,
and an ordered list of child IDs. Root IDs preserve source order. Each
instance's arguments occupy a contiguous range in the tree's value array.
The instance table and the scene builder's animation target table use
`typed-index-collections` with `InstanceId` keys. Appending an instance
returns its ID. A subtree spans the inclusive range from its root to its
last descendant in preorder. Lowering plans are indexed by `ClassId`.
These keys distinguish table types but do not identify a particular document.

The tree borrows the registry used for validation. Lowering returns
`RegistryMismatch` if the tree came from another registry, before reading any
class ID or property slot. This is an internal error independent of source diagnostics.

The [scene builder](../../crates/puppet-core/src/lowering/scene.rs) visits
the HIR in depth-first source order. It skips non-spatial objects while
passing the nearest spatial ancestor down both kinds of declaration.
`Spatial` creates a node with `NodeContent::Empty`. Shapes create
`NodeContent::Geometry` with both geometry and a material ID.
The `Primitive` Rust enum describes geometry only.

Use `scene.roots()` to start a traversal. For each `NodeId`, read
`scene.nodes()[id.index()]` and follow `node.children` in order.
`node.geometry()` and `node.material()` each return `None` for an empty group.
`puppet_core` re-exports `Vec2`, `Vec3` and `DVec3` from `glam`. Use
`Vec3::new(x, y, z)` or `[x, y, z].into()` to construct a position and
`position.to_array()` when an array is needed.

Each node's transform is relative to its spatial parent. Roots use world coordinates.
`Transform::position`, `rotation` and `scale` each store `Vec3` in XYZ order.
Scale acts first, followed by rotation around the local origin and translation.
`Primitive::Box` stores a `Vec3` size in width, height, depth order.
`Primitive::Prism` stores the same `size` and a `left_to_right` fraction.
`Primitive::Plane` stores its size as `Vec2::new(width, depth)`.
`Primitive::Cylinder` stores both radii and height as `f32` and the bounded
segment count as `u32`. `Primitive::Sphere` and `Primitive::Capsule` store
one radius and the segment count. Only the capsule also stores a height.
`Primitive::ExtrudedPolygon` preserves the ordered `Vec<Vec2>` of XZ points and height.
`Primitive::Torus` stores both radii and the segment count.
All four variants with a segment count also store `smooth_faces: bool`.
Classes can share a
conversion plan while retaining distinct identities in the HIR.
For a shape, use the `MaterialId` from `node.material()` to read
`scene.materials()[id.index()]`. Each referenced declaration receives a distinct ID
on first use. Unused and anonymous declarations stay out of the table.
The builder records references in an append-only `IndexSet`. Each position
is a `MaterialId`. After traversal it builds the material table in that order.
Shapes without a reference share the `None` entry for `Material::DEFAULT`.
Its values also define the property defaults in the registry.

`Analysis::generated_textures()` yields PNG paths and sizes without rendering.
`Analysis::material_textures()` yields `MaterialTextures` for every material
in declaration order, including unused materials. Each field holds an
optional path. Empty or whitespace-only paths give `P005`. File resolution
belongs to the caller. Lowering preserves these paths in `Material::textures`
and uses a metallic factor of one when a metallic map is present and the
argument has `Default` origin. An explicit zero stays zero.

To add a primitive using existing parameter types, declare and register its
class, implement lowering and mesh generation for its geometry, and test it.
The parser and exporter remain independent of the class hierarchy.

## Declared exports

Use `analyze` and iterate over `analysis.resources()` to export a complete file.
The iterator yields `Resource::Texture` followed by `Resource::Model`,
preserving declaration order within each group. A texture stores a validated
size and a root in a shared CPU graph. An `IndexMap` of source plans keyed by
instance ID assigns dense graph indices in source declaration order. All nodes, including unused ones,
participate in cycle checking. A cycle reports P005 at the closing reference. Call `size()` for dimensions or `render()` for RGB8
pixels. Checking never allocates a raster. Use `analysis.models()` to
select just the GLBs.
Each `Model` borrows the analysis. Its `output()` is relative to the source
directory and `scene()` constructs an independent subtree on demand. Missing
exports give P004. Empty selections, duplicate output strings, repeated clips
and out-of-subtree animation targets give P005. The CLI checks filesystem aliases.
A model without an animation list is static.

Use `analyze_scene` for in-memory geometry fragments that have no exports.
It requires geometry and still validates all explicit resources. For both APIs
`into_scene()` returns all roots and animations in the document.

## Independent subtrees

Call `analysis.subtree("head", &["blink", "turn"])` to build an independent
scene from a named shape or Spatial and its descendants. The root keeps
its local transform. Each scene builds its own node IDs and material table
in traversal order, including referenced materials declared outside the branch.
A logical group passes its spatial parent down as in a full scene.

An empty clip list gives a static scene. Selected clips follow the requested
order. The analysis stays reusable. Each result owns its selected samples.
`SubtreeError` reports missing or mistyped names, a repeated clip, or the
first target outside the selection. The HIR assigns IDs in depth-first
preorder, so the last descendant closes the interval for membership tests.
Whole-document conversion still moves the original samples into the scene.

## Transform animation

[Track checks](../../crates/puppet-core/src/lowering/motion/track.rs) run on
the complete HIR, including unused tracks. For `Any`, integer syntax that
fits an Int stays integral. Larger numeric literals use Float conversion.
References use the Object root. Time and component keys accept both numeric
kinds and convert to Float before checking order and property constraints.
Only inherited or direct Spatial components are eligible.

Each `Animation.tracks` list selects its own set of axes. The
[sampler](../../crates/puppet-core/src/animation.rs) groups by object ID
and property in first-reference order. It streams the sorted axis times
through two `itertools` merges and deduplicates equal times before sampling.
This needs constant auxiliary space for the time grid. The sampler
interpolates each axis with endpoint holds. An optional third string on a non-final
key selects `linear` (the default), `ease_in`, `ease_out` or `ease_in_out`
for the outgoing interval. Each changing quadratic segment is sampled at
32 steps per span, rounding the count up on each subinterval formed by
another axis. The sampler uses `glam::FloatExt` for elapsed fractions and linear
interpolation in double precision. It copies equal endpoints directly so
rounding cannot turn a large constant angle into a moving axis.
The exporter receives ordinary linear samples.

Rotation intervals use at most 120°
per step on a single changing axis or 4° of combined absolute changes for
simultaneous axes. The sampler uses `DVec3::lerp_monotonic` for the binary search within a chord.
Each intermediate angle follows the elapsed fraction
of the sampled chord at its stored Float time. The sampler picks the latest
representable time within the angular limit, sharing the step budget across
all eased chords in a merged interval. An interval requiring over 4096 steps or indistinguishable
intermediate times fails with P005. This bounds subdivision and preserves
turns when the exporter converts degrees to quaternions.

`Scene::animations()` exposes each optional name and its channels.
An `IndexMap` groups axes by target and property in the order of their
first reference in the animation's track list. A `Channel` identifies a target `NodeId` and a
`TransformProperty`. Its `Keyframe` values contain seconds and a local
`DVec3` in XYZ order. The sampled values use `f64` so intermediate angles remain distinct
even with large starting rotations. Meshing preserves all channels. See [jump](../../examples/jump.puppet).

## Geometry

`scene.into_meshes()` returns a `Scene<Mesh>` with the same names,
root IDs, child links, local transforms, material IDs and material table.
Local +X points right, +Y up and +Z forward. Cylinders, spheres, capsules and tori
share the same ring order in XZ, starting at −Z and advancing toward −X.
A single double-precision `glam` direction supplies the position and normal at
each sector. Validation measures the turn after rounding positions to `f32`.
The cross product of consecutive radius vectors points along +Y. Validation
uses that sign to detect collapsed sectors after rounding.
Ring validation, cylinder caps and flat cylinder sides use
`itertools::Itertools::circular_tuple_windows` to pair the final sector with the first.
The side UVs still end at U = 1 on that closing edge.

Each box is centered on its local origin. Its six faces have four independent
vertices each, flat outward normals, and two counterclockwise triangles as
viewed from outside. The transform stays on the node.

The box retains the converted length. The mesh stores signed half-lengths
as `f32`. Near zero, rounding can move both faces. For example, stored lengths
of 3, 4 and 5 multiples of 2⁻¹⁴⁹ all produce a mesh spanning 4 such units.

A [prism](../../examples/prism.puppet) has triangular ends at ±half-depth.
The ridge runs along Z at X = `(2 × left_to_right − 1) × half_width`.
The two ends and three rectangular faces use 18 vertices and eight triangles.
Each face has a flat normal computed from the rounded positions and a
separate cell in the box UV grid. The top cell is unused.

A [plane](../../examples/plane.puppet) has four corners at ±half the width
along X and ±half the depth along Z, all at Y = 0. Two indexed triangles
wind counterclockwise when viewed from +Y. All four normals point along +Y.

An [extruded polygon](../../examples/extruded_polygon.puppet) keeps its XZ
coordinates and spans ±half the height. The polygon plan checks pair length,
a minimum of three points and a simple closed perimeter after Float conversion.
An `rstar` spatial index selects edges with intersecting bounding boxes.
The index stores `geo` line segments. Their intersection and point membership
tests include collinear containment. The same robust orientation kernel
checks adjacent edges and determines winding. The first
intersecting pair in declaration order determines both diagnostic spans,
regardless of the order in which the index returns candidates.
The mesh closes a `geo::LineString` and normalizes it to counterclockwise
winding while retaining the first point. Walls follow the closed ring.
Both caps omit the repeated endpoint. Their UVs use the XZ bounds from
`rstar::AABB`, with extents computed in double precision. Spade computes
a constrained Delaunay triangulation with each rim segment fixed, including
collinear segments. Only interior faces are used. Both caps share this
triangulation and every wall has a separate flat quad. The triangulator
receives coordinates scaled by 128 in double precision to include the
smallest nonzero Float. Only indices are taken from the result. The UV seam starts
at the first point. The sides use the upper half in proportion to edge length,
the bottom the lower left quarter and the top the lower right.

Spheres, capsules, tori and cylinder sides use smooth normals by default.
With `smooth_faces: false` each triangle uses its outward normal computed
in `f64` from the rounded mesh positions. The sphere, capsule and torus
meshes split triangle corners, retaining the same positions and UVs.

[Cylinder meshes](../../crates/puppet-core/src/mesh/cylinder.rs) have a
vertical Y axis and ends at ±half the height. Each nonzero end has a closed
triangle fan with a constant ±Y normal. Smooth side normals follow the
radial direction and the slope between the rims. Each cone tip uses the
angular midpoint of its sector. In flat mode each side triangle uses its
rim edge as the first vector of the cross product. Two triangles share
vertices only when their stored normals agree.
Two rings produce four triangles per segment, including both caps. A zero
radius replaces one ring with a tip, leaving two triangles per segment.
The [tower example](../../examples/cylinder.puppet) combines a box, a
tapered base, a straight cylinder and a cone.

[Spheres and capsules](../../crates/puppet-core/src/mesh/round.rs) share
a ring layout with one copy of each pole per sector. Each hemisphere spans
`ceil(segments / 4)` latitude bands. The hemisphere centers lie on Y at
±(half the height − radius). When the centers coincide, both halves share
one equator and the result is a sphere. Otherwise the mesh connects two
equators with a straight section. Smooth normals point away from the corresponding
hemisphere center and meet continuously at the equators.

## Texture coordinates

Positions and normals use `Vec3`, while texture coordinates use `Vec2`.
Each index addresses the same entry in `Mesh::positions`, `normals` and
`uvs`. The [UV layouts](../../book/src/uv.md) use a unit square with the
origin at the top left. Generation is independent of materials and node
transforms. A plane uses the whole square and a box projects its six faces
onto a 3 × 2 grid. The cylinder side uses the upper half and the ends each
have a reserved quarter, even if one end is a tip.

Round surfaces split the back seam so adjacent sectors use U = 0 and U = 1
at identical positions. Each pole or cone tip uses the midpoint of its sector.
Spheres and capsules measure V along the meridian from the top pole. The
calculation uses `f64` arc lengths before converting to `f32` UVs.
At extreme aspect ratios a latitude step is at least the gap between
1 and its preceding `f32`, keeping the bottom row distinct from the pole.
At equal height and diameter both shapes still generate identical meshes.

A [torus](../../examples/torus.puppet) sweeps a circle of diameter
`radius_outer - radius_inner` around Y. Its profile has
`4 × ceil(segments / 8)` sides. The surface shares ring construction
and indexing with spheres. U wraps at the back and V wraps at the inner wall.

Run `cargo test -p puppet-core` for registry, validation, lowering and mesh tests.
