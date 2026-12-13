# puppet-cli

The `puppet` executable uses `clap` in [main.rs](../../crates/puppet-cli/src/main.rs)
to dispatch commands. Both commands use `with_document` to read UTF-8 source,
parse it and render diagnostics. The `check` command calls
`puppet_core::check_with_textures` to get warnings and texture paths while
validating animation samples without collecting them. Only `bake` uses `analyze` and builds the selected scenes.

Both commands call [assets.rs](../../crates/puppet-cli/src/assets.rs) to
resolve material paths relative to the source directory. A matching PNG
output takes precedence over stale data. The lookup resolves existing
parent aliases, retains the leaf name for a symlink being replaced, and
follows material links one at a time. Each entry is matched against
declared destinations before following the next link, even if the final
PNG is missing. Cycles and unmatched links go through the external image
loader. Use identical spellings for missing names, including case.
Only external inputs are read and protected by canonical path.
Missing external files, invalid PNG
or JPEG data and mismatched scalar map dimensions give `P006`.
`puppet_gltf::Textures::prepare` uses the declared dimensions for generated maps.
After each PNG is staged, `Maps::supply` shares its RGB buffer across all
matching path spellings. Unreferenced buffers are dropped immediately.
[bake.rs](../../crates/puppet-cli/src/bake.rs)
handles PNG generation, mesh generation, GLB export and launching the viewer.
[output.rs](../../crates/puppet-cli/src/output.rs) resolves source-relative
paths and stages an ordered batch of outputs. Each Texture supplies one PNG and each Model one GLB.
A plain Resource contributes no path to this batch. Parent directories are created before checking the destinations for
aliases and conflicts. When several names share a directory, an isolated
temporary directory on that volume detects case and Unicode aliases even
for missing files. Staging closes each temporary file before starting the
next writer. On a writer failure every temporary file is discarded and
created directories may remain. Publication starts only after all writers
succeed. Each rename is atomic. A failed rename leaves earlier renames in place.

## `puppet check <INPUT>`

```sh
cargo run -- check examples/box.puppet
```

An explicit input path overrides `PUPPET_INPUT`. On success, `check` prints
`OK` to stdout and exits with code `0`. Input or source errors go to stderr
with exit code `1`. Invalid arguments, including a missing input, give code `2`.
The command checks output paths against inputs and each other without creating directories or building a scene. It validates texture recipes without rendering.

## `puppet bake [--open] <INPUT>`

| Argument | Environment fallback | If both are absent |
| --- | --- | --- |
| `INPUT` | `PUPPET_INPUT` | Usage error |
| `--open` | None | Save without opening |

Run from the repository root with a UTF-8 source file.

```sh
cargo run -- bake --open examples/box.puppet
```

The command creates missing output directories before comparing the canonical
paths of the source and external textures with any existing destination. This lets the CLI detect
paths such as `new/../input.puppet` that resolve to the source only after
directory creation. If the destination matches any input, the command exits with code `1`.
Otherwise, it writes a temporary file in the destination directory and
replaces the destination only after a successful export.

Resource output paths are relative to the input directory. The CLI stages PNGs
first, then GLBs, in declaration order within each group. After saving all
outputs it prints paths in the same order. A texture-only file skips the viewer.
With `--open`, it then calls `open::that_detached` for the first model
even if printing failed. The operating system chooses the application. A launch error produces
a warning on stderr and leaves the successful exit code unchanged.

| Exit code | Meaning |
| --- | --- |
| `0` | Success. All outputs were saved. |
| `1` | Source, file I/O, or export error. Diagnostics go to stderr. |
| `2` | Invalid command-line arguments. |

## Diagnostics

Both commands print lint warnings to stderr before reporting success or
starting export. Each unused material produces one `warning[W001]`.
Warnings do not change the exit status or the result on stdout.

Both commands call `print_success` to write their result to stdout. It
ignores a broken pipe and warns on stderr for other write errors. Neither
case changes the successful exit status.

[`CliError`](../../crates/puppet-cli/src/error.rs) maps file failures,
including writer failures during export, to `P006`. Encoding and size
failures use `P007`. Both use the same `error[Pnnn]` header as source
diagnostics. The following lines show `path` and an optional `cause`, or
both `input` and `output` for a path conflict. The CLI preserves the original
errors through `Error::source`.

Each coded diagnostic includes a help link to its section of the
[diagnostic catalog](../../book/src/errors.md), such as
[`P006`](https://ya7on.github.io/puppet/errors.html#p006). The URL follows
the suggested fix on a separate line. The top-level help and both subcommands'
help link to the catalog index.

Source errors retain their Ariadne reports. For a mistyped reference the
header points to the use, and the excerpt also marks the target declaration.
A nonempty source without an export points to the first class keyword.
The output preserves the hierarchy of spatial groups and shapes.
Both commands validate explicit animation references and key values. Only
`bake` writes the animations to the GLB. Playback belongs to the viewer.
Argument errors use clap's
usage messages. Viewer launch warnings have no diagnostic code. A failure
to write a diagnostic or warning to stderr leaves the command status unchanged.

Run `cargo test -p puppet-cli` to execute the [integration tests](../../crates/puppet-cli/tests/).
The [GLB golden tests](../development.md#glb-golden-tests) check the exact
bytes produced by `puppet bake` for a set of reference models.
