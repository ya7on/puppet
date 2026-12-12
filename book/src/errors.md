# Troubleshooting

Each bake diagnostic links to its section on this page. The code identifies
a class of problems. Read the message and the help line for the specific fix.

## Look up a code

| Code | Class | Examples |
| --- | --- | --- |
| [`P001`](#P001) | Invalid syntax | Unexpected character, missing delimiter, excessive nesting |
| [`P002`](#P002) | Duplicate declaration | Repeated name or property |
| [`P003`](#P003) | Invalid structure | Unknown or nested block, unknown property |
| [`P004`](#P004) | Missing declaration | Empty model or missing size |
| [`P005`](#P005) | Invalid value | Wrong vector length, invalid coordinate or dimension |
| [`P006`](#P006) | File error | Input, output or path conflict |
| [`P007`](#P007) | Export error | GLB encoding failure or size limit |

## P001 — Invalid syntax {#P001}

Check the marked character and the text immediately before it. Match braces
and brackets, put a colon after each property name and separate vector
components with commas. Use [decimal numbers](syntax.md#numbers-and-vectors)
such as `0.5` and start comments with `//`.

Braces and brackets can nest up to 32 levels combined. Fix syntax errors
first and bake again so Puppet can check the model's properties.

## P002 — Duplicate declaration {#P002}

The header points to the repeated declaration. The same excerpt marks the
original with `first declared here`. For a duplicate box name, rename the box
or omit the name. For a repeated property, keep just one value in that box.
Different boxes can each declare their own `size` and `position`.

## P003 — Invalid structure {#P003}

Use top-level [box](box.md) blocks. Move a nested box outside its parent’s
closing brace. Check the spelling and capitalization of `box`, `size` and
`position`. These names are case-sensitive.

## P004 — Missing declaration {#P004}

A model needs at least one box. Comments alone leave it empty. Each box
requires a `size`. For example, `box { size: [1, 1, 1] }` defines a unit cube.
You can omit `position` to center the box at the origin.

## P005 — Invalid value {#P005}

Supply exactly three numbers per vector. Check the [coordinate limits](box.md#limits-and-export)
and make sure each dimension stays positive when halved. A note below the
help line explains the numeric range when relevant.

### Read a source error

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
   │       https://ya7on.github.io/puppet/errors.html#P005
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

<a id="check-files-and-paths"></a>

## P006 — File error {#P006}

A file error identifies the affected path and includes any underlying cause.
The wording of a system error can vary by operating system.

```text
error[P006]: Cannot read input file
  path: missing.puppet
  cause: No such file or directory (os error 2)
  help: Check the input path and read permissions.
        https://ya7on.github.io/puppet/errors.html#P006
```

Two paths can lead to the same file. In this case Puppet shows both paths.

```text
error[P006]: Output would overwrite the source file
  input: input.puppet
  output: new/../input.puppet
  help: Choose a different output path with --output.
        https://ya7on.github.io/puppet/errors.html#P006
```

- Save the source as UTF-8 text. If you omitted a command-line path, check
  `PUPPET_INPUT` and `PUPPET_OUTPUT`.
- For path resolution failures, check directory access and circular symbolic links.
- Include an output filename. Check that the parent directories are writable
  and the destination has enough free space. A failed write during export
  also produces `P006`.

<a id="check-glb-export"></a>

## P007 — Export error {#P007}

If the complete GLB exceeds the 32-bit length limit, reduce the number of
boxes or split the scene into smaller files. For an encoding failure, read
the reported cause. If it persists, report the error with the smallest
model that reproduces it.

A failed bake leaves any previous model intact. If a viewer still shows
the old model, check the [exit code](bake.md#check-the-result), then reopen
the exact path printed by a successful bake.
