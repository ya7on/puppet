# Language syntax

A `.puppet` file is UTF-8 text. Write one top-level [primitive](primitive.md)
block per part and optional [`Material`](material.md) blocks
for surface properties. This model places two posts
one meter to either side of the origin. Both stand on the ground.

```puppet
// Each post is 2 m tall. Its center is 1 m above the ground.
Box left_post  { width: 0.2 height: 2 depth: 0.2 position_x: -1 position_y: 1 }
Box right_post { width: 0.2 height: 2 depth: 0.2 position_x:  1 position_y: 1 }
```

## Block reference

In `Box left_post { ... }`, `Box` selects the class and `left_post` names
the instance. Inside the braces, write each property as `name: value`.
The six box dimensions and coordinates take a [Float](types.md#numeric-types) in meters.

| Axis | Full length, required and positive | Center coordinate, default 0 |
| --- | --- | --- |
| X | `width` | `position_x` |
| Y (up) | `height` | `position_y` |
| Z | `depth` | `position_z` |

A [plane](plane.md) uses only `width` and `depth` for its dimensions.
It lies in the local XZ plane and faces +Y.

For a [cylinder](cylinder.md#properties), specify `radius_top`, `radius_bottom`
and `height` in meters. A [sphere](sphere.md) needs only `radius`.
A [capsule](capsule.md) needs `radius` and the full `height` including both
ends. These three shapes accept an optional integer `segments` from 3 to 256
(default 32).

All shapes share the [position, rotation and scale properties](spatial.md).
Angles use degrees and scale factors are positive multipliers.
Each shape accepts `material: name`. The named material accepts
`albedo_color: #RRGGBB`, `metallic` and `roughness`. See [material properties](material.md#properties).

- Write each property at most once, in any order. You may omit a coordinate
  whose value is zero. Each block has its own defaults.
- Separate properties with whitespace. A `//` comment runs to the next
  line break or end of file. Indentation and line breaks do not group blocks.
- Use numbers, colors or names. Arrays, strings, expressions, commas
  and semicolons are unsupported.
- Put every block directly in the file. There is no scene wrapper or nesting.
  Each shape becomes one GLB node in source order. Materials are shared resources.

## Names

Class, property and instance names are case-sensitive. Write `Box`, `Plane`, `Cylinder`,
`Sphere`, `Capsule` or `Material` with a capital first letter and property names in lowercase.
An optional instance name must be unique in the file. `Left` and `left` are distinct.

Start with an ASCII letter or underscore. Subsequent characters may also
be digits. Use `leg_2` or `_support`. Names such as `2nd-leg` and
`"left post"` are invalid.

## Grammar

This grammar describes valid models. Quoted text is literal, `?` means
optional, `*` means zero or more and `+` means one or more. Square brackets
match one character in a range. Each class defines its own required properties
and value types. Include at least one shape.

```text
model    = block+
block    = class name? "{" property* "}"
class    = "Box" | "Plane" | "Cylinder" | "Sphere" | "Capsule" | "Material"
property = name ":" (number | color | name)
color    = "#" hex hex hex hex hex hex
hex      = [0-9a-fA-F]
name     = [A-Za-z_][A-Za-z0-9_]*
number   = "-"? [0-9]+ ("." [0-9]+)?
```

Whitespace or a comment must separate the class from a name and a value
from the next property. Braces and colons can touch adjacent tokens.
This unnamed cube is valid.

```puppet
Box{width:1 height:1 depth:1}
```

See [types and values](types.md) for numeric limits and
[troubleshooting](errors.md) for invalid examples and fixes.
