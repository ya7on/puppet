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
    keys: [[0, 0, "ease_in"], [1, 90], [2, 0]]
}
Animation open { tracks: [turn] }

Model { input: hinge animations: [open] output: "track.glb" }
```

The door accelerates as it opens. After half a second it has turned
22.5 degrees around its left edge. It closes at constant speed because
the second key omits the mode.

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

Write at least one key. Times are nonnegative seconds and
must strictly increase after [Float conversion](types.md#bounds-and-precision).
Values must be numbers in the units above. Use `[time, value]` for a linear
transition or `[time, value, "mode"]` to choose how the value changes from
this key to the next. Each key starts with its own default of `"linear"`.

- `"linear"` keeps a constant speed.
- `"ease_in"` accelerates from rest, covering 25% of the distance in the first half.
- `"ease_out"` covers 75% in the first half and slows to a stop.
- `"ease_in_out"` accelerates until halfway, then slows to a stop.

The three easing modes use quadratic curves. Puppet adds intermediate
samples to approximate them during linear GLB playback. The last key has
no outgoing transition and must contain only time and value. A mode on
that key, an unknown mode or a malformed key gives [P005](errors.md#p005).

Outside the keyed interval, a track holds the nearest value.
One key holds a constant value.
Axes can use different times. Puppet combines them into a single channel for
each animated transform property in the GLB.

To turn a full circle, use `[[0, 0], [1, 360]]`. Puppet inserts intermediate
orientations so the viewer follows the turn. Simultaneous rotations on several
axes approximate the angle curves with short quaternion arcs. Split
very large turns across more keys if an interval needs over 4096 steps. Spread
keys farther apart if the time between adjacent [Float](types.md#bounds-and-precision)
values is too large for a short rotation step. Puppet uses each stored
time to compute the angle and reports [P005](errors.md#p005) if the turn
cannot fit. For example, a linear turn from 0° to 360° over eight seconds
reaches 90° after two seconds, even when the track starts late in a clip.

## Child blocks

A track accepts any child blocks and adds no scene node. Nesting does not
assign a target or join an animation. Puppet checks even unreferenced tracks
and leaves them out of the GLB.
