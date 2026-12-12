# Decisions (append-only)

ADR template: Date / Status / Context / Options / Decision / Consequences /
Promote to public docs?

## D-001: CPUI requirement `>=0.1.3`, no upper bound
- Date: 2026-12-10
- Status: accepted
- Context: 0.1.x and 0.2.x are semver-incompatible; a hard upper bound
  forces duplicate `cpui` copies when CPUI releases a new minor.
- Decision: `leaf-router-cpui` declares `cpui = ">=0.1.3"` with no upper
  bound; canary job detects new minors and a patch release follows.
- Consequences: compatible new minors work immediately; unverified minors
  may fail to compile until a compat patch ships.

## D-002: Core crate has zero dependencies, no CPUI dependency
- Date: 2026-12-10
- Status: accepted
- Decision: `leaf-router` depends on nothing; `leaf-router-build` likewise
  has no `cpui` dependency. Generated code names `cpui::Ui` via
  `leaf-router-cpui` re-exports.

## D-003: Routing is compile-time via the app's `build.rs`
- Date: 2026-12-10
- Status: accepted
- Decision: no runtime filesystem access; scanner in
  `leaf-router-build`, app includes generated code with
  `leaf_router::include_routes!();`.

## D-004: Workspace resolver and MSRV
- Date: 2026-12-10
- Status: accepted
- Decision: `resolver = "3"`; workspace `rust-version = "1.85"` (core,
  build, CLI, xtask); `leaf-router-cpui` overrides to `1.89` to match
  CPUI's floor; dev toolchain pinned via `rust-toolchain.toml` (stable).
- Consequences: raising MSRV later is a minor version change.

## D-005: All CPUI calls isolated in `compat.rs`; shadowing over sniffing
- Date: 2026-12-10
- Status: accepted
- Decision: every CPUI call goes through
  `crates/leaf-router-cpui/src/compat.rs`. Post-0.1.3 APIs get extension
  trait fallbacks (inherent method wins when present). No `cargo metadata`
  version sniffing from build scripts.

## D-006: Navigation is a queued-intent model (`Nav`)
- Date: 2026-12-10
- Status: accepted
- Decision: pages queue intents; `Router::apply` applies once after render;
  last intent in a frame wins; applying is idempotent (double `ui` run safe).

## D-007: Page/layout signatures (provisional)
- Date: 2026-12-10
- Status: proposed (confirm in Phase 1)
- Decision: as in AGENTS §8.1. Keep consistent across docs/templates/tests.

## D-008: State lifetime rules (provisional)
- Date: 2026-12-10
- Status: proposed (confirm in Phase 2)
- Decision: as in AGENTS §8.6. Route state resets on Route value change;
  layout state persists while mounted.

## D-009: Hooks outside a render scope
- Date: 2026-12-10
- Status: proposed (confirm in Phase 2)
- Decision leaning: return documented defaults / `Option`; decide before
  hooks are implemented, record here.

## D-010: Next.js features deliberately cut
- Date: 2026-12-10
- Status: accepted
- Decision: no template/loading/error/default files, no parallel or
  intercepting routes, no metadata exports, no route handlers.

## D-011: Docs hosting provider
- Date: 2026-12-10
- Status: accepted (deferred)
- Decision: deferred until first release candidate; site must stay
  host-agnostic (env-driven `site`/`base`).

## D-012: Generated docs snippets committed?
- Date: 2026-12-10
- Status: superseded by D-018
- Decision leaning: generate in CI, do not commit generated snippets.

## D-013: Documentation language variant
- Date: 2026-12-10
- Status: accepted
- Decision: US spelling, second person, present tense.

## D-014: Licence and crate names
- Date: 2026-12-10
- Status: accepted
- Decision: licence **MIT** (human override of the dual-licence default).
  Working names `leaf-router`, `leaf-router-cpui`, `leaf-router-build`,
  `cargo-leaf` — all verified available on crates.io; centralised in
  workspace metadata + `sites/docs/src/site.config.ts`;
  `cargo xtask rename` must update both.

## D-015: Docs-site plugins (llms.txt deferred)
- Date: 2026-12-10
- Status: accepted
- Decision: `starlight-links-validator` is required and enabled.
  `starlight-llms-txt` is deferred until the docs content is real
  (Phase 3+); adding it now would publish stubs to AI tools.
