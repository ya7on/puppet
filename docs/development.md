# Developing Puppet

Read the [architecture overview](architecture.md) for crate responsibilities
and [runtime behavior](runtime.md) for the execution flow.
[AGENTS.md](../AGENTS.md) lists project guidelines and required checks.

## Tests and coverage

Run `cargo test --workspace` to test all crates. Aim for 100% line coverage.
The workspace minimum is 95%.

Install the coverage tools before the first run.

```sh
rustup component add llvm-tools-preview
cargo install cargo-llvm-cov
```

The following command runs the tests, lists uncovered lines, and fails if
workspace line coverage falls below 95%.

```sh
cargo llvm-cov --workspace --fail-under-lines 95 --show-missing-lines
```

Run `cargo llvm-cov --workspace --open` to view the HTML report in a browser.
