# Project guidelines

## Language

Use English in every project file, including all READMEs, documentation, code comments,
identifiers, examples, and user-facing messages.

## Architecture and documentation

- Before making changes, read the [user guide](README.md), [architecture](docs/architecture.md), [runtime](docs/runtime.md),
  and `docs/<crate-name>/README.md` for each affected crate.
- Use the root README exclusively as a concise user guide. Cover current capabilities,
  setup, usage, defaults, and limitations. Replace outdated values and examples with
  every user-facing change. Omit history, plans, and links to developer documentation.
  Keep development instructions, including tests and coverage, in `docs/development.md`.
- Keep [The Puppet Book](book/src/SUMMARY.md) up to date. For every user-facing
  change, update the affected chapters and examples in the same PR. Follow the
  [book development instructions](docs/development.md#user-book) to verify the updates.
- Put each change in the crate responsible for that functionality. Respect crate boundaries.
- Every workspace crate must have a `docs/<crate-name>/README.md` describing its purpose,
  public interface, usage, and limitations. Create it with the crate and link it from `docs/architecture.md`.
- Review these documents with every change. Update all affected sections in the same change.

## Code organization

- Prefer small, cohesive modules organized by responsibility.
  Avoid both oversized files and unnecessary fragmentation.

## Testing

- Add tests for new behavior and regression tests for bug fixes.
- Prefer tests of observable behavior over implementation details.

## Coverage

- Aim for 100% line coverage across the workspace. Maintain a minimum of 95%.
- Cover edge cases, error paths, and invalid inputs with meaningful assertions.
- Never lower the threshold or exclude code just to pass the coverage check.

## Validation

After every code change, run all commands from the workspace root.

```sh
cargo fmt --all
cargo check --workspace
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo llvm-cov --workspace --fail-under-lines 95 --show-missing-lines
```

Fix errors, warnings, and failing tests before finishing.

## Git workflow

- Every commit must follow Conventional Commits. Use `type: description` or
  `type(scope): description`, e.g. `feat(parser): parse cube declarations`.
- Keep commits focused on the current task.
- Use `attach_pull_request` to attach the task's PR to the current chat as soon as
  you open it or start working on an existing PR.
- Before merging, the PR branch must be up to date with `master` and pass the required `Rust` check.
- The user decides when to merge. Never merge a PR or enable auto-merge without their explicit request.
- In the main checkout, only commit, push, or open a PR when explicitly requested.

In a linked Git worktree:

- Use one branch and one PR per task.
- Once the task is complete and all checks pass, commit the changes, push the branch,
  and open the PR as **Ready for review**. If a draft PR already exists for the task,
  mark it ready for review.
- Summarize the changes, key decisions, and validation results in the PR description.
- Push follow-up changes for the same task to the existing PR branch.
