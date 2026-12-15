# Animate a jump

Bake [a character](hierarchy.md) with three tracks on a single pivot.
From the repository root run

```sh
cargo run -- check examples/jump.puppet
cargo run -- bake examples/jump.puppet
```

Open `examples/jump.glb` in a viewer that supports animations. Play `jump`
and scrub through the first second.

```puppet
{{#include ../../examples/jump.puppet}}
```

## Follow the feet

At 0.1 seconds `squash` makes the body 0.7 m tall. The `lift` track places
its center at 0.35 m, keeping the bottom on the floor. The eyes move with
the box because all three shapes share the same [pivot](spatial.md).

The character leaves the floor and spins once between 0.2 and 0.8 seconds.
In `lift`, `"ease_out"` slows the ascent and `"ease_in"` speeds up the descent.
At 0.8 seconds the next interval returns to linear motion. Try removing
both [modes](track.md#keys) to compare the speed near the top.

At 0.5 seconds its center is 2 m up and it faces away from its starting
direction. The last keys restore the opening pose.

## Try a second animation

Append this block. Change `Model.animations` to `[jump, straight_jump]` and bake again.

```text
Animation straight_jump { tracks: [lift, squash] }
```

Choose `straight_jump` in the viewer. It reuses the height and scale
[tracks](track.md) from `jump`. Only the first [animation](animation.md)
lists `spin`, so the character now keeps facing forward.
