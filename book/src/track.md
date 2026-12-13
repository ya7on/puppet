# Track

[Object](object.md) → **Track**

A track changes one component of one object's local transform over time.
It contributes to each [animation](animation.md) that lists it.

```puppet
Spatial hinge {
    Box door { width: 2 height: 3 depth: 0.1 position_x: 1 }
}

Track turn {
    target: hinge
    parameter: "rotation_y"
    keys: [[0 0] [1 90]]
}
Animation open { tracks: [turn] }
```

At half a second the door has turned 45 degrees around its left edge.

## Properties

| Property | Type | Default | Defined by |
| --- | --- | --- | --- |
| [`target`](#target) | `Ref<Object>` | Required | Track |
| [`parameter`](#parameter) | `String` | Required | Track |
| [`keys`](#keys) | `Array<Array<Any>>` | Required | Track |

### target

Write the unquoted [name](names.md#references) of a shape or a
[Spatial](spatial.md) group. The declaration can appear anywhere in the file.

### parameter

Write the exact property name in double quotes. Choose one of these
[local transform](transforms.md) components.

| Properties | Values |
| --- | --- |
| `position_x`, `position_y`, `position_z` | Meters along parent axes |
| `rotation_x`, `rotation_y`, `rotation_z` | Degrees in intrinsic YXZ order |
| `scale_x`, `scale_y`, `scale_z` | Positive local multipliers |

The keys replace that component during playback. All other components
keep their original values unless another track changes them. Geometry
dimensions and material properties cannot be animated.

### keys

Write at least one `[time value]` pair. Times are nonnegative seconds and
must strictly increase after [Float conversion](types.md#bounds-and-precision).
Values must be numbers in the units above. Invalid pairs, unsupported properties
and conflicting tracks give [P005](errors.md#p005).

Puppet interpolates each component linearly. Before its first key and after
its last key, a track holds the nearest value. One key holds a constant value.
Axes can use different times. Puppet combines them into a single channel for
each animated transform property in the GLB.

To turn a full circle, use `[[0 0] [1 360]]`. Puppet inserts intermediate
orientations so the viewer follows the turn. Simultaneous rotations on several
axes approximate the linear angle curves with short quaternion arcs. Split
very large turns across more keys if an interval needs over 4096 steps. Spread
keys farther apart if the intermediate times round to the same Float.

## Child blocks

A track accepts any child blocks and adds no scene node. Nesting does not
assign a target or join an animation. Puppet checks even unreferenced tracks
and leaves them out of the GLB.
