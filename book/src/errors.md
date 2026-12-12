# Troubleshooting

Each bake diagnostic links to its section on this page. The code identifies
a class of problems. Read the message and the help line for the specific fix.

## Look up a code

| Code | Class | Examples |
| --- | --- | --- |
| [`P001`](#p001) | Invalid syntax | Malformed number, unexpected character, missing delimiter, excessive nesting |
| [`P002`](#p002) | Duplicate declaration | Repeated name or property |
| [`P003`](#p003) | Invalid structure | Unknown or abstract class, nested block, unknown property |
| [`P004`](#p004) | Missing declaration | Empty model or missing dimension |
| [`P005`](#p005) | Invalid value | Wrong vector length, invalid coordinate or dimension |
| [`P006`](#p006) | File error | Input, output or path conflict |
| [`P007`](#p007) | Export error | GLB encoding failure or size limit |

<a id="P001"></a>

## P001

**Invalid syntax**

Puppet found an unexpected character or token, reached the end of an
unfinished statement, or counted more than 32 levels of nesting.

**Example**

```text
Box { width: 1 height: 2 depth: 3 position: [1 2, 3] }
```

The first two coordinates in `position` need a comma between them.

**How to fix**

Separate vector components with commas.

```puppet
Box { width: 1 height: 2 depth: 3 position: [1, 2, 3] }
```

If Puppet marks a malformed number, check where it ends. Change
`1height:2` to `1 height:2`. Convert units and write out powers of ten.
For example, write `0.1` for `10cm`, `1000` for `1e+3` and `0.001` for
`1e-3`. Puppet highlights the entire invalid number, including the exponent
sign. A number can contain at most one decimal point.

For other syntax errors, check the marked character and the text just
before it. Match braces and brackets, put a colon after each property
name and use [decimal numbers](syntax.md#numbers-and-vectors) such as
`0.5`. Start comments with `//`. Braces and brackets count toward the
same nesting limit.

<a id="P002"></a>

## P002

**Duplicate declaration**

Two boxes share a name or a box declares the same property twice.
The diagnostic points to the repeated declaration and marks the original
with `first declared here`.

**Example**

```text
Box post { width: 1 height: 2 depth: 1 }
Box post { width: 1 height: 3 depth: 1 }
```

**How to fix**

Give the boxes distinct names or leave them unnamed.

```puppet
Box short_post { width: 1 height: 2 depth: 1 }
Box tall_post { width: 1 height: 3 depth: 1 }
```

If the duplicate is a property, keep one value in that box. Different boxes
can each declare their own dimensions and `position`.

<a id="P003"></a>

## P003

**Invalid structure**

Puppet found an unknown or abstract class, a nested block or an unknown property.

**Example**

```text
Box base {
    width: 4
    height: 1
    depth: 4
    Box tower { width: 1 height: 2 depth: 1 }
}
```

**How to fix**

Move the inner box outside the closing brace. Each [box](box.md) belongs
at the top level.

```puppet
Box base { width: 4 height: 1 depth: 4 }
Box tower { width: 1 height: 2 depth: 1 }
```

Class and property names are case-sensitive. Write `Box` with a capital B
and use lowercase for `width`, `height`, `depth` and `position`.

Puppet reports [abstract classes](object.md#reading-the-class-tree) as
unknown block types. For example, to move a box, put `position` inside
the `Box` block. You don't need a separate `Spatial` block.

<a id="P004"></a>

## P004

**Missing declaration**

The model has no boxes or a box is missing a required dimension. Puppet
reports each missing dimension separately. Comments alone leave a model empty.

**Example**

```text
Box shelf { width: 3 height: 0.1 position: [0, 1, 0] }
```

**How to fix**

Add `depth` to specify how far the shelf extends along Z.

```puppet
Box shelf { width: 3 height: 0.1 depth: 1 position: [0, 1, 0] }
```

For an empty model, start with `Box { width: 1 height: 1 depth: 1 }`. You can omit
`position` to center the box at the origin.

<a id="read-a-source-error"></a>
<a id="P005"></a>

## P005

**Invalid value**

Each dimension takes a single positive number and must stay positive when
halved. The position takes three numbers. All values must fall within the
[allowed range](box.md#limits-and-export).

**Example**

In `post.puppet`, the height is negative.

```text
Box post {
    width: 1
    height: -2
    depth: 1
}
```

Puppet reports an invalid value.

```text
error[P005]: 'height' must be positive
   ╭─[ post.puppet:3:13 ]
   │
 3 │     height: -2
   │             ─┬
   │              ╰── expected a positive number
   │
   │ Help: Use a value greater than zero.
   │       https://ya7on.github.io/puppet/errors.html#p005
───╯
```

**How to fix**

Line 3, column 13 points to the minus sign. To place the post below ground,
give it a positive height and move its center down by half that height.

```puppet
Box post {
    width: 1
    height: 2
    depth: 1
    position: [0, -1, 0]
}
```

A two-component position such as `[1, 2]` also produces `P005`. In that case the
label says `expected 3 components, found 2`. Supply the missing Z coordinate.
If one component is invalid, the diagnostic points to that component and
counts from 1 for X through 3 for Z.

An overflow means the magnitude is too large. An underflow means a nonzero
value rounds to zero. If a dimension is zero or negative, give it a positive
value. If Puppet says a positive dimension is too small to halve, its
half-length rounds to zero. Increase the dimension or rescale the model.

<a id="check-files-and-paths"></a>
<a id="P006"></a>

## P006

**File error**

Puppet could not read the source, resolve a path, create a directory or
save the output. It also refuses to overwrite the source. Check the paths
and any underlying system error.

**Example**

Suppose `input.puppet` is a valid model. Both paths below point to that file.

```console
$ puppet bake input.puppet -o new/../input.puppet
error[P006]: Output would overwrite the source file
  input: input.puppet
  output: new/../input.puppet
  help: Choose a different output path with --output.
        https://ya7on.github.io/puppet/errors.html#p006
```

**How to fix**

Choose a separate filename for the model.

```sh
puppet bake input.puppet -o output/model.glb
```

- For a read error, check the path, read permissions and UTF-8 encoding.
  If you omitted a path, check `PUPPET_INPUT` and `PUPPET_OUTPUT`.
- For a path resolution failure, check directory access and circular symbolic links.
- For a write failure, include an output filename and check the parent
  directory's permissions and available disk space. A failed write during
  export also produces `P006`.

<a id="check-glb-export"></a>
<a id="P007"></a>

## P007

**Export error**

Puppet could not encode the model as binary glTF or the complete GLB
exceeds the format's 32-bit length limit.

**Example**

```text
error[P007]: Scene exceeds the GLB size limit
  path: city.glb
  help: Reduce the number of boxes or split the model into smaller files.
        https://ya7on.github.io/puppet/errors.html#p007
```

**How to fix**

For a size error, divide the boxes between smaller source files. For
example, save the two halves of a city in `west.puppet` and `east.puppet`
and bake each separately.

```sh
puppet bake west.puppet -o west.glb
puppet bake east.puppet -o east.glb
```

For an encoding failure, read the reported cause. If it persists, report
the error with the smallest model that reproduces it.

A failed bake leaves any previous model intact. If a viewer still shows
the old model, check the [exit code](bake.md#check-the-result), then reopen
the exact path printed by a successful bake.
