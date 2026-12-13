# Bake your first model

Build a one-meter cube, then change its dimensions to make a step.
You'll use [`check`](check.md) to validate a source file and
[`bake`](bake.md) to export a binary glTF file (`.glb`).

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

Open `examples/cube.puppet` in a text editor. Its `Model` block selects the cube and names the output file.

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
cargo run -- bake examples/cube.puppet
```

Puppet prints `examples/cube.glb` when the file is ready. Open it in a glTF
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

Model { input: step output: "step.glb" }
```

```sh
cargo run -- bake step.puppet
```

The step is 20 cm high. Its center is 10 cm above the ground, so its bottom
rests exactly on the ground. Change `width` to `2`, bake again and reopen
the file. The step doubles in width and stays centered.

Next, [place a second box on top of the first](tower.md).
