# Animation

[Object](object.md) → **Animation**

Use an `Animation` to play several [tracks](track.md) together. Each block
exports one animation in the GLB. Give it a name to find it in a viewer.
The viewer controls playback and looping.

```puppet
Sphere ball { radius: 0.5 position_y: 0.5 }

Animation bounce {
    tracks: [lift]
    Track lift {
        target: ball
        parameter: "position_y"
        keys: [[0 0.5] [0.5 2] [1 0.5]]
    }
}
```

## Properties

| Property | Type | Default | Defined by |
| --- | --- | --- | --- |
| [`tracks`](#tracks) | `Array<Ref<Track>>` | Required | Animation |

### tracks

List one or more track names. All tracks share a timeline starting at zero.
The latest key sets the duration. In the example the ball reaches 2 m after
half a second, then returns to its starting height at one second.

Each component of each object can have one track per animation. Listing
two tracks for the same component gives [P005](errors.md#p005). Two
animations can share a track by listing the same name.

## Child blocks

Any block may appear here. Only the names in `tracks` determine membership.
Move `Track lift` below the closing brace of `Animation bounce` and the motion
stays the same. An animation adds no scene node. Nested shapes still use their
nearest spatial ancestor. Try the [jump tutorial](jump.md).
