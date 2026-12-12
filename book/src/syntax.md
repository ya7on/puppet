# Language syntax

A `.puppet` file is UTF-8 text. Write one top-level [`Box`](box.md) or
[`Cylinder`](cylinder.md) block per part. This model places two posts
one meter to either side of the origin. Both stand on the ground.

```puppet
// Each post is 2 m tall. Its center is 1 m above the ground.
Box left_post  { width: 0.2 height: 2 depth: 0.2 x: -1 y: 1 }
Box right_post { width: 0.2 height: 2 depth: 0.2 x:  1 y: 1 }
```

## Block reference

In `Box left_post { ... }`, `Box` selects the class and `left_post` names
the instance. Inside the braces, write each property as `name: number`.
All six box properties take a [Float](types.md#numeric-types) in meters.

| Axis | Full length, required and positive | Center coordinate, default 0 |
| --- | --- | --- |
| X | `width` | `x` |
| Y (up) | `height` | `y` |
| Z | `depth` | `z` |

For a [cylinder](cylinder.md#properties), specify `radius_top`, `radius_bottom`
and `height` in meters. Use the same center coordinates. The optional
`segments` property takes an integer and defaults to 32.

- Write each property at most once, in any order. You may omit a coordinate
  whose value is zero. Each block has its own defaults.
- Separate properties with whitespace. A `//` comment runs to the next
  line break or end of file. Indentation and line breaks do not group blocks.
- Use literal numbers. Arrays, strings, expressions, references, commas
  and semicolons are unsupported.
- Put every block directly in the file. There is no scene wrapper or nesting.
  Each block becomes one GLB node in source order.

## Names

Class, property and instance names are case-sensitive. Write `Box` or
`Cylinder` with a capital first letter and property names in lowercase.
An optional instance name must be unique in the file. `Left` and `left` are distinct.

Start with an ASCII letter or underscore. Subsequent characters may also
be digits. Use `leg_2` or `_support`. Names such as `2nd-leg` and
`"left post"` are invalid.

## Grammar

This grammar describes valid models. Quoted text is literal, `?` means
optional, `*` means zero or more and `+` means one or more. Square brackets
match one character in a range. Each class defines its own required properties
and value types.

```text
model    = block+
block    = class name? "{" property+ "}"
class    = "Box" | "Cylinder"
property = name ":" number
name     = [A-Za-z_][A-Za-z0-9_]*
number   = "-"? [0-9]+ ("." [0-9]+)?
```

Whitespace or a comment must separate the class from a name and a number
from the next property. Braces and colons can touch adjacent tokens.
This unnamed cube is valid.

```puppet
Box{width:1 height:1 depth:1}
```

See [types and values](types.md) for numeric limits and
[troubleshooting](errors.md) for invalid examples and fixes.
