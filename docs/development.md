# Developing Puppet

Read the [architecture overview](architecture.md) for crate responsibilities
and [runtime behavior](runtime.md) for the execution flow.
[AGENTS.md](../AGENTS.md) lists project guidelines and required checks.

## Continuous integration

[GitHub Actions](../.github/workflows/ci.yml) runs the following checks on
Ubuntu with stable Rust for pull requests and pushes to `master`.
Run them from the workspace root to reproduce CI locally.

```sh
cargo fmt --all --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
```

Use `cargo fmt --all` to fix formatting. Clippy treats warnings as errors.
The `--locked` flag prevents Cargo from updating `Cargo.lock` during CI.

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
