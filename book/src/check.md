# The check command

Use `check` to find errors and warnings without writing a GLB or PNG.
Puppet checks texture inputs and dimensions without rendering any pixels.

```text
puppet check <INPUT>
```

From the repository root, try checking the red cube.

```sh
cargo run -- check examples/red_cube.puppet
```

Puppet reads one UTF-8 source file and checks all declared
[maps](material.md#texture-files), including their dimensions. For a generated
map Puppet uses its declared dimensions and ignores any old PNG at that path.
You can supply the input path through `PUPPET_INPUT`
when you omit the argument. An explicit path takes precedence.

| Exit code | Result |
| --- | --- |
| `0` | The source passed. Puppet prints `OK` to standard output. |
| `1` | Puppet could not read the file or found [source errors](errors.md). |
| `2` | The input path is missing or the arguments are invalid. |

An [unused material](errors.md#w001) produces `warning[W001]` on standard
error. A valid file still prints `OK` on standard output and exits with code
`0`. If the source has errors, fix them first and rerun `check` to see warnings.

If the receiving program closes its pipe early, Puppet finishes silently.
Other errors printing `OK` produce a warning on standard error. In both
cases the check still exits with code `0`.

On failure, read the messages on standard error. Standard output stays empty.
You get the same checks for syntax, properties, references, animation keys and shape
dimensions as with [`bake`](bake.md). For example, try
`puppet check examples/jump.puppet` from the repository root. Puppet checks
the intermediate animation samples as it generates them, so a long turn
does not require storing every frame. Both commands check output names and detect
conflicts with inputs. Only `bake` creates directories, tests names on the
destination volume, generates meshes and publishes files.
