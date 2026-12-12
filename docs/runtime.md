# Runtime behavior

The [CLI](puppet-cli/README.md) and [parser](puppet-parser/README.md) run independently.

## CLI

1. `puppet bake` looks for an input path in the command-line arguments and then
   in `PUPPET_INPUT`. If neither supplies a path, the CLI reports an error and exits.
2. If a path is available, the CLI prints it and exits. It does not read the file,
   call the parser, or write a `.glb` file.

## Parser

The lexer attaches byte ranges to tokens. The parser consumes the token stream
and produces an ordered tree of blocks, properties, and values. On failure the
caller receives diagnostics and can render them against the original text.

## Scene construction

[puppet-core](puppet-core/README.md) collects names before checking block schemas.
It reports multiple semantic problems together and returns no partial scene on
failure. On success, meshing replaces each primitive with local-space triangles
and preserves the node name and translation.

## Export

[puppet-gltf](puppet-gltf/README.md) encodes the meshes into a single binary
buffer. It writes the default scene, nodes, mesh descriptions, and geometry
as a GLB stream to the caller's writer.
