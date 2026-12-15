# Puppet

[![CI](https://github.com/ya7on/puppet/actions/workflows/ci.yml/badge.svg?branch=master&event=push)](https://github.com/ya7on/puppet/actions/workflows/ci.yml)
[![Line coverage](https://codecov.io/gh/ya7on/puppet/branch/master/graph/badge.svg)](https://app.codecov.io/gh/ya7on/puppet)
[![The Puppet Book](https://img.shields.io/badge/book-read_online-blue)](https://ya7on.github.io/puppet/)
[![License: GPL v3](https://img.shields.io/badge/license-GPL_v3-orange)](LICENSE)

Puppet builds binary glTF models (`.glb`) and PNG textures from a text description. Combine shapes, position them in meters and give them materials.
Each shape becomes a separate mesh node with its own transform and UVs.

[The Puppet Book](https://ya7on.github.io/puppet/) · [First model](https://ya7on.github.io/puppet/first-model.html) · [Property index](https://ya7on.github.io/puppet/properties.html) · [Examples](examples/) · [Errors and warnings](https://ya7on.github.io/puppet/errors.html)

## Build a model

Install [Git](https://git-scm.com/downloads) and [rustup](https://rustup.rs/).
If you already have the repository, start with `rustup toolchain install`
in its root directory.

```sh
git clone https://github.com/ya7on/puppet.git
cd puppet
rustup toolchain install
cargo run -- check examples/figure.puppet
cargo run -- bake examples/figure.puppet
```

`check` prints `OK`. `bake` prints the path to the saved file. Open
`examples/figure.glb` in a glTF viewer. The [source](examples/figure.puppet)
uses a capsule for the body and a sphere for the head. Change the color
in `Material jade` and bake again to recolor both parts.

## Write your own model

Save this as `stand.puppet` in the repository root.

```puppet
Spatial assembly {
    Material blue { albedo_color: #2463EB roughness: 0.25 }

    Box base {
        width: 1
        height: 0.2
        depth: 1
        position_y: 0.1
    }

    Sphere ball { radius: 0.3 position_y: 0.5 material: blue }
}

Model { input: assembly output: "stand.glb" }
```

```sh
cargo run -- bake stand.puppet
```

Open `stand.glb`. The white base sits on the ground and the blue ball
rests on top. Each position marks the **center** of a shape. The top of
the base is at 0.1 + 0.1 = 0.2 m. The bottom of the ball is at
0.5 − 0.3 = 0.2 m. Try `position_y: 0.6` on the ball to leave a 10 cm gap.

## Share dimensions

Declare numeric [constants](https://ya7on.github.io/puppet/constants.html)
outside blocks. Use them in any order. Names are unique across constants
and objects in the file.

```puppet
const width = 0.06
const gap = 0.004
const span = width * 3 + gap * 2

Box panel { width: span height: width depth: 0.01 position_y: width / 2 }
Model { input: panel output: "panel.glb" }
```

Numeric properties and array elements accept `+`, `-`, `*`, `/`, unary minus
and parentheses. Division always returns a Float. Use integer expressions
such as `segments: 2 * 3` for whole-number properties.
Try changing `card_width` in the [three reels example](examples/reels.puppet).

## Choose what to export

Every built-in class can start a block. A file needs at least one `Model`
or `Texture`. A plain `Resource` requires `output` and writes no file.

Declare a [Model](https://ya7on.github.io/puppet/model.html) for each GLB.
Use `input` to name a shape or a `Spatial` group. Puppet exports that
node and its descendants with their local transforms. Select animations
explicitly with `animations: [jump]`. Omit the list for a static model.
Set `output` to a unique path relative to the UTF-8 `.puppet` file.
On Windows, omit the drive letter.
For example, add this block to `stand.puppet` to also save the ball alone.

```text
Model { input: ball output: "parts/ball.glb" }
```

## Generate a texture

A file can contain just a [Texture](https://ya7on.github.io/puppet/texture.html).
Save this example as `grain.puppet` and run `puppet bake grain.puppet`.

```puppet
WhiteNoise grain { seed: 7 scale: 128 }
Texture { input: grain width: 512 height: 256 output: "grain.png" }
```

Each side defaults to 512 pixels and accepts 1 through 4096.
`WhiteNoise` produces repeatable gray values. `seed` defaults to 0.
`scale` counts cells per axis and defaults to 256. Use a positive
integer up to 4294967295. A material in the same file can reference
the output path directly. Add these blocks to `grain.puppet` and run
`puppet bake grain.puppet` to save the PNG and a textured GLB together.

```text
Material speckle { albedo_texture: "grain.png" }
Sphere bead { radius: 1 material: speckle }
Model { input: bead output: "bead.glb" }
```

### Mix two sources

Use the name of any [Mix](https://ya7on.github.io/puppet/mix.html) as
another node's input. Both `a` and `b` are required. `factor` is the
share of `b` from 0 to 1 and defaults to 0.5. Cycles are invalid.

```puppet
WhiteNoise coarse { scale: 16 }
WhiteNoise fine { seed: 2 scale: 256 }
Mix base { a: coarse b: fine factor: 0.25 }
Mix finish { a: base b: fine }
Texture { input: finish output: "mix.png" }
```

`TextureNode` and `Noise` produce solid black, even with a custom seed.
Use `WhiteNoise` for grain. A plain `Blend` requires both inputs and
passes through `a`. Use `Mix` to control their proportions.

## Choose a shape

Each exported model needs at least one shape. Write one block per object.
Blocks can nest inside any other block. Names are optional, case-sensitive
and unique across the file. Write each property once, in any order.
Use `//` for comments. See [files and blocks](https://ya7on.github.io/puppet/syntax.html).

| Shape | Required properties in meters | Example |
| --- | --- | --- |
| [Box](https://ya7on.github.io/puppet/box.html) | `width` along X, `height` along Y, `depth` along Z | [Stacked boxes](examples/box.puppet) |
| [Plane](https://ya7on.github.io/puppet/plane.html) | `width` and `depth`. One visible side faces +Y. | [Floor and wall](examples/plane.puppet) |
| [Cylinder](https://ya7on.github.io/puppet/cylinder.html) | `radius_top`, `radius_bottom`, `height`. Set one radius to zero for a cone. | [Tower with a roof](examples/cylinder.puppet) |
| [Sphere](https://ya7on.github.io/puppet/sphere.html) | `radius` | [Figure](examples/figure.puppet) |
| [Capsule](https://ya7on.github.io/puppet/capsule.html) | `radius` and total `height` including both ends. Height must be at least twice the radius. | [Figure](examples/figure.puppet) |
| [Torus](https://ya7on.github.io/puppet/torus.html) | `radius_inner` and `radius_outer` measured from the center. The outer radius must be larger. | [Ring](examples/torus.puppet) |
| [Prism](https://ya7on.github.io/puppet/prism.html) | `width`, `height` and `depth`. Optional `left_to_right` places the ridge from left (`0`) to right (`1`), default `0.5`. | [Roof](examples/prism.puppet) |
| [ExtrudedPolygon](https://ya7on.github.io/puppet/extruded-polygon.html) | `points` as local `[x, z]` pairs and `height` along Y | [L-shaped step](examples/extruded_polygon.puppet) |

```puppet
ExtrudedPolygon wedge { points: [[0, 0], [2, 0], [0, 1]] height: 0.5 }

Model { input: wedge output: "wedge.glb" }
```

Trace one convex or concave outline with at least three distinct points.
Use commas between coordinates and between points. Puppet closes the outline automatically.
Edges cannot cross or overlap, even if one lies entirely inside another.
Holes are unsupported. The ends sit at
±half the height. The outline keeps its local coordinates, so the pivot
in this example is halfway up the edge at `[0, 0]`.

Use positive dimensions except for the tip of a cone. Write numbers
like `2` or `0.5` without units or exponents. Round shapes accept an
integer `segments` from 3 to 256 (default `32`). See
[numeric limits](https://ya7on.github.io/puppet/types.html#bounds-and-precision).

`Sphere`, `Capsule`, `Cylinder` and `Torus` use smooth shading by default
(`smooth_faces: true`). Set [`smooth_faces: false`](https://ya7on.github.io/puppet/properties.html#smooth_faces)
to show individual faces without changing the outline. Cylinder caps always
stay flat. For a hexagonal column, use `segments: 6` and `smooth_faces: false`.

## Group parts

Use `Object` to organize declarations and `Spatial` to move several parts together.
Shapes can also have children. In this model the sphere rests on the box.

```puppet
Spatial stand {
    position_y: 1
    Box base { width: 1 height: 0.2 depth: 1 }
    Sphere ball { radius: 0.3 position_y: 0.4 }
}

Model { input: stand output: "stand.glb" }
```

The ball's center is 1.4 m above the ground. Each shape or `Spatial` uses
the local axes of its nearest enclosing shape or `Spatial`. Without one it
uses world coordinates. The GLB preserves this hierarchy. `Object`, `Model`, `Material`,
`Animation` and `Track` add no scene nodes. Assign materials explicitly with `material`.
Blocks, arrays and parentheses together can nest up to 32 levels.

Try the [character example](examples/hierarchy.puppet) or
[turn the head and eyes together](https://ya7on.github.io/puppet/hierarchy.html).

## Position, rotation and scale

[Coordinates](https://ya7on.github.io/puppet/coordinates.html) use +X for
right, +Y for up and +Z for front. Puppet applies the following
[transforms](https://ya7on.github.io/puppet/transforms.html) in order.
Set only the axes you need.

| Step | Properties | Default per axis |
| --- | --- | --- |
| Scale along local axes | `scale_x`, `scale_y`, `scale_z` | `1` (positive multipliers only) |
| Rotate about the local origin in Y, X, Z order | `rotation_y`, `rotation_x`, `rotation_z` | `0` degrees |
| Move the local origin along parent axes (world axes at the root) | `position_x`, `position_y`, `position_z` | `0` meters |

## Animate a model

```puppet
Sphere ball { radius: 0.5 position_y: 0.5 }
Animation jump {
    tracks: [lift]
    Track lift {
        target: ball
        parameter: "position_y"
        keys: [[0, 0.5, "ease_out"], [0.5, 2, "ease_in"], [1, 0.5]]
    }
}

Model { input: ball animations: [jump] output: "jump.glb" }
```

Each `[time, value]` key sets a local position, rotation or positive scale
component on a shape or `Spatial`. Times are strictly increasing, nonnegative
seconds. Add a quoted [mode](https://ya7on.github.io/puppet/track.html#keys)
to control the transition to the next key. Choose `"linear"` (default),
`"ease_in"`, `"ease_out"` or `"ease_in_out"`. Omit the mode on the last key.
The ball slows as it rises and accelerates as it falls.

Puppet holds the first and last values outside the keyed interval.
Each GLB animation plays for the duration of its longest track. Only
explicitly listed tracks participate, with one per object and component.
Use a viewer to play or loop the result. If a turn gives P005 because
the intermediate times are too close, move the keys farther apart.

Try [a jumping character](examples/jump.puppet) and the
[animation tutorial](https://ya7on.github.io/puppet/jump.html).

## Materials and UVs

Assign a [material](https://ya7on.github.io/puppet/material.html) by name
with `material: blue`. Any number of shapes can share it. Shapes without
a reference share one default material with the values below.

| Property | Values | Default |
| --- | --- | --- |
| `albedo_color` | Opaque sRGB color in `#RRGGBB` form | `#FFFFFF` (white) |
| `metallic` | From nonmetal (`0`) to metal (`1`) | `0`, or `1` with a metallic map |
| `roughness` | From smooth (`0`) to rough (`1`) | `1` |

[Compare reflections](examples/materials.puppet) or try the
[textured bead](examples/textures.puppet) with any combination of these maps.

```puppet
Material enamel {
    albedo_texture: "textures/enamel.png"
    metallic_texture: "textures/metallic.png"
    roughness_texture: "textures/roughness.png"
}

Sphere bead { radius: 1 segments: 96 material: enamel }

Model { input: bead output: "bead.glb" }
```

Use PNG or JPEG paths relative to the `.puppet` file. A path matching
a [Texture output](examples/speckle.puppet) uses its newly generated
pixels, even when an older file exists. A symbolic link to that output
also works before the first bake. Other maps load from disk.
The color tints the opaque sRGB image. Metallic and roughness multiply
linear grayscale maps (red channel). Those two maps must match in size
when used together.
`check` validates the images. `bake` embeds them in the GLB using the
[generated UVs](https://ya7on.github.io/puppet/uv.html). UVs are fixed.

## Command reference

Run these commands from the repository root. If `puppet` is on your path,
replace `cargo run --` with `puppet`.

| Command | Result |
| --- | --- |
| [`cargo run -- check <INPUT>`](https://ya7on.github.io/puppet/check.html) | Validate the source, textures and animation samples without keeping generated frames or writing a file. |
| [`cargo run -- bake [--open] <INPUT>`](https://ya7on.github.io/puppet/bake.html) | Save PNGs first, then GLBs. Add `--open` to view the first GLB. |

An explicit input path overrides `PUPPET_INPUT`. Puppet creates missing
directories and prints saved paths in bake order, preserving declaration order within each group. It refuses to
overwrite the source file or an external input texture. All exports finish before
any file is replaced. Each replacement is atomic, so a filesystem failure
during publication may leave some files updated.

## Troubleshooting

Both commands print diagnostics to standard error. Follow the link in
the message to the [error catalog](https://ya7on.github.io/puppet/errors.html).
For example, [P005](https://ya7on.github.io/puppet/errors.html#p005)
on `segments: 8.0` means the property needs an integer. Write `segments: 8`.

| Exit code | Meaning |
| --- | --- |
| `0` | Success, even if a material is unused ([W001](https://ya7on.github.io/puppet/errors.html#w001)) or the viewer fails to open. |
| `1` | Source, file or export error. |
| `2` | Missing or invalid command-line arguments. |
