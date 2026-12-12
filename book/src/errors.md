# Troubleshooting

## Read a source error

Suppose a bake reports `P0409` at `post.puppet:2:15` for this invalid file.

```text
box post {
    size: [1, -2, 1]
}
```

Line 2, column 15 points to the minus sign in `-2`. A negative height cannot
move the post down. To put the whole post below ground, give it a positive
height and move its center down by half that height.

```puppet
box post {
    size: [1, 2, 1]
    position: [0, -1, 0]
}
```

Fix syntax errors first and bake again. Once Puppet can read the structure,
it can report several property errors in a single run. For a duplicate name
or property, the header points to the repeated declaration. The same excerpt
marks the original with `first declared here`.

## Look up a code

| Code | Problem | How to fix it |
| --- | --- | --- |
| `P0100` | Unrecognized character | Check for quotes, stray punctuation or an invalid [number](syntax.md#numbers-and-vectors). |
| `P0200` | Unexpected token or end of file | Check braces, brackets, colons and commas against the [block syntax](syntax.md#blocks-and-properties). |
| `P0201` | More than 32 levels of braces and brackets combined | Use top-level boxes with flat vectors. |
| `P0300` | Duplicate name | Rename one box or omit its name. |
| `P0400` | Empty model | Add at least one [box](box.md). Comments alone do not define a model. |
| `P0401` | Unknown block type | Use lowercase `box`, including for cubes. |
| `P0402` | Block inside a box | Move the inner block after the outer closing brace. |
| `P0403` | Repeated property | Keep one value for the property in this box. |
| `P0404` | Unknown property | Check the spelling of `size` and `position`. |
| `P0405` | Missing required property | Add `size` to this box. |
| `P0406` | Wrong value shape | Supply an array of exactly three numbers, such as `[1, 1, 1]`. |
| `P0407` | Nonnumeric component | Replace an identifier or inner array with a number. |
| `P0408` | Coordinate outside the GLB range | Rescale the model to fit the [numeric limits](box.md#limits-and-export). |
| `P0409` | Zero, negative or extremely small dimension | Use a positive length that stays positive when halved. |

## Check files and paths

- **Cannot read** — Check the input path, read permissions and UTF-8 encoding.
- **Cannot write** — Use a writable directory and include a filename. Check
  that the input and output paths point to different files.
- **The viewer still shows the old model** — A failed bake leaves the old
  file intact. Check the [exit code](bake.md#check-the-result), then reopen
  the exact path printed by the successful bake.
