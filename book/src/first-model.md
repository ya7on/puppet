# Bake your first model

Puppet turns a text file into a 3D model. You describe each part as a box, cylinder, sphere or capsule,
give it dimensions in meters and place it in the scene. Running `bake` produces
a single binary glTF file (`.glb`) you can open in a viewer or import into a
3D editor.

Already writing a model? Jump to the [syntax](syntax.md), [types](types.md),
[boxes](box.md), [cylinders](cylinder.md), [spheres](sphere.md), [capsules](capsule.md),
[check](check.md), [bake](bake.md)
or [error and warning codes](errors.md).

## Set up Puppet

Install [Git](https://git-scm.com/downloads) and [rustup](https://rustup.rs/).
If you already have a checkout, start in the repository root and run just the
last command.

```sh
git clone https://github.com/ya7on/puppet.git
cd puppet
rustup toolchain install
```

Run the commands in this book from that directory. Cargo builds Puppet on the
first run and passes everything after `--` to the program.

## Start with a cube

Open `examples/cube.puppet` in a text editor. It contains one block.

```puppet
{{#include ../../examples/cube.puppet}}
```

The class `Box` selects the shape. The name `cube` identifies the part in your
viewer. The cube has `width`, `height` and `depth` set to `1`, so each edge
is one meter long.

To check the source before writing a model, run the following command.

```sh
cargo run -- check examples/cube.puppet
```

If Puppet prints `OK`, bake the cube.

```sh
cargo run -- bake examples/cube.puppet -o output/cube.glb
```

Puppet prints `output/cube.glb` when the file is ready. Open it in a glTF
viewer. The cube omits `position_x`, `position_y` and `position_z`, so its center is at the origin. Half
of the cube lies below the ground plane at Y = 0.

## Make your own model

Save this as `step.puppet` in the repository root.

```puppet
Box step {
    width: 1
    height: 0.2
    depth: 0.4
    position_y: 0.1
}
```

```sh
cargo run -- bake step.puppet -o output/step.glb
```

The step is 20 cm high. Its center is 10 cm above the ground, so its bottom
rests exactly on the ground. Change `width` to `2`, bake again and reopen
the file. The step doubles in width and stays centered.

Next, [place a second box on top of the first](tower.md).
