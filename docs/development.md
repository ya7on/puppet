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
cargo llvm-cov --workspace --locked --lcov --output-path target/lcov.info
cargo llvm-cov report --fail-under-lines 95 --show-missing-lines
```

Use `cargo fmt --all` to fix formatting. Clippy treats warnings as errors.
The `--locked` flag prevents Cargo from updating `Cargo.lock` during CI.

## User book

Run these commands from the workspace root to install
[mdBook](https://rust-lang.github.io/mdBook/), build the book and preview it.

```sh
cargo install mdbook --version 0.5.4 --locked
mdbook build book
cargo build --locked -p puppet-cli
python3 -B -m unittest discover -s book
python3 book/verify.py
mdbook serve book --open
```

Edit chapters in [book/src](../book/src/) and list them in
[SUMMARY.md](../book/src/SUMMARY.md). The tutorials include the source files
from [examples](../examples/) directly. Run the example commands when changing
them. The generated HTML goes to `target/book/`.

Use the [reference guide](../book/src/reference.md) for navigation and keep
setup steps in the tutorials. Give each language rule a descriptive heading,
a valid example and a link to the relevant diagnostic for invalid values.
Use `puppet` fences for complete models and `text` for invalid examples or
fragments. [The verifier](../book/verify.py) uses the Python 3 standard library
to check local chapter links, images and fragments, then runs `puppet check`
on the rendered examples. It copies [texture inputs](../examples/textures/)
beside the temporary source files so relative paths resolve. The unused material example produces an expected
`W001` warning.

Under **Built-in classes**, give each [class](../crates/puppet-core/src/classes.rs)
its own page and nest it under its direct parent in the summary. State its
purpose and how it affects the exported scene. Link to its direct parent
if it has one. Omit lists of subclasses from class pages.
List all accepted properties, including inherited ones,
with their values, units, defaults or required status and defining class.
Describe child block rules and show a working example using that class.
See [Box](../book/src/box.md) and [Spatial](../book/src/spatial.md).

Keep the [property index](../book/src/properties.md) in sync with the
declarations. Use the exact property spelling as its fragment both in the
index and on the defining class. Compare meanings when several classes
define the same name. Include [inherited properties](../book/src/inherited.md)
after a shape's own table. Check the rendered page at phone and desktop widths
in both light and dark themes. Preserve existing fragments when renaming headings.

The CLI links directly to headings in [the error catalog](../book/src/errors.md).
Use the code alone as the heading, for example `## P005`. mdBook generates
`#p005` for that heading. Keep the uppercase alias for readers who enter the
printed code in the URL. Give each section a title, an example and a fix.
Check the matching fragment in `target/book/errors.html` after editing the book.

For pull requests that change the book, examples or its workflow, the
[Book workflow](../.github/workflows/book.yml) uploads a `puppet-book` preview.
Extract the archive and open `index.html`. Only pushes to `master` publish the
verified book to GitHub Pages using the `book` environment.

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

