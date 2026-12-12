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

## Diagnostics

[`BakeError`](../../crates/puppet-cli/src/error.rs) maps file failures,
including writer failures during export, to `P006`. Encoding and size
failures use `P007`. Both use the same `error[Pnnn]` header as source
diagnostics. The following lines show `path` and an optional `cause`, or
both `input` and `output` for a path conflict. The CLI preserves the original
errors through `Error::source`.

Each coded diagnostic includes a help link to its section of the
[error catalog](../../book/src/errors.md), such as
[`P006`](https://ya7on.github.io/puppet/errors.html#p006). The URL follows
the suggested fix on a separate line. Both `puppet --help` and
`puppet bake --help` link to the catalog index.

Source errors retain their Ariadne reports. For a mistyped reference the
header points to the use, and the excerpt also marks the target declaration.
A file containing only materials points to the first `Material` keyword.
Argument errors use clap's
usage messages. Viewer launch warnings have no diagnostic code. A failure
to write a diagnostic or warning to stderr leaves the bake status unchanged.

Run `cargo test -p puppet-cli` to execute the [integration tests](../../crates/puppet-cli/tests/bake.rs).
