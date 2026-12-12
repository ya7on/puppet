# puppet-cli

The `puppet` executable uses `clap` in [main.rs](../../crates/puppet-cli/src/main.rs)
to dispatch commands. [bake.rs](../../crates/puppet-cli/src/bake.rs) connects the
parser, scene builder and exporter and handles file I/O.

## `puppet bake [--open] <INPUT> [-o <OUTPUT>]`

| Argument | Environment fallback | If both are absent |
| --- | --- | --- |
| `INPUT` | `PUPPET_INPUT` | Usage error |
| `-o`, `--output` | `PUPPET_OUTPUT` | Replace the input extension with `.glb` |
| `--open` | None | Save without opening |

Run from the repository root with a UTF-8 source file.

```sh
cargo run -- bake --open examples/box.puppet -o target/box.glb
```

The command creates missing output directories before comparing the canonical
paths of the source and any existing destination. This lets the CLI detect
paths such as `new/../input.puppet` that resolve to the source only after
directory creation. If the paths match, the command exits with code `1`.
Otherwise, it writes a temporary file in the destination directory and
replaces the destination only after a successful export.

After saving, the CLI writes the path to stdout. It ignores a broken pipe and
warns on other stdout errors. With `--open`, it then calls `open::that_detached`
even if printing failed. The operating system chooses the application. A launch error produces
a warning on stderr and leaves the successful exit code unchanged.

| Exit code | Meaning |
| --- | --- |
| `0` | Success. The model was saved. |
| `1` | Source, file I/O, or export error. Diagnostics go to stderr. |
| `2` | Invalid command-line arguments. |

Run `cargo test -p puppet-cli` to execute the [integration tests](../../crates/puppet-cli/tests/bake.rs).