CI uploads the LCOV report to [Codecov](https://app.codecov.io/gh/ya7on/puppet)
even when coverage falls below 95%. Codecov requires authentication for
repository branches, so CI uses GitHub OIDC. The README badge tracks `master`.

## Check memory benchmark

On macOS or Linux, compare peak resident memory for one clip and eight
clips sharing a dense rotation track. Run from the workspace root.

```sh
cargo build --release --locked -p puppet-cli
python3 crates/puppet-cli/benches/check_memory.py
```

The benchmark reports the median of three processes per case. Each clip
requires 32 intervals of 4096 steps. Compare both cases on the same host.
The validator keeps the source keys and merged times, so the peak should
stay close as clips reuse the track. Absolute memory varies by platform.

## GLB golden tests

The [CLI integration tests](../crates/puppet-cli/tests/golden/main.rs) run as
part of the workspace tests on Ubuntu. From the workspace root, run the
whole suite, a group or one model.

```sh
cargo test --locked -p puppet-cli --test golden
cargo test --locked -p puppet-cli --test golden -- animations::
cargo test --locked -p puppet-cli --test golden -- --exact round::sphere
```

Each model in [`tests/golden`](../crates/puppet-cli/tests/golden/) has a separate
Rust test named after its group and file stem. For example,
[`round.rs`](../crates/puppet-cli/tests/golden/round.rs) holds the expected
SHA-256 digests for the [sphere and capsule models](../crates/puppet-cli/tests/golden/round/).
Each test bakes its model into a temporary directory.
The digests cover the whole GLB and the raw JSON and BIN chunk payloads,
including padding. The whole-file hash also covers the headers.
A JSON change can affect names, transforms, materials, animation targets
or accessor metadata. A BIN change affects packed mesh data or animation
times and values. These fixtures detect regressions in the sampled outputs. Other
platforms may produce different bytes for floating-point calculations.

The round shapes cover segment limits and counts on either side of changes
in the number of latitude bands or tube sides. Other groups cover polygon
winding and seams, floating-point limits, material references, transforms,
nested groups and mixed scenes. Equivalent inputs share expected hashes.
Cases that only change a transform or material can share a BIN hash.

The [animation models](../crates/puppet-cli/tests/golden/animations/) cover
multiple targets, shared tracks, interpolation modes and compound turns.
The [animation export tests](../crates/puppet-gltf/tests/animation.rs) also
check decoded values and motion between keys. Run them with
`cargo test --locked -p puppet-gltf --test animation`.

To add a case, place a small `.puppet` file in the appropriate group directory.
Use a Rust identifier as the file stem and add it to the matching
module's `golden_tests!` invocation with empty strings
for the three hashes. Run its test, inspect the output and copy the actual
digests into the new case. The `every_fixture_has_a_test` check reports
missing models and unregistered files.

For an existing case, investigate the difference and update the hashes only when
the change is intentional. Explain the change in the PR and rerun the test.
The test never rewrites the recorded hashes.

## Validating GLB output

To check the exported assets independently, bake the examples and run the
[Khronos glTF Validator](https://github.com/KhronosGroup/glTF-Validator)
command-line tool on each file.

```sh
cargo run -- bake examples/beam.puppet -o output/beam.glb
cargo run -- bake examples/box.puppet -o output/box.glb
cargo run -- bake examples/cube.puppet -o output/cube.glb
cargo run -- bake examples/cylinder.puppet -o output/cylinder.glb
cargo run -- bake examples/extruded_polygon.puppet -o output/extruded_polygon.glb
cargo run -- bake examples/figure.puppet -o output/figure.glb
cargo run -- bake examples/hierarchy.puppet -o output/hierarchy.glb
cargo run -- bake examples/jump.puppet -o output/jump.glb
cargo run -- bake examples/materials.puppet -o output/materials.glb
cargo run -- bake examples/plane.puppet -o output/plane.glb
cargo run -- bake examples/prism.puppet -o output/prism.glb
cargo run -- bake examples/textures.puppet -o output/textures.glb
cargo run -- bake examples/torus.puppet -o output/torus.glb
cargo run -- bake examples/red_cube.puppet -o output/red_cube.glb
gltf_validator output/beam.glb
gltf_validator output/box.glb
gltf_validator output/cube.glb
gltf_validator output/cylinder.glb
gltf_validator output/extruded_polygon.glb
gltf_validator output/figure.glb
gltf_validator output/hierarchy.glb
gltf_validator output/jump.glb
gltf_validator output/materials.glb
gltf_validator output/plane.glb
gltf_validator output/prism.glb
gltf_validator output/textures.glb
gltf_validator output/torus.glb
gltf_validator output/red_cube.glb
```

Check each report for errors and warnings. The round-trip tests in
`puppet-gltf` also compare the decoded geometry and transforms with the input
scene, which the validator cannot check.
