# Puppet

[![CI](https://github.com/ya7on/puppet/actions/workflows/ci.yml/badge.svg?branch=master&event=push)](https://github.com/ya7on/puppet/actions/workflows/ci.yml)
[![Line coverage](https://codecov.io/gh/ya7on/puppet/branch/master/graph/badge.svg)](https://app.codecov.io/gh/ya7on/puppet)
[![The Puppet Book](https://img.shields.io/badge/book-read_online-blue)](https://ya7on.github.io/puppet/)
[![License: GPL v3](https://img.shields.io/badge/license-GPL_v3-orange)](LICENSE)

Puppet builds a 3D model from a `.puppet` text file and saves it as a binary glTF
file (`.glb`).

Start with [your first model](https://ya7on.github.io/puppet/first-model.html).
[The Puppet Book](https://ya7on.github.io/puppet/) covers the
[language](https://ya7on.github.io/puppet/syntax.html),
[built-in classes](https://ya7on.github.io/puppet/reference.html#built-in-classes),
[properties](https://ya7on.github.io/puppet/properties.html) and
[diagnostics](https://ya7on.github.io/puppet/errors.html).

## Build a model

Install [rustup](https://rustup.rs/), then run these commands from the repository
root to install the project's Rust toolchain and build the example.

```sh
rustup toolchain install
cargo run -- bake examples/box.puppet -o output/box.glb
```

Open `output/box.glb` in a glTF viewer. You should see a tower standing on a base.
To open the model automatically in your default application for `.glb` files,
add `--open`. If the system reports a launch error, Puppet prints a warning
and keeps the successful build.

```sh
cargo run -- bake --open examples/box.puppet -o output/box.glb
```

## Check a source file

Use `puppet check <INPUT>` to run the same source checks as `bake` without
writing a model. The input path defaults to `PUPPET_INPUT`.

```sh
cargo run -- check examples/box.puppet
```

Puppet prints `OK` and exits with code `0` on success. A read or validation
error produces diagnostics on standard error and exit code `1`. Invalid
arguments give exit code `2`. The check skips GLB export and output paths.

## Describe a box

```puppet
Box base {
    width: 4
    height: 0.5
    depth: 3
    position_y: 0.25
}

Box tower {
    width: 1
    height: 2
    depth: 1
    position_y: 1.5
}
```

Use one or more top-level `Box`, `Plane`, `Cylinder`, `Sphere` or `Capsule` blocks. Class names are
case-sensitive. Write property names in lowercase. Blocks cannot nest.
Names are optional and must be unique. Use letters A–Z or a–z, digits and
underscores. A name cannot start with a digit. A `//` comment ends at the
next line break, including Unicode line and paragraph separators.

Write properties in any order. Use meters for all lengths and coordinates.
In the [local coordinate system](https://ya7on.github.io/puppet/coordinates.html),
+X points right, +Y up and +Z toward the front. Rings on cylinders,
spheres and capsules start at the back (−Z) and run toward the left (−X).

Write integers or decimals such as `2` or `0.5` without units or
exponents. Separate a number from the next property with whitespace or a
`//` comment and a line break. Lengths and transform values must fit finite 32-bit floats. Nonzero
values must stay nonzero. Widths, heights and depths must remain
positive when halved.

| Property | Meaning | Default |
| --- | --- | --- |
| `width` | Positive length along X | Required |
| `height` | Positive length along Y | Required |
| `depth` | Positive length along Z | Required |
| `material` | Name of a `Material` | Shared default material |

## Describe a plane

```puppet
Plane floor { width: 6 depth: 4 }
```

A plane is a one-sided rectangle with no thickness. Set both `width` along X
and `depth` along Z to positive lengths in meters. The center defaults to
the origin and the front faces up (+Y). Use `rotation_x: 90` for a wall
facing +Z or `rotation_x: 180` for a ceiling facing down.

Build a floor and a wall with a shared material.

```sh
cargo run -- bake examples/plane.puppet -o output/plane.glb
```

## Transform any shape

Set only the axes you need. The base above is 0.5 m tall, so
`position_y: 0.25` puts its bottom at ground level.

| Properties | Meaning | Default per axis |
| --- | --- | --- |
| `position_x`, `position_y`, `position_z` | Center in meters | `0` |
| `rotation_x`, `rotation_y`, `rotation_z` | Turn around each local axis in degrees | `0` |
| `scale_x`, `scale_y`, `scale_z` | Positive multiplier along each local axis | `1` |

Puppet scales along local axes, rotates about the center in local Y, X, Z
order, then moves the center. Positive angles follow the right-hand rule.

```puppet
Box beam {
    width: 0.2
    height: 2
    depth: 0.2
    scale_y: 1.5
    rotation_z: -90
    position_y: 0.1
}
```

The beam grows to 3 m along its local Y axis, turns to lie along X and
rests on the ground.

```sh
cargo run -- bake examples/beam.puppet -o output/beam.glb
```

## Describe a cylinder

```puppet
Cylinder pillar {
    radius_top: 0.3
    radius_bottom: 0.5
    height: 2
    segments: 12
    position_y: 1
}
```

Set both radii in meters and a positive `height`. Equal radii make a
straight cylinder. Different radii taper the sides. Either radius can be
zero to make a cone, provided the other is positive. Negative radii are
invalid. Each radius reaches a corner of the end polygon.

The cylinder stands along local Y. The pillar above runs from Y = 0 to Y = 2.
Each nonzero end is closed. Set `segments` to an integer from 3 to 256
to control the number of flat sides. It defaults to 32. Very small radii
must still produce distinct corners after rounding.

Build a tower with a square foundation, tapered base and pointed roof.

```sh
cargo run -- bake examples/cylinder.puppet -o output/cylinder.glb
```

## Describe a sphere and a capsule

```puppet
Capsule body { radius: 0.3 height: 1.4 position_y: 0.7 }
Sphere head { radius: 0.25 position_y: 1.65 }
```

Both shapes require a positive `radius` in meters. A capsule stands along local Y.
Its required `height` includes both hemispheres and must be at least twice
the radius. At exactly twice the radius it forms a sphere.

Both shapes use smooth shading. Set `segments` to an integer from 3 to 256 around the circumference
(default 32). Vertical detail follows automatically. If rounding merges
rings or sectors, increase the radius or reduce the segment count.
If the straight section is too short to represent, increase the height.

Build the figure with a shared material.

```sh
cargo run -- bake examples/figure.puppet -o output/figure.glb
```

## Set a material

```puppet
Material red { albedo_color: #FF0000 }

Box cube { width: 1 height: 1 depth: 1 material: red }
```

Use six hexadecimal digits (`#RRGGBB`) for an sRGB color. A [material](https://ya7on.github.io/puppet/material.html)
can be shared by any number of shapes. Give it a unique name and declare
it at the top level in any order.

| Property | Meaning | Default |
| --- | --- | --- |
| `albedo_color` | Opaque sRGB color | `#FFFFFF` (white) |
| `metallic` | From nonmetal (`0`) to metal (`1`) | `0` |
| `roughness` | From smooth (`0`) to rough (`1`) | `1` |

Both numbers accept decimals from 0 to 1 inclusive. Shapes without a
`material` share one material with these defaults. For polished metal,
try `Material steel { metallic: 1 roughness: 0.15 }` and set `material: steel`
on the shape.

Both `check` and `bake` print [`warning[W001]`](https://ya7on.github.io/puppet/errors.html#w001)
to standard error for each unused material, including unnamed ones. Assign
the material to a shape or remove its declaration. The warning keeps the
exit code at `0` on success. Unused materials stay out of the GLB.

```sh
cargo run -- bake examples/red_cube.puppet -o output/red_cube.glb
cargo run -- bake examples/materials.puppet -o output/materials.glb
```

## Apply an image in a 3D editor

Every exported shape includes [UV coordinates](https://ya7on.github.io/puppet/uv.html)
in `TEXCOORD_0`. A plane uses the full image and a box uses a 3 × 2 grid.
The seam on round shapes runs along the back (−Z). Assign an image in
your editor. Puppet supports solid colors in source files and generates
the UV layout automatically. Stretching the model can stretch the image.

## Paths

`puppet bake [--open] <INPUT> [-o <OUTPUT>]` accepts relative and absolute paths.
Without `-o` or `--output`, Puppet saves the model beside the source with
the extension changed to `.glb`. It creates missing directories and replaces
the output on success. If the output path resolves to the source file,
Puppet reports `P006`, exits with code `1` and leaves the source unchanged.

On success, `bake` prints the saved path and `check` prints `OK` to standard
output. Both commands ignore a closed pipe and warn on other printing errors.
The exit code stays at `0`.

You can also set `PUPPET_INPUT` and `PUPPET_OUTPUT`. Command-line paths take
precedence over environment variables.

```sh
PUPPET_INPUT=examples/cube.puppet PUPPET_OUTPUT=output/cube.glb cargo run -- bake
```

## Troubleshooting

Puppet groups errors into [seven classes](https://ya7on.github.io/puppet/errors.html).
For example, `error[P005]` means a value is invalid. If `material` names a
shape, Puppet highlights both the reference and the shape's declaration.
For an unknown property (`P003`), check the list of accepted properties.
The help line suggests a fix
and links to the [matching section](https://ya7on.github.io/puppet/errors.html#p005).
Use `puppet --help`, `puppet check --help` or `puppet bake --help` for the full catalog link.
File errors (`P006`) and GLB export errors (`P007`) show the affected path
and any underlying cause.
