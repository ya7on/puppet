# Animation

[Object](object.md) → **Animation**

Use an `Animation` to play several [tracks](track.md) together. Give it a name
and list it in [Model.animations](model.md#animations) to include it in a GLB.
The viewer controls playback and looping.

```puppet
Sphere ball { radius: 0.5 position_y: 0.5 }

Animation bounce {
    tracks: [lift]
    Track lift {
        target: ball
        parameter: "position_y"
        keys: [[0, 0.5], [0.5, 2], [1, 0.5]]
    }
}

Model { input: ball animations: [bounce] output: "animation.glb" }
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
