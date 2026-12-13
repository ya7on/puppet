# The bake command

`bake` reads one UTF-8 file. It writes each [Texture](texture.md) to a PNG,
then writes each declared [Model](model.md)
to its own binary glTF 2.0 file. Each GLB embeds the [textures](material.md#texture-files)
used by its meshes and the selected [animations](animation.md).
A map that matches a [generated PNG](material.md#generate-a-map-in-the-same-file)
uses the new pixels in the same bake. Use [check](check.md) for validation
without writing files.

```text
puppet bake [--open] <INPUT>
```

## Choose the input and output

Pass an input path or set `PUPPET_INPUT`. A command-line path takes precedence.
Each [output](resource.md#output) is relative to the source file. Run this
example from the repository root to create `examples/cube.glb`.

```sh
cargo run -- bake examples/cube.puppet
```

To change the destination, edit the `Model` block in the file. For example,
`output: "parts/cube.glb"` writes to `examples/parts/cube.glb`.
Puppet creates missing directories and checks for conflicts with the
source, external images and other outputs. See [P006](errors.md#p006).

**A successful bake replaces existing files.** Puppet prepares every output
before replacing any files. An encoding failure preserves previous outputs.
The final replacements happen individually. If the operating system rejects
one of them, earlier replacements remain in place.

## Open the model after baking

Use `--open` to open the saved file in the default application for `.glb` files.

```sh
cargo run -- bake --open examples/cube.puppet
```

Puppet prints one path per line, PNGs first, then GLBs. Each group keeps
declaration order. With `--open` Puppet asks the operating system to open
the first model. In a texture-only file this flag has no effect.
It does not wait for you to close the viewer. A failed bake never opens an
older model.

If the system reports a launch error, Puppet prints a warning to standard error.
The model is still saved and the exit code is `0`. If the file opens in the
wrong application, set your preferred glTF viewer as the default for `.glb` files.

## Check the result

| Exit code | Meaning |
| --- | --- |
| `0` | Success. Puppet saved all outputs and tried to print their paths to standard output. |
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

Within the selected subtree the GLB preserves each [spatial group](spatial.md) and shape as a node.
Only shapes have meshes. The nearest enclosing shape or spatial group
becomes the parent. Nodes keep their local transforms and sibling order.
See the [character example](hierarchy.md) for a complete scene tree.
