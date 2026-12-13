# The bake command

`bake` reads one UTF-8 source file and writes a self-contained binary glTF
2.0 model with [UV coordinates](uv.md) on every mesh. It embeds the
[texture files](material.md#texture-files) used by the model. Each [animation](animation.md) becomes a separate animation in the same GLB. To validate the source without writing a file, use [`check`](check.md).

The commands below use Cargo from the repository root. If the
`puppet` executable is on your path, replace `cargo run --` with `puppet`.

```text
puppet bake [--open] <INPUT> [-o <OUTPUT>]
```

## Choose the input and output

| Command-line argument | Environment variable | If neither is set |
| --- | --- | --- |
| `<INPUT>` | `PUPPET_INPUT` | The command reports a usage error. |
| `-o <OUTPUT>` or `--output <OUTPUT>` | `PUPPET_OUTPUT` | The input extension changes to `.glb` in the same directory. |

Puppet resolves each path independently. A command-line argument takes
precedence over its environment variable. You can use absolute paths or
paths relative to the current working directory. Quote paths containing
spaces.

With no output override, this writes `examples/cube.glb`.

```sh
cargo run -- bake examples/cube.puppet
```

To write to another directory, include the output filename.

```sh
cargo run -- bake examples/box.puppet --output "output/my tower.glb"
```

In a POSIX shell you can supply both paths for a single invocation.

```sh
PUPPET_INPUT=examples/cube.puppet PUPPET_OUTPUT=output/cube.glb cargo run -- bake
```

Puppet creates missing output directories before checking whether the output
path points to the source or any declared texture. For example, if the input is `input.puppet` and
the output is `new/../input.puppet`, Puppet reports [`P006`](errors.md#p006)
and exits with code `1`. The source stays unchanged. The `new` directory may
remain on disk.

A successful bake **replaces an existing output file**. If the bake fails,
any previous output remains in place.

## Open the model after baking

Use `--open` to open the saved file in the default application for `.glb` files.

```sh
cargo run -- bake --open examples/cube.puppet
```

Puppet prints the output path and asks the operating system to open that file.
It does not wait for you to close the viewer. A failed bake never opens an
older model.

If the system reports a launch error, Puppet prints a warning to standard error.
The model is still saved and the exit code is `0`. If the file opens in the
wrong application, set your preferred glTF viewer as the default for `.glb` files.

## Check the result

| Exit code | Meaning |
| --- | --- |
| `0` | Success. Puppet saved the model and tried to print its path to standard output. |
| `1` | A [source, file or export error](errors.md) prevented the bake. |
| `2` | Invalid or missing command-line arguments. |

Like `check`, `bake` reports [unused materials](errors.md#w001) on standard
error. Puppet leaves those materials out of the GLB and continues the bake.
The output path still goes to standard output on success.

If the receiving program closes its pipe early, Puppet finishes silently.
Other errors printing the path produce a warning. In either case the saved
model, the success status and any `--open` request are preserved.

On failure, standard output stays empty. Each bake diagnostic on standard
error has a header such as `error[P006]`. The [code](errors.md#look-up-a-code)
identifies the class of problem. The help line suggests a fix and links
directly to the matching section of the diagnostic catalog. If the program
reading standard error closes its pipe, the exit code still reflects
the outcome of the bake.

Both help commands link to the full diagnostic catalog. Use `--version` to check
the installed version.

```sh
cargo run -- --help
cargo run -- bake --help
cargo run -- --version
```

## Scene hierarchy

The GLB preserves each [spatial group](spatial.md) and shape as a node.
Only shapes have meshes. The nearest enclosing shape or spatial group
becomes the parent. Nodes keep their local transforms and sibling order.
See the [character example](hierarchy.md) for a complete scene tree.
