# Troubleshooting

Each coded diagnostic from [`check`](check.md) or [`bake`](bake.md)
links to its section on this page. The code identifies
a class of problems. Read the message and the help line for the specific fix.

## Look up a code

| Code | Class | Examples |
| --- | --- | --- |
| [`P001`](#p001) | Invalid syntax | Malformed number or color, unexpected character, missing delimiter, excessive nesting |
| [`P002`](#p002) | Duplicate declaration | Repeated name or property |
| [`P003`](#p003) | Invalid structure | Unknown class or property |
| [`P004`](#p004) | Missing declaration | Missing output declaration or dimension |
| [`P005`](#p005) | Invalid value | Invalid number, contour, color, reference or animation data |
| [`P006`](#p006) | File error | Input, output or path conflict |
| [`P007`](#p007) | Export error | GLB encoding failure or size limit |
| [`W001`](#w001) | Unused material | No shape references the material |

Codes beginning with `P` indicate errors. Codes beginning with `W` indicate
warnings. A warning alone lets the command finish successfully.

<a id="P001"></a>

## P001

**Invalid syntax**

Puppet found an unexpected character or token, reached the end of an
unfinished statement, or counted more than 32 levels of nesting.

**Example**

```text
ExtrudedPolygon part { points: [[0 0] [2 0] [0 1]] height: 1 }
```

The coordinate pairs and the points in the outline are missing commas.

**How to fix**

Separate [array elements](types.md#arrays) with a comma at each level.
Omit the comma after the last element. Keep properties separated by whitespace.

```puppet
ExtrudedPolygon part { points: [[0, 0], [2, 0], [0, 1]] height: 1 }

Model { input: part output: "errors.glb" }
```

If Puppet marks a malformed number, check where it ends. Change
`1height:2` to `1 height:2`. Convert units and write out powers of ten.
For example, write `0.1` for `10cm`, `1000` for `1e+3` and `0.001` for
`1e-3`. Puppet highlights the entire invalid number, including the exponent
sign. A number can contain at most one decimal point.

For a malformed color, use six hexadecimal digits after `#`. For example,
replace `#F00` with `#FF0000`.

For other syntax errors, check the marked character and the text just
before it. Match opening and closing braces, put a colon after each
property name and use [decimal numbers](types.md#numeric-types) such as
`0.5`. Start comments with `//`.

An unterminated [string](types.md#strings) or invalid escape also gives P001.

<a id="P002"></a>

## P002

**Duplicate declaration**

Two objects or [constants](constants.md) share a name, or a block declares the same property twice.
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
Spatial assembly {
    Box short_post { width: 1 height: 2 depth: 1 }
    Box tall_post { width: 1 height: 3 depth: 1 }
}

Model { input: assembly output: "errors.glb" }
```

If the duplicate is a property, keep one value in that block. Different blocks
can each declare their own dimensions and coordinates.

<a id="P003"></a>

## P003

**Invalid structure**

Puppet found an unknown class or property.

**Example**

```text
Spatial stand { box base { width: 4 height: 1 depth: 4 } }
```

**How to fix**

Write `Box` with a capital B. The block can stay inside `stand`.

```puppet
Spatial stand { Box base { width: 4 height: 1 depth: 4 } }

Model { input: stand output: "errors.glb" }
```

For an unknown property, check the help line for the full list of [properties](properties.md)
the class accepts, including inherited ones such as `position_x` on a box.
Class and property names are case-sensitive. Capitalize the class name
and use lowercase property names. For a cylinder, specify `radius_top` and
`radius_bottom` separately. Spheres and capsules use a single `radius`.
Set surface values and [textures](material.md#texture-files) inside `Material` and `material` inside a shape.

<a id="P004"></a>

## P004

**Missing declaration**

The document has neither a Model nor a Texture or a block is missing a required property. Puppet
reports each missing property separately. Comments alone leave a document empty.

**Example**

```text
Box shelf { width: 3 height: 0.1 position_y: 1 }
```

**How to fix**

Add `depth` to specify how far the shelf extends along Z.

```puppet
Box shelf { width: 3 height: 0.1 depth: 1 position_y: 1 }

Model { input: shelf output: "errors.glb" }
```

For an empty file, start with a named shape and a [Model](model.md). You can omit
`position_x`, `position_y` and `position_z` to center the box at the origin.

A plain [Resource](resource.md) produces no output. Without a Model or
Texture declaration Puppet marks the first block. Declare a
[Texture](texture.md) for a PNG or select geometry with [Model](model.md).

```puppet
Material red { albedo_color: #FF0000 }
Box part { width: 1 height: 1 depth: 1 material: red }

Model { input: part output: "errors.glb" }
```

<a id="read-a-source-error"></a>
<a id="P005"></a>

## P005

**Invalid value**

Each [model](model.md) needs a distinct relative output, geometry under its input and animations that only target that subtree.

A [Blend](blend.md) or [Mix](mix.md) must never depend on itself. For example, `Mix m { a: m b: grain }`
creates a cycle. Replace `a: m` with an independent source. Puppet checks
both references even when the factor is 0 or 1.

Shape widths, heights and depths must stay positive when halved.
Use a nonempty quoted path for each [texture](material.md#texture-files).

Each scale factor must be greater than zero. Both `metallic` and `roughness`
must be between 0 and 1 inclusive.
Each coordinate takes one number. All numbers must fall within the
[allowed range](types.md#bounds-and-precision).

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
    position_y: -1
}

Model { input: post output: "errors.glb" }
```

For `position_y: low`, define a numeric [constant](constants.md) such as
`const low = -1` outside the block or enter a number directly. Break cycles
between definitions and check intermediate results for overflow or underflow.
If Puppet marks a division by zero, check the value of the divisor.
A division always produces a Float, even when the result is a whole number.

For [tracks](track.md), quote the property name and use one or more
`[time, value]` keys. For example, replace `[[0, 1], [0, 2]]` with
`[[0, 1], [0.5, 2]]` to separate the key times. Put a quoted [mode](track.md#keys)
on the key that starts the transition. For example, change
`[[0, 1], [1, 2, "ease_in"]]` to `[[0, 1, "ease_in"], [1, 2]]`. Check that each animation
references a component at most once per object.

For `material: red`, check that a [material](material.md) named `red`
exists. If Puppet marks `red` with `Box declared here`, that name belongs to
a box. Give the material a unique name and use it in the `material` property.
The material can appear before or after the shape that uses it.

An overflow means the magnitude is too large. An underflow means a nonzero
value rounds to zero. Use positive widths, heights and depths.
If Puppet says a positive dimension is too small to halve, its
half-length rounds to zero. Increase the dimension or rescale the model.

For a [prism](prism.md), keep `left_to_right` between `0` and `1` inclusive.
To center the ridge, omit the property or set it to `0.5`.

For a [cylinder](cylinder.md#shape), use two nonnegative radii. If both
are zero, give one a positive value. Write [`segments`](values.md#segments) as an integer from
3 to 256. Puppet reports each end whose radius is too small to form distinct
sectors. Increase the affected radii or reduce the segment count.

For a [sphere](sphere.md) or [capsule](capsule.md), use a positive `radius`
and an integer `segments` from 3 to 256. If rounding merges rings or sectors,
increase the radius or reduce the segment count. A capsule's `height`
includes both ends. For example, `radius: 0.5` requires `height: 1` or more.
If rounding removes the straight section, increase the height or use
exactly twice the radius for a sphere.

For a [torus](torus.md), keep both radii positive and make `radius_outer`
larger than `radius_inner`. If rounding loses detail, increase the gap
between the radii, enlarge the ring or reduce `segments`.

<a id="check-files-and-paths"></a>
For an [extruded polygon](extruded-polygon.md#contour-rules), check each
`[x, z]` pair. If two edges cross, trace the boundary in order, including
the closing edge from the last point back to the first.

<a id="P006"></a>

## P006

**File error**

Puppet could not read the source, resolve a path, create a directory or
save the output. It also refuses to overwrite the source or an external input texture. Check the paths
and any underlying system error.

**Example**

Suppose a model in `input.puppet` sets `output: "new/../input.puppet"`. Both paths point to that file.

```console
$ puppet bake input.puppet
error[P006]: Output would overwrite the source file
  input: input.puppet
  output: new/../input.puppet
  help: Choose a different 'output' path in the source file.
        https://ya7on.github.io/puppet/errors.html#p006
```

**How to fix**

Set `output: "model.glb"` in the model. Use distinct destinations for all outputs.

```sh
puppet bake input.puppet
```

- For a [texture](material.md#texture-files) error, check the path relative to
  the source file. Use a matching [Texture](texture.md) output or a valid PNG or JPEG image. Metallic and roughness maps
  on the same material must have equal width and height in pixels.
- For a read error, check the path, read permissions and UTF-8 encoding.
  If you omitted a path, check `PUPPET_INPUT`.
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
  help: Reduce the number of parts or split the model into smaller files.
        https://ya7on.github.io/puppet/errors.html#p007
```

**How to fix**

For a size error, divide the parts between smaller source files. For
example, save the two halves of a city in `west.puppet` and `east.puppet`
and bake each separately.

```sh
puppet bake west.puppet
puppet bake east.puppet
```

For an encoding failure, read the reported cause. If it persists, report
the error with the smallest model that reproduces it.

An encoding failure leaves previous files intact. If a viewer still shows
the old model, check the [exit code](bake.md#check-the-result), then reopen
the exact path printed by a successful bake.

<a id="W001"></a>

## W001

**Unused material**

No shape references this [material](material.md). Puppet checks the
declaration and omits the material from the exported model.

**Example**

```puppet
Material red { albedo_color: #FF0000 }
Box cube { width: 1 height: 1 depth: 1 }

Model { input: cube output: "errors.glb" }
```

Both commands report `warning[W001]` at `red`. The cube has no assigned
material. A declaration without a name also triggers this warning, with
the marker on the `Material` keyword.

**How to fix**

Remove the declaration if you do not need it. To use the color, give the
material a name and assign it to a shape.

```puppet
{{#include ../../examples/red_cube.puppet}}
```

A single reference is enough, even if it comes before the declaration.
