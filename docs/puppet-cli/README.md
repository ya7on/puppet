# puppet-cli

The `puppet` executable uses `clap` in [main.rs](../../crates/puppet-cli/src/main.rs)
to dispatch commands. [bake.rs](../../crates/puppet-cli/src/bake.rs) connects the
parser, scene builder and exporter and handles file I/O.

## `puppet bake <INPUT> [-o <OUTPUT>]`

| Argument | Environment fallback | If both are absent |
| --- | --- | --- |
| `INPUT` | `PUPPET_INPUT` | Usage error |
| `-o`, `--output` | `PUPPET_OUTPUT` | Replace the input extension with `.glb` |

Run from the repository root with a UTF-8 source file.

```sh
cargo run -- bake examples/box.puppet -o target/box.glb
```

The command creates missing output directories and writes a temporary file in
the destination directory. It replaces the destination only after a successful
export and refuses to overwrite the source file.

| Exit code | Meaning |
| --- | --- |
| `0` | Success. The output path is printed to stdout. |
| `1` | Source, file I/O, or export error. Diagnostics go to stderr. |
| `2` | Invalid command-line arguments. |

Run `cargo test -p puppet-cli` to execute the [integration tests](../../crates/puppet-cli/tests/bake.rs).
