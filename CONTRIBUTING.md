# Contributing

Leaf Router is a file-based router for CPUI apps. Contributions are welcome.

## Setup

```bash
cargo xtask ai-docs-init   # create the local agent notebook under docs/ (git-ignored)
cargo xtask docs-check     # verify ignore rules and doc references
cargo test
```

## Rules that matter

- **Never invent CPUI APIs.** Verify any CPUI API against the exact version
  you target (docs.rs for that version, or the crate source) before using it.
- **All CPUI calls go through `crates/leaf-router-cpui/src/compat.rs`.**
  No other module in the adapter may call a CPUI API directly.
- **No tracked file may reference the untracked `docs/` notebook.** If a
  decision matters to users, promote it into `sites/docs/` instead.
- The core crate (`leaf-router`) has **zero dependencies** and must not
  depend on CPUI.
- Keep the router free of steady-frame allocations: parse and allocate on
  navigation only, and never request repaints from router code.

## Commits

Use Conventional Commits. Add a `CHANGELOG.md` entry for every user-visible
change; prefix breaking changes with `**Breaking**`.

## Branches and releases

Two long-lived branches:

- **`dev`** — all development happens here. Work on a branch off `dev`
  and open a pull request back into `dev` for review. The pull request
  must pass every check (formatting, clippy, tests, MSRV, docs, deny)
  before it merges.
- **`main`** — the production branch. Only `dev` may merge into `main`;
  a pull request from any other branch into `main` is rejected by CI.

Merging into `main` does not release anything by itself: the workflow
only runs when a version tag is pushed. Pushing `v<version>` for a commit
on `main` runs the full check suite, publishes `leaf-router`,
`leaf-router-build`, `leaf-router-cpui`, and `cargo-leaf` to crates.io in
that order (skipping any version already published), and creates a
GitHub release from the matching `CHANGELOG.md` section.
To release, bump `[workspace.package] version`, move the changelog
entries into a dated section for that version, merge `dev` into `main`,
then push the tag:

```bash
git tag v0.2.0
git push origin v0.2.0
```

Documentation-only or other non-crate changes need no release: merge them
to `main` and stop there.
