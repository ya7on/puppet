# Properties and defaults

A property sets one value on one object. The class determines the
property's [type](types.md), allowed values and behavior when omitted.

```puppet
Sphere ball { radius: 0.5 position_y: 0.5 }

Model { input: ball output: "values.glb" }
```

Write local and [inherited properties](names.md#classes-and-objects) in
any order, at most once per block. Repeating `radius` gives
[P002](errors.md#p002), even if both values match. Adding `height` gives
[P003](errors.md#p003) because `Sphere` has no such property.

## Omitted properties

Read the **Default** column on a class page to see what happens when you
leave out a property.

| Default | Meaning | Example on [`Sphere`](sphere.md#properties) |
| --- | --- | --- |
| Required | You must supply a value. | Omitting `radius` gives [P004](errors.md#p004). |
| Shared [default material](material.md#default-material) | Puppet supplies one material for all shapes without a reference. | Omitting `material` gives the ball a white, rough, nonmetallic surface. |
| A value | Puppet uses that value for this object. | Omitting `segments` gives `32`. |

Each axis has its own default. The ball above has its center at (0, 0.5, 0)
because both omitted coordinates default to zero. See
[local and world axes](transforms.md#local-and-world-axes).

## How Puppet checks segments {#segments}

The [`segments`](properties.md#segments) property illustrates how spelling,
type and range interact. Add one of these entries to the ball above.

| Entry | Result | Reason |
| --- | --- | --- |
| `segments: 8m` | [P001](errors.md#p001) | Numbers cannot have a suffix. |
| `segments: 8.0` | [P005](errors.md#p005) | The decimal point makes this invalid for `Int`. |
| `segments: 2` | [P005](errors.md#p005) | The integer lies outside the range 3 to 256. |
| `segments: 2 * 4` | 8 segments | The [expression](constants.md) returns an Int. |
| `segments: 16 / 2` | [P005](errors.md#p005) | Division returns a Float. |
| `segments: 8` | 8 segments | An integer in range. |
| Omitted | 32 segments | The class supplies the default. |

An invalid value always produces an error. Puppet only uses a default
when you omit the property.

## Related properties

Some constraints depend on another property in the same block.
A [`Capsule`](capsule.md) with `radius: 0.5` needs `height: 1` or more.
A [`Cylinder`](cylinder.md) permits zero for either radius individually,
but at least one must be positive. A [`Torus`](torus.md) needs a positive
inner radius smaller than its outer radius. Breaking any of these rules gives
[P005](errors.md#p005).
