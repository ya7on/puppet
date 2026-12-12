# Turn a character’s head

Build a character whose head turns independently of its body. Open
`examples/hierarchy.puppet` and bake it from the repository root.

```sh
cargo run -- check examples/hierarchy.puppet
cargo run -- bake examples/hierarchy.puppet -o output/hierarchy.glb
```

```puppet
{{#include ../../examples/hierarchy.puppet}}
```

## Find the pivot

The body is 2 m tall. Its center is at the origin of `character`, 1 m
above the ground. The head sits 1.5 m above that center, so its 0.5 m
radius puts the bottom of the skull exactly on top of the body at Y = 2 m.

Open the GLB in a viewer with a scene tree. Each [Spatial](spatial.md)
gives you a pivot with no mesh. The [Object](object.md) blocks organize
the source. The eyes are direct children of the head in the GLB.

```text
character
├── body
└── head
    ├── skull
    ├── left_eye
    └── right_eye
```

## Turn the face

Change `rotation_y` on `head` from `30` to `90` and bake again.
Both eyes turn from the front toward +X. The body stays put.
At 90 degrees, the eyes' local Z offset of 0.44 m becomes their world X
coordinate. Their world Y coordinate stays at 2.5 m.

Try moving `rotation_y` to `skull` instead. A sphere looks the same
after rotation, and its siblings stay in place. To move both the body and
the face, change `position_x` on `character`.

## Share the paint

The two eyes use `ink` because each sets `material: ink`. Remove that
property from one eye and bake again. That eye turns white. You can move
the `ink` declaration into `eyes` without changing either color because
[names are visible across the file](names.md#scope).
