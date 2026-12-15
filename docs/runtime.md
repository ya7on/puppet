# Runtime behavior

## Compiling a document

1. [puppet-cli](puppet-cli/README.md) resolves the input path, then reads the
   source as UTF-8. Explicit arguments override environment variables.
2. [puppet-parser](puppet-parser/README.md) tokenizes the text, attaches byte ranges,
   decodes quoted strings, rejects malformed numbers such as `1height` and malformed colors such as
   `#FFF` with `P001`, then builds an ordered AST of
   blocks, properties and top-level constants. Numeric literals retain their exact spelling.
   Arithmetic operators carry byte spans and use standard precedence.
   Square brackets delimit arrays. Missing or misplaced commas between
   elements and combined array, block and parenthesis nesting beyond 32 levels produce `P001`.
3. [puppet-core](puppet-core/README.md) resolves built-in inheritance on first
   use, validates constraints and typed defaults, and checks that each registered
   class has a conversion that handles all its properties. Later compilations
   reuse the registry and conversions.
   The first pass visits all blocks in depth-first source order, assigns
   instance IDs and collects object and constant names in one file-wide table.
   An iterative traversal evaluates all constants, including unused ones,
   and caches each result or failure. Cycles give P005 at the closing use.
   The second pass
   checks each block's class and properties, recording child IDs separately.
   Lookup is case-sensitive. Any registered class can start a block.
   An unknown class such as `box` produces `P003`. Puppet still checks its
   child declarations independently. The validator reads `true` and `false` as booleans in Bool slots.
   It evaluates numeric expressions, converts literals and
   consults the symbol table for references. A reference resolves to an
   instance ID when the target has the declared type or a subclass. Missing
   targets and type mismatches produce `P005`. The validator applies general
   constraints in declaration order to each converted value. For each argument that
   passes, the bound class plan runs its geometry checks before HIR insertion.
   Widths, heights and depths must remain positive when halved.
   A prism accepts a ridge fraction from 0 to 1 and defaults to 0.5.
   Argument errors keep their source order alongside other property errors.
   Omission of a required property produces `P004`.
   An omitted optional slot stays empty and a defaulted slot takes its
   declared value. Invalid explicit values produce `P005` and count as present.
   Before insertion into the tree, the plan checks relationships between
   available arguments. A cylinder needs at least one positive radius and
   each positive radius must preserve the requested number of sectors.
   Each ring is checked independently when its radius and segment count
   are valid, even if the other radius is missing or invalid.
   A capsule must be at least as tall as its diameter. A positive
   straight section must survive rounding the half-height. Spheres and capsules
   require distinct ring heights and sectors after rounding to mesh coordinates.
   A torus needs a positive inner radius below its outer radius. Adjacent
   rings must retain distinct radii and heights, and each must keep its sectors.
   Polygon outlines must have at least three pairs of Float coordinates.
   Validation rejects coincident corners, overlapping edges and intersections
   after rounding, including on the implicit closing edge.
   A complete file needs a Model or Texture declaration. A missing export produces
   P004 on the first class keyword or the start of an empty file.
   A plain Resource requires a relative output string and reserves no destination.
   All tracks are checked against their targets after reference resolution.
   Any-valued key elements retain concrete types. Only numeric components of
   local transforms can be animated. The motion compiler rejects empty lists,
   malformed keys, non-increasing or negative times, conflicting axes and
   intervals that cannot be sampled within the supported limits. It validates
   the optional outgoing mode on each non-final key. It merges the time grids
   of selected axes and samples eased intervals before subdividing rotations.
   Each rotation step uses its stored Float time to interpolate angles.
   If even the next representable time exceeds the angular step limit,
   validation reports P005. The sampler tracks the previous key and the
   interval step count for both commands. Only `bake` collects the generated
   keys and reuses them during scene construction.
   Lint rules run only after validation succeeds. Each material at any depth without a
   resolved reference produces one `W001`, including anonymous materials.
   Both commands print warnings in source order to stderr. Warnings leave
   the exit status and stdout unchanged.
   Valid texture paths are nonempty quoted strings. Both commands resolve
   maps against PNG destinations relative to the source directory, including
   those on unused materials. A symbolic link to a declared output works
   before the first bake. A generated map supplies its declared dimensions.
   An existing file at that output is never decoded. The texture cache
   decodes each distinct external path once. Missing or invalid external
   images and mismatched metallic and roughness dimensions
   give `P006` before output directory creation.
   The texture graph checks all branches for cycles before rendering,
   including nodes without an output. The closing input gets P005.
   TextureNode and Noise sample black. Blend passes through its first
   input and checks both references. Mix defaults to equal shares.
   Model inputs must contain geometry. Every selected animation is unique
   within its list and targets only nodes inside the selected subtree.
   Both commands validate source-relative output paths. On Windows this
   excludes drive-relative paths such as `C:part.glb`. Check resolves
   existing path prefixes without creating missing directories or files.
   It then prints `OK` to stdout and exits successfully.
