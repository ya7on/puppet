# Puppet architecture

The root [Cargo.toml](../Cargo.toml) defines the Rust workspace and dependency versions.

| Crate | Responsibility |
| --- | --- |
| [puppet-cli](puppet-cli/README.md) | Builds the `puppet` executable and handles arguments and environment variables. |
| [puppet-parser](puppet-parser/README.md) | Tokenizes source text, builds a generic AST, and renders source diagnostics. |
| [puppet-core](puppet-core/README.md) | Checks names and block schemas, builds a typed scene, and generates triangle meshes. |
| [puppet-gltf](puppet-gltf/README.md) | Encodes meshed scenes as self-contained GLB files. |

The parser owns source spans and preserves syntax, including duplicate properties.
The core crate depends on the parser and owns the meaning of block types. Only
validated scenes can be converted to meshes. Neither crate performs file I/O.

See [runtime behavior](runtime.md) for the execution order.
