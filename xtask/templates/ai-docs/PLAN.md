# Plan

Status key: `todo` / `doing` / `done` / `blocked`.

## Phase 0: Audit and foundations — doing
- [x] Workspace + 4-crate skeleton + xtask (`ai-docs-init`, `docs-check`)
- [x] `.gitignore` §4 rules verified (`docs` ignored, `sites/docs` not)
- [x] Capability table with zero VERIFY (`compat/capabilities.toml`)
- [x] Crate names checked on crates.io (all available), trademark reviewed
- [x] Widget floor decided: `Widget`/`ui.add` exist in 0.1.3 → `Link` is a widget
- [ ] Compat harness "hello router" builds on 0.1.3 and 0.2.1
- [ ] Starlight scaffold in `sites/docs/` with §13.2 sidebar
- [ ] CPUI `hello` baseline size measured; budget set
- [ ] CI skeletons (ci, compat, canary, docs, release)

Acceptance: capability table complete with no VERIFY; harness runs hello
router on 0.1.3 and latest (0.2.1); `cargo xtask docs-check` passes.

## Phase 1: Core and scanner — todo
## Phase 2: Layouts, hooks, Link — todo
## Phase 3: Search params, guard, scroll, titles — todo
## Phase 4: CLI and scaffolding — todo
## Phase 5: Multi-window, polish, release readiness — todo
## Continuous: CPUI tracking (canary) — todo
