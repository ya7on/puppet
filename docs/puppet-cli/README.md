# puppet-cli

This crate builds the `puppet` executable. It uses `clap` in
[main.rs](../../crates/puppet-cli/src/main.rs) to parse command-line arguments
and environment variables.

## `puppet bake <INPUT>`

`INPUT` is the path to a `.puppet` file. If you omit the argument, the CLI uses
`PUPPET_INPUT`. Run either example from the workspace root.

```sh
cargo run -- bake examples/cube.puppet
PUPPET_INPUT=examples/cube.puppet cargo run -- bake
```

| Input | Output on stderr | Exit code |
| --- | --- | --- |
| Path supplied | Selected path and a message that `bake` is unimplemented | `0` |
| No path supplied | Missing argument error and usage instructions | `2` |

The command does not check whether the file exists, read it, or create a `.glb` file.

Run `cargo test -p puppet-cli` to execute the [integration tests](../../crates/puppet-cli/tests/bake.rs).