- Consequences: revisit when concept/reference pages land.

## D-016: No versioned docs on day one
- Date: 2026-12-10
- Status: accepted
- Decision: `starlight-versions` deferred; only one docs version until the
  first router minor bump that breaks API.
- Consequences: revisit at first breaking minor release.

## D-017: State lifetimes and hook scope behaviour (accepted)
- Date: 2026-12-10
- Status: accepted (supersedes the provisional D-008/D-009 wording)
- Context: Route/layout state store and rendering hooks are implemented and tested.
- Decision: Route state is scoped to the current location path and resets on navigation to a different path, on parameter change, and on refresh; keep-state navigation carries it to the new path. Layout state persists while its scope is retained. Hooks return None outside a rendering scope and owned values inside it.
- Consequences: Hooks are safe to call anywhere; rendering code checks for None outside scopes.

## D-018: Documentation snippets are committed and verified in CI
- Date: 2026-12-10
- Status: accepted (supersedes D-012)
- Decision: `cargo xtask docs-snippets` extracts marked regions
  (`// docs:start <name>` … `// docs:end <name>`) from `crates/` and
  `examples/` sources into `sites/docs/src/content/snippets/`. Generated
  snippets are committed; the docs workflow runs
  `cargo xtask docs-snippets --check` so example edits cannot silently
  drift from the published samples.
- Consequences: snippet changes appear in review; CI fails on stale output
  and names the file.

## D-019: Navigation queue is shared by reference (`&Nav`)
- Date: 2026-12-11
- Status: accepted (supersedes the `&mut Nav` parts of D-007)
- Context: example wiring held `nav.borrow_mut()` across `render(...)`,
  so a clicked `Link` re-borrowing the same cell panicked during render.
- Decision: `Nav` holds its pending intent behind interior mutability;
  queueing methods take `&self`. Scopes share `Rc<Nav>`; pages, layouts,
  and the generated `render` take `nav: &Nav`; `Router::apply` takes
  `&Nav`. No `RefCell<Nav>` appears in application wiring anymore.
- Consequences: one queue serves pages, links, and hooks within a frame
  with no borrow conflicts; `Nav` is no longer `Sync` (single-threaded
  rendering, matching CPUI's model).

## D-020: Applications depend on CPUI directly; no re-exports
- Date: 2026-12-11
- Status: accepted
- Context: Re-exporting `cpui::Ui` and related types from
  `leaf-router-cpui` breaks editor features: go-to-definition, references,
  and hover land in the adapter instead of the application's CPUI sources.
- Decision: `leaf-router-cpui` does not re-export CPUI types. Page,
  layout, and not-found signatures name `cpui::Ui` from the
  application's own dependency, and generated `render` does the same.
  Internal adapter code imports `cpui::` directly.
- Consequences: applications already depend on CPUI for the `App`
  trait, so nothing new is required of them; editor navigation works
  against the application's chosen version on every CPUI release.

## D-021: Branch policy and automatic releases
- Date: 2026-12-12
- Status: accepted
- Context: The crates are ready for their first crates.io release, and
  the human wants a strict two-branch model: all development lands on
  `dev` through pull requests with all checks passing; only `dev` may
  merge into `main`; such a merge builds, publishes to crates.io, and
  creates a GitHub release. Other branches may only target `dev`.
- Options considered: (A) keep manual dispatch releases — rejected by
  the human's explicit workflow; (B) verified the merge directly in
  the release workflow (chosen); (C) third-party protection apps —
  overkill.
- Decision: `dev` is the development branch; `main` accepts only
  merges from `dev`. The release workflow treats a push to `main` as
  a release only when it is a merge commit whose second parent is
  reachable from `origin/dev`; any other push skips publishing.
  Manual dispatch remains as an owner-only override. Merge commits
  only (no squash/rebase), so ancestry stays machine-verifiable.
  Branch protection requires PRs and passing checks on both branches;
  the branch-policy CI job enforces the base/head rules as a backstop.
- Consequences: cutting a release is a version bump, a dated
  CHANGELOG section, and a `dev` → `main` merge. Agents never trigger
  releases manually or run `cargo publish` without explicit human
  instruction (AGENTS §0/§12).
