# Stack boxes into a tower

Use the default rotation and scale for both boxes. To rest a box on a
surface, add half its height to the height of that surface.

```text
center Y = surface Y + height / 2
```

Do the arithmetic before writing the file. Enter the result as
a [number](types.md#numeric-types) in the `position_y` property.

## Place the base and tower

Open `examples/box.puppet`. The two blocks share the same coordinate system.
Both omit `position_x` and `position_z`. The two coordinates default to zero, so the centers
line up when viewed from above.

```puppet
{{#include ../../examples/box.puppet}}
```

![Front view of the model. The base extends from Y = 0 to 0.5 m and the tower from Y = 0.5 to 2.5 m. Dots mark their centers at 0.25 and 1.5 m.](tower.svg)

1. The **base** is 0.5 m high. Its center is at `0 + 0.5 / 2 = 0.25`.
   That puts its top face at Y = 0.5.
2. The **tower** stands on that face. Its height is 2 m, so its center
   is at `0.5 + 2 / 2 = 1.5`. Its top reaches Y = 2.5.

```sh
cargo run -- bake examples/box.puppet -o output/tower.glb
```

Open `output/tower.glb` and look at the model from the front. The two parts
touch but remain separate objects. Changing one does not move the other.

## Add a cap

Copy the two blocks above into `tower.puppet` and append this third block
after the last closing brace.

```puppet
Box cap {
    width: 1.5
    height: 0.2
    depth: 1.5
    position_y: 2.6
}
```

```sh
cargo run -- bake tower.puppet -o output/capped.glb
```

The cap overhangs the tower by 0.25 m on each side. Its bottom is at
`2.6 - 0.2 / 2 = 2.5`, exactly level with the top of the tower.

**Try a taller tower.** Change the tower's `height` from `2` to `3`. Keep the
base fixed. What else has to move?

<details>
<summary>Check your coordinates</summary>

Set <code>position_y: 2</code> on the tower. Its top now reaches Y = 3.5, so set
<code>position_y: 3.6</code> on the cap. Bake the file again to see the result.
</details>
