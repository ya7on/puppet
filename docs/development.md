# Developing Puppet

Read the [architecture overview](architecture.md) for crate responsibilities
and [runtime behavior](runtime.md) for the execution flow.
[AGENTS.md](../AGENTS.md) lists project guidelines and required checks.

## Continuous integration

[rust-toolchain.toml](../rust-toolchain.toml) pins the Rust version and includes
rustfmt and Clippy for local development and CI. Run `rustup toolchain install`
from the workspace root after cloning or updating the toolchain file.

[GitHub Actions](../.github/workflows/ci.yml) runs these checks on Ubuntu for
pull requests and pushes to `master`.

```sh
cargo fmt --all --check
cargo check --workspace --locked
cargo clippy --workspace --all-targets --locked -- -D warnings
cargo test --workspace --locked
cargo llvm-cov --workspace --locked --fail-under-lines 95 --show-missing-lines
```

Use `cargo fmt --all` to fix formatting. Clippy treats warnings as errors.
The `--locked` flag prevents Cargo from updating `Cargo.lock` during CI.

## User book

Run these commands from the workspace root to install
[mdBook](https://rust-lang.github.io/mdBook/), build the book and preview it.

```sh
cargo install mdbook --version 0.5.4 --locked
mdbook build book
mdbook serve book --open
```

Edit chapters in [book/src](../book/src/) and list them in
[SUMMARY.md](../book/src/SUMMARY.md). The tutorials include the source files
from [examples](../examples/) directly. Run the example commands when changing
them. The generated HTML goes to `target/book/`.

The CLI links directly to headings in [the error catalog](../book/src/errors.md).
Use the code alone as the heading, for example `## P005`. mdBook generates
`#p005` for that heading. Keep the uppercase alias for readers who enter the
printed code in the URL. Give each section a title, an example and a fix.
Check the matching fragment in `target/book/errors.html` after editing the book.

After the checks pass on a push to `master`, CI calls the
[Book workflow](../.github/workflows/book.yml) to publish the book and
[coverage report](https://ya7on.github.io/puppet/coverage/) together on
GitHub Pages using the `book` environment.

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

CI saves the HTML report and `badge.json` in the `coverage` artifact for
seven days. The README badge uses Shields.io to display the workspace line
coverage from the latest published report. Pull requests produce an artifact
without updating the public badge.

## Validating GLB output

To check the exported assets independently, bake both examples and run the
[Khronos glTF Validator](https://github.com/KhronosGroup/glTF-Validator)
command-line tool on each file.

```sh
cargo run -- bake examples/box.puppet -o output/box.glb
cargo run -- bake examples/cube.puppet -o output/cube.glb
gltf_validator output/box.glb
gltf_validator output/cube.glb
```

Check each report for errors and warnings. The round-trip tests in
`puppet-gltf` also compare the decoded geometry and transforms with the input
scene, which the validator cannot check.
