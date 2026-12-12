# Puppet architecture

The root [Cargo.toml](../Cargo.toml) defines the Rust workspace and dependency versions.

| Crate | Responsibility |
| --- | --- |
| [puppet-cli](puppet-cli/README.md) | Resolves paths, drives compilation, prints diagnostics, publishes the output file and optionally opens it. |
| [puppet-parser](puppet-parser/README.md) | Tokenizes source text, builds a generic AST, and renders source diagnostics. |
| [puppet-core](puppet-core/README.md) | Checks names and block schemas, builds a typed scene, and generates triangle meshes. |
| [puppet-gltf](puppet-gltf/README.md) | Encodes meshed scenes as self-contained GLB files. |

The CLI calls each stage through its typed API. The parser owns source spans and preserves syntax, including duplicate properties.
The core crate depends on the parser and owns the meaning of block types. Only
validated scenes can be converted to meshes. The exporter maps `Scene<Mesh>`
to a typed `gltf::json::Root` and an embedded buffer. It writes the GLB to a
caller-supplied stream without interpreting Puppet block types. Only the CLI
accesses files.

[`DiagnosticCode`](../crates/puppet-parser/src/diagnostics.rs) defines the
seven public error classes. Use the most relevant class for a new validation
rule and describe its specific failure in the message, label and help text.
The parser and core report source errors through `Diagnostic` with byte spans.
The exporter returns `ExportError` to distinguish encoding, size and writer
failures. The CLI maps these and filesystem errors to diagnostic codes in
[`BakeError`](../crates/puppet-cli/src/error.rs) and adds the relevant paths.

See [runtime behavior](runtime.md) for the execution order.
