# Runtime behavior

## Compiling a model

1. [puppet-cli](puppet-cli/README.md) resolves input and output paths, then reads the
   source as UTF-8. Explicit arguments override environment variables.
2. [puppet-parser](puppet-parser/README.md) tokenizes the text, attaches byte ranges,
   and builds an ordered AST of blocks, properties and values.
3. [puppet-core](puppet-core/README.md) collects names and checks each block against
   its schema. A valid document produces a typed scene. The mesh stage converts
   primitives to local-space triangles while preserving names and translations.
4. [puppet-gltf](puppet-gltf/README.md) encodes the scene and its geometry as a GLB
   with an embedded binary buffer. The CLI writes to a temporary file alongside
   the destination, then renames it and prints the output path.

## Failure behavior

Invalid arguments stop processing before file access. Lexical and syntax errors
stop processing before semantic analysis. The semantic stage collects independent
errors and returns no partial scene. The CLI renders source diagnostics with
Ariadne against the original text and reports file errors with the affected path.
A failed compilation leaves any previous output intact.
