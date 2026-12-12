# Puppet

Puppet is an experimental language for describing 3D models. The `bake` command
prints the selected `.puppet` path and reports that model generation is unavailable.
**It does not read the file or create a `.glb` model.**

## Run the CLI

Install Rust and Cargo, then run either command from the repository root.

```sh
cargo run -- bake examples/cube.puppet
PUPPET_INPUT=examples/cube.puppet cargo run -- bake
```

The command-line argument takes precedence over `PUPPET_INPUT`. If neither
supplies a path, the command exits with an error.

Run `cargo run -- bake --help` for help.
