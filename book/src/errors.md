# Troubleshooting

## Read a source error

Each code identifies a class of problems. The message explains what went
wrong, the label points to the relevant text and the help line suggests a
fix. A note can explain a constraint such as the numeric range of GLB.

Suppose `post.puppet` contains this box.

```text
box post {
    size: [1, -2, 1]
}
```

Puppet reports an invalid value.

```text
error[P005]: Box dimensions must be positive
   ╭─[ post.puppet:2:15 ]
   │
 2 │     size: [1, -2, 1]
   │               ─┬
   │                ╰── expected a positive number
   │
   │ Help: Use a positive size and change 'position' to move the box.
───╯
```

Line 2, column 15 points to the minus sign. To place the post below ground,
give it a positive height and move its center down by half that height.

```puppet
box post {
    size: [1, 2, 1]
    position: [0, -1, 0]
}
```

A two-component size such as `[1, 2]` also produces `P005`. In that case the
label says `expected 3 components, found 2`. Supply the missing depth.

Fix syntax errors first and bake again. Once Puppet can read the structure,
it can report several property errors in one run. For a duplicate name or
property, the header points to the repeated declaration. The same excerpt
marks the original with `first declared here`.

## Look up a code

| Code | Class | What to check |
| --- | --- | --- |
| `P001` | Invalid syntax | Check [numbers, punctuation and delimiters](syntax.md). Braces and brackets can nest up to 32 levels combined. |
| `P002` | Duplicate declaration | Rename a repeated box or omit its name. Keep one declaration of each property per box. |
| `P003` | Invalid structure | Use top-level [box](box.md) blocks with only `size` and `position` properties. |
| `P004` | Missing declaration | Provide at least one box and give each box a `size`. Comments alone leave the model empty. |
| `P005` | Invalid value | Supply three numeric components. Check [coordinate limits](box.md#limits-and-export) and make sure each dimension stays positive when halved. |
| `P006` | File error | Check [paths, encoding, permissions and free space](#check-files-and-paths). |
| `P007` | Export error | Check the [encoding failure or size limit](#check-glb-export). |

## Check files and paths

A file error identifies the affected path and includes any underlying cause.
The wording of a system error can vary by operating system.

```text
error[P006]: Cannot read input file
  path: missing.puppet
  cause: No such file or directory (os error 2)
  help: Check the input path and read permissions.
```

Two paths can lead to the same file. In this case Puppet shows both paths.

```text
error[P006]: Output would overwrite the source file
  input: input.puppet
  output: new/../input.puppet
  help: Choose a different output path with --output.
```

- Save the source as UTF-8 text. If you omitted a command-line path, check
  `PUPPET_INPUT` and `PUPPET_OUTPUT`.
- For path resolution failures, check directory access and circular symbolic links.
- Include an output filename. Check that the parent directories are writable
  and the destination has enough free space. A failed write during export
  also produces `P006`.

## Check GLB export

If the complete GLB exceeds the 32-bit length limit, reduce the number of
boxes or split the scene into smaller files. For an encoding failure, read
the reported cause. If it persists, report the error with the smallest
model that reproduces it.

A failed bake leaves any previous model intact. If a viewer still shows
the old model, check the [exit code](bake.md#check-the-result), then reopen
the exact path printed by a successful bake.