4. Only `bake` continues. The CLI creates all output directories and
   checks destinations against the source, external maps and each other.
   Each writer receives a temporary file beside its destination.
   The CLI renders each Texture with [puppet-texture](puppet-texture/README.md)
   and stages the PNG. It supplies referenced RGB8 buffers to the texture
   cache without reading back PNGs. A file with only texture outputs skips
   scene construction. The CLI lowers each Model input separately
   into a scene. Each shape becomes a geometry node and every `Spatial`
   becomes a meshless node. Both use the nearest enclosing spatial node as
   their parent. Other declarations pass that parent on to their children.
   Lowering groups position, rotation and scale into XYZ triples on the node.
   The scene builder resolves pending channel targets to node IDs after
   traversal and fills unanimated axes from their local defaults or overrides.
   Omitted components default to zero for position and rotation and one
   for scale. Material defaults are white, metallic 0 and roughness 1.
   A metallic map changes only an omitted metallic factor to 1.
   The first use of each material reserves its scene index. Shapes without
   a reference share one index for the unnamed default. After traversal
   the builder fills the material table in first-use order.
   Library callers can also select a named subtree and a sequence of clips
   from an analysis. Each selected target must lie within the root's
   depth-first declaration interval. This preserves local transforms
   and excludes ancestors. Model export uses the same membership rule.
   The mesh stage converts primitives to
   local-space triangles while preserving names, hierarchy, local transforms and material IDs.
   Polygon meshes triangulate the local XZ outline and connect the caps
   at ±half the height with flat sides.
   Spheres, capsules, cylinders and tori default to smooth shading.
   Setting `smooth_faces: false` gives each triangle a flat normal.
   Cylinder caps always have separate flat normals.
   Circular rings start at local −Z and advance toward −X. The mesh assigns
   a UV pair to each vertex and splits vertices at seams and poles.
5. [puppet-gltf](puppet-gltf/README.md) builds a typed glTF document and packs
   the mesh data, including `TEXCOORD_0`, into one aligned binary buffer. Only roots enter the scene list.
   Nodes link their children by index and carry local translation,
   a rotation quaternion converted from intrinsic YXZ degrees and scale.
   Each mesh primitive references its material by index. The exporter
   converts opaque albedo to linear RGB and copies both surface factors.
   It embeds used albedo maps and packed roughness and metallic pairs
   as PNGs with distinct, aligned buffer views. Shared maps reuse indices.
   It writes each animation's LINEAR samplers after the meshes, using
   scalar seconds and local XYZ vectors or XYZW quaternions.
   The exporter serializes the document, checks the padded GLB size, and
   writes both chunks to the temporary file.
6. After all exports succeed the CLI publishes the temporary files in
   PNG then GLB order, preserving declaration order within each group.
   It prints one path per line.
7. With `--open` and at least one model, the CLI passes the first absolute GLB path to the system's default
   application without waiting for the viewer to close.

## Failure behavior

When printing a successful result, both `check` and `bake` ignore a broken
pipe and warn on stderr for other stdout errors. The exit code stays at `0`.

Invalid arguments stop processing before file access. Lexical and syntax errors
stop processing before semantic analysis. The semantic stage collects independent
errors and returns no partial scene. Duplicate name diagnostics come first.
An unknown class produces `P003`. Its own properties have no schema to
check. Nested blocks still receive independent diagnostics.
The CLI passes all source diagnostics to
`puppet_parser::write_diagnostics`, which indexes the original text once and renders
each report in order with Ariadne. The header identifies the class
(`P001` through `P005` for errors or `W001` for unused materials). Labels, help
and optional notes explain the diagnostic.
Unknown properties list the class's inherited and local parameters.
When a reference has the wrong type, the header points to the use and
the excerpt labels the target declaration with its actual class, even for
forward references. Only duplicates use `first declared here`.

File (`P006`) and export (`P007`) diagnostics go to stderr with the affected
path, any underlying cause and a suggested fix. Writer failures use `P006`.
Encoding failures and the GLB size limit share `P007` with distinct messages.
A preparation or encoding error discards all temporary files. If a final
rename fails, previous successful renames remain. Neither failure prints
paths or opens the viewer.
Each coded diagnostic prints its Puppet Book link below the suggested fix.
The CLI constructs the URL locally and preserves the command status even if
writing to stderr fails.

If the system reports a launch error, the CLI warns on stderr and still exits
with code `0`. It cannot detect viewer errors after the system accepts the request.

## CPU texture library

[puppet-texture](puppet-texture/README.md) can also run independently.
Construct a size and noise source before allocating pixels. Rendering
evaluates contributing nodes in dependency order at normalized pixel centers.
Inputs with zero weight still undergo validation and can be skipped during sampling.
Each Mix combines floating point values. Rendering quantizes only the final result
to RGB8. Encoding borrows that buffer and writes the PNG header, image
data and end marker. It returns errors from all three stages and the
final flush. The caller owns the stream.
