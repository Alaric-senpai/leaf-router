## What changed

<!-- One or two sentences. Link the issue when there is one. -->

## Pages touched

<!-- Docs changes only; delete the checklist when it does not apply. -->

## Checklist

- [ ] Example compiles (snippets regenerated, no stale files)
- [ ] `cargo xtask docs-api --check` passes (new/changed public items documented)
- [ ] Error text matches code (`cargo xtask docs-errors --check`)
- [ ] US English, terminology per `sites/docs/GUIDELINES.md` §3
- [ ] Since / stability / needs filled for every new or changed item
- [ ] Alt text on images, no broken links, accessibility checked on the preview
- [ ] Changelog and upgrade note updated if user-visible
- [ ] No reference to the untracked `docs/` notebook

## General checklist

- [ ] `cargo fmt --all --check`
- [ ] `cargo clippy --workspace --all-targets -- -D warnings`
- [ ] `cargo test --workspace`
- [ ] `cargo xtask docs-check`
- [ ] Works with CPUI 0.1.3 and the latest release (compat harness)
