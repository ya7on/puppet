# The bake command

`bake` reads one UTF-8 source file and writes a self-contained binary glTF
2.0 model. The commands below use Cargo from the repository root. If the
`puppet` executable is on your path, replace `cargo run --` with `puppet`.

```text
puppet bake <INPUT> [-o <OUTPUT>]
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

Puppet creates missing output directories. A successful bake **replaces an
existing output file**. Puppet refuses to overwrite the source itself.
If the bake fails, any previous output remains in place.

## Check the result

| Exit code | Meaning |
| --- | --- |
| `0` | Success. A bake prints the output path to standard output. |
| `1` | A [source, file or export error](errors.md) prevented the bake. |
| `2` | Invalid or missing command-line arguments. |

Errors go to standard error. For command help or the installed version, run
one of the following commands.

```sh
cargo run -- --help
cargo run -- bake --help
cargo run -- --version
```
