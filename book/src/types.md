# Types and values

A class defines the type and rules for each property. In `width: 2`,
`width` expects a `Float`, so `2` and `2.0` give the same length.
Write just the value. Puppet has no type annotations in model files.

## Numeric types

| Type | Accepted literals | Storage | Used by |
| --- | --- | --- | --- |
| `Float` | Integer or decimal, e.g. `2`, `-1.25` | Finite 32-bit floating point | Lengths, radii, positions, angles, scale factors, metallic and roughness |
| `Int` | Integer only, e.g. `2` | Exact signed 64-bit integer | `segments` on cylinders, spheres and capsules |

Use a period for fractions and put digits on both sides. A minus sign
must touch the first digit. Convert lengths to meters before writing them.

| Intended value | Write | Invalid spellings |
| --- | --- | --- |
| Two meters | `2` | `+2`, `2.`, `2m` |
| Half a meter | `0.5` | `.5`, `50cm`, `1/2` |
| Negative coordinate | `-1.25` | `- 1.25` |
| One millimeter | `0.001` | `1e-3` |

## Colors

A `Color` starts with `#` followed by exactly six hexadecimal digits.
The pairs give red, green and blue in sRGB, each from `00` to `FF`.
For example, `#ff0000` and `#FF0000` both give red. Use `#808080` for
a medium gray. Short forms and alpha channels are unsupported.

## References

A `Ref<Material>` takes a [material](material.md) name such as `red`.
Write it without quotes. The name is case-sensitive and can appear before
its declaration. A missing name or a reference to a shape produces
[`P005`](errors.md#p005).

## Required properties and defaults

```puppet
Box step { width: 1 height: 0.2 depth: 0.4 position_y: 0.1 }
```

- **Required** properties must appear once. Omitting `depth` here gives
  [P004](errors.md#p004).
- **Optional** properties can stay unset. The step uses the shared
  [default material](material.md#properties).
- **Defaulted** properties use their own default when omitted. This step
  has the same center as a step with `position_x: 0 position_y: 0.1 position_z: 0`. Writing `position_y: high` gives
  [P005](errors.md#p005). An invalid value never triggers a default.

## Bounds and precision

Puppet checks bounds after converting a literal to the property's type.
A strict bound (`>` or `<`) excludes its endpoint. An inclusive bound
(`>=` or `<=`) includes it. These rules belong to the class definition.
Widths, heights and depths must be positive, as must sphere and capsule radii.
A [cylinder](cylinder.md) can have one zero radius. Coordinates and angles can be
negative, zero or positive. Scale factors must be positive.

For a `Float` property, Puppet rounds the literal once to the nearest
representable value, with ties to even. For example, `16777217` rounds
to `16777216`. The largest finite
magnitude is about 3.4 × 10³⁸. The smallest positive value is about
1.4 × 10⁻⁴⁵. Overflow and nonzero inputs that round to zero produce
[P005](errors.md#p005). Exact zeros such as `0` and `-0.0` are valid coordinates.

Widths, heights and depths must stay positive when halved. This applies to
[boxes](box.md#dimensions), [planes](plane.md), cylinders and capsules.
The smallest usable stored length is about 2.8 × 10⁻⁴⁵ m.
Coordinates are never halved.

Near this limit, rounding the half-length can change the exported size.
For example, let `u` be the smallest positive `Float` (2⁻¹⁴⁹ m). A stored
width of 3u places the faces at −2u and +2u, giving a mesh width of 4u.
Scale the model up if you need to preserve proportions at this size.
