# Puppet architecture

Puppet is a Rust workspace for building 3D models from Puppet source files.
The root [Cargo.toml](../Cargo.toml) defines workspace members and dependency versions.

## Crate responsibilities

| Crate | Responsibility |
| --- | --- |
| [puppet-cli](puppet-cli/README.md) | Builds the `puppet` executable, reads arguments and environment variables, and dispatches commands. |
| [puppet-parser](puppet-parser/README.md) | Parses source text and renders syntax errors. |

The crates are independent. The parser takes source text as `&str` and writes
diagnostics to any type that implements `Write`. The caller chooses how to load
the source and where to send diagnostics.

## Planned compilation pipeline

The CLI will read `.puppet` files and pass the source text to the parser.
Two additional crates are planned. `puppet-core` will handle semantic analysis
and scene construction. `puppet-gltf` will export the scene as a `.glb` file.

See [runtime behavior](runtime.md) for what the CLI and parser do today.
