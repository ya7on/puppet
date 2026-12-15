# Types and literals

<a id="types-and-values"></a>

Write one value after the colon. The property selects the type automatically.
Numeric properties also accept [constants and arithmetic](constants.md).

| Type | Example | Where to use it |
| --- | --- | --- |
| [`Float`](#numeric-types) | `radius: 1.25` | Lengths, positions, angles, scale factors, [`metallic`](material.md#metallic) and [`roughness`](material.md#roughness) |
| [`Int`](#numeric-types) | `segments: 8` | [Segment counts](properties.md#segments), pixel counts and [seeds](noise.md#seed) |
| [`Bool`](#booleans) | `smooth_faces: false` | [Shading](properties.md#smooth_faces) on round shapes |
| [`Color`](#colors) | `albedo_color: #16876D` | The color of a [material](material.md) |
| [`Ref<Material>`](#references) | `material: jade` | A shape's [material reference](names.md#references) |
| [`String`](#strings) | `parameter: "position_y"` | [Property name](track.md#parameter), [output](resource.md#output) or [texture path](material.md#texture-files) |
| [`Ref<TextureNode>`](#references) | `input: grain` | [Texture source](texture.md#input) |
| [`Ref<Spatial>`](#references) | `input: ball` | [Model root](model.md#input) |
| [`Any`](#any) | `[0, 1.5]` contains an integer and a decimal | Elements of a [key](track.md#keys) |
| [`Ref<Object>`](#references) | `target: ball` | [Track target](track.md#target) |
| [`Array<T>`](#arrays) | `points: [[0, 0], [1, 0], [0, 1]]` | [Polygon outlines](extruded-polygon.md#points), track lists and keys |

## Booleans

A **Bool** accepts `true` or `false` in lowercase without quotes.
For example, write `smooth_faces: false` for flat shading. Using `0`,
`False` or `"false"` gives [P005](errors.md#p005). In a reference
property, `true` and `false` still refer to objects with those names.

## Strings

Use double quotes around one line of UTF-8 text. Write `\"` for a quote
and `\\` for a backslash. Other escapes or a missing closing quote
give [P001](errors.md#p001). Inside a string, `//` is part of the text.

## Any

An `Any` slot accepts a number, color, string, reference or array. Each
value keeps its own type. The surrounding property can impose more rules.
For example, each [track key](track.md#keys) must contain a time and a
value compatible with the animated component. A color in a position key
gives [P005](errors.md#p005).

## Arrays

Enclose elements in square brackets and separate them with commas at every
level. Spaces around commas are optional. For example, `[1,-2]` and
`[1, -2]` give the same pair. A missing, leading, repeated or trailing comma
gives [P001](errors.md#p001). A comment or line break cannot replace a comma.

The property determines the type of every element. For example, `points`
takes `Array<Array<Float>>`.
The outer array lists points in order. Each inner array holds X and Z.

```puppet
ExtrudedPolygon ramp { points: [[0, 0], [1.5, 0], [0, 1]] height: 1 }

Model { input: ramp output: "types.glb" }
```

Supplying an array for a numeric property gives [P005](errors.md#p005).
Blocks, arrays and parentheses together can nest up to 32 levels.

## Numeric types

A **Float** accepts integers and decimals. `radius: 2` and `radius: 2.0`
give the same radius. An **Int** accepts integer literals and expressions with an Int result. For
example, `segments: 8.0` gives [P005](errors.md#p005).

Use digits on both sides of a decimal point. Use unary minus to negate a number or expression. Convert [lengths and angles](transforms.md) to meters and
degrees before writing the number. Omit unit suffixes.

| Intended value | Write | Invalid spellings ([P001](errors.md#p001)) |
| --- | --- | --- |
| Two meters | `2` | `+2`, `2.`, `2m` |
| Half a meter | `0.5` | `.5`, `50cm` |
| Negative coordinate | `-1.25` | `-.25` |
| One millimeter | `0.001` | `1e-3` |

## Colors

A `Color` starts with `#` followed by exactly six hexadecimal digits.
The pairs give red, green and blue in sRGB, each from `00` to `FF`.
Both `#ff0000` and `#FF0000` give opaque red. Short forms such as `#F00`
and colors with an alpha channel give [P001](errors.md#p001).

## References

A `Ref<Material>` accepts the unquoted name of a material. The color
literal belongs on the material itself.

```puppet
Material jade { albedo_color: #16876D }
Sphere bead { radius: 0.05 material: jade }

Model { input: bead output: "types.glb" }
```

Writing `material: #16876D` gives [P005](errors.md#p005). See
[objects, names and references](names.md#references) for sharing a
material and referring to one declared later.

## Required properties and defaults

Type and omission are independent. Both `radius` and `position_y` on a
sphere take a `Float`. The radius is required and the coordinate defaults
to zero. See [omitted properties](values.md#omitted-properties).

## Bounds and precision

Puppet converts a literal to the property's type before checking its
[constraints](values.md#related-properties). For example, zero is valid
for a coordinate and invalid for a scale factor.

**Int** stores a signed 64-bit integer exactly. The range is
−9,223,372,036,854,775,808 through 9,223,372,036,854,775,807.
Integer properties include `segments`, texture dimensions, noise seeds and cell counts.

**Float** stores a finite 32-bit floating-point number. Puppet rounds
once to the nearest representable value, with ties to even. For example,
`16777217` rounds to `16777216`. The largest finite magnitude is about
3.4 × 10³⁸. The smallest positive value is about 1.4 × 10⁻⁴⁵. Overflow
and nonzero inputs that round to zero give [P005](errors.md#p005).
Exact zeros such as `0` and `-0.0` are valid coordinates.

**Half-lengths.** Widths, heights and depths must stay positive when
halved. The smallest usable stored length for these properties is about
2.8 × 10⁻⁴⁵ m. Coordinates are never halved.

Near this limit, rounding can change the exported size. If `u` is the
smallest positive `Float` (2⁻¹⁴⁹ m), a stored [box width](box.md#dimensions)
of 3u places the faces at −2u and +2u, giving a mesh width of 4u.
Use larger dimensions to preserve proportions at this size.
