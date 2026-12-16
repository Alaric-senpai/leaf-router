# AGENTS.md: Leaf Router

Instructions for AI coding agents working in this repository. Read this file fully before touching anything. Humans may read it too, but it is written for agents.

> **Name status:** "Leaf Router" and the crate names below are working names and may change. Never hardcode them in prose or docs; see [§2](#2-naming-trademarks-and-licence).

---

## 0. How to work here (read first)

1. **Read the agent notebook.** The root `docs/` folder is the agents' private notebook. It is **git-ignored and never committed** (see [§4](#4-gitignore-rules-critical)). Read, in order: `docs/README.md`, `docs/PLAN.md`, `docs/DECISIONS.md`, `docs/OPEN_QUESTIONS.md`, `docs/PROGRESS.md` (tail).
2. **If `docs/` does not exist** (fresh clone), run `cargo xtask ai-docs-init`. It copies tracked templates from `xtask/templates/ai-docs/` into `docs/`. Then continue from [§15](#15-milestones-and-tasks).
3. **Work in small, verifiable steps.** After each meaningful step, append to `docs/PROGRESS.md` (what changed, what was verified, what is next). Record every non-trivial choice in `docs/DECISIONS.md` (see the ADR template in [§16](#16-the-agent-notebook-docs-untracked)).
4. **Never invent CPUI APIs.** Verify every CPUI API you use against the version in question, following [§7](#7-verification-protocol-for-cpui-api-facts). Unverified facts are tagged `[VERIFY]` in this file; resolving them is part of Phase 0.
5. **Ask the human** when a product decision is ambiguous (naming, licence, public API shape). Park it in `docs/OPEN_QUESTIONS.md` and continue with other work.
6. **Hard prohibitions.** Do not run `cargo publish`, push tags, create releases, or deploy the docs site unless the human explicitly asks. Do not commit unless asked. Do not add network access to build scripts. Do not edit `docs/` content into tracked files (see [§16](#16-the-agent-notebook-docs-untracked)).
7. **Promote, don't link.** If a decision or explanation matters to users, write it into `sites/docs/` (tracked). Tracked files (source, comments, docs site, CHANGELOG) must never reference `docs/` paths, because they will not exist for other contributors.

---

## 1. What this project is

A **file-based router for CPUI apps**, modelled on the Next.js App Router: the folder tree under `src/routes/` is the route table. It provides routes, dynamic and catch-all params, nested layouts, search params, history (back/forward), a `Link` widget, hooks that read router state, an optional guard, and a CLI for scaffolding.

**It is a router, not a framework.** Explicit non-goals:

- No state management. CPUI lists state management as a non-goal and says the application owns its state ([Design](https://cpui.io/guides/design/)). The router holds only navigation state (history, params, route/layout-scoped state handles).
- No async runtime, no data loading layer, no loaders, no suspense, no panic/error boundaries.
- No app shell, theming, i18n, window management, notifications or packaging. Those belong to CPUI and its sibling crates.
- No server rendering, no HTTP, no API routes, no image optimisation.
- No runtime filesystem access. Routes are resolved at **compile time**.

**Compatibility mission:** support **every published CPUI version from 0.1.3 upward**, including future releases. CPUI is pre-1.0 and its minor versions may break; the router tracks them (see [§6](#6-cpui-version-support-policy)).

---

## 2. Naming, trademarks and licence

- Working names (all configurable, centralised):

  | Role | Crate | Import path |
  |---|---|---|
  | Core (framework-agnostic) | `leaf-router` | `leaf_router` |
  | CPUI adapter | `leaf-router-cpui` | `leaf_router_cpui` |
  | Build-time scanner + codegen | `leaf-router-build` | `leaf_router_build` |
  | CLI | `cargo-leaf` | `cargo leaf …` |

- Keep names in **one place**: `[workspace.package]` metadata plus `sites/docs/src/site.config.ts` (constants used by the docs). `cargo xtask rename <new-name>` must be able to rename crates, imports, docs constants and README in one go. Do not scatter the name through prose; use the constant.
- **Trademark caution.** The CPUI repository contains a `TRADEMARKS.md` that has not been reviewed here `[VERIFY]`. Do not use `cpui` as a crate-name prefix. Describe the project as "a file-based router **for CPUI**" and include an "unofficial, not affiliated with the CPUI project" notice in the README and the docs-site footer. Before publishing, check crate-name availability on crates.io for all four crates (including `-cpui` and `-build`).
- **Licence:** default to `MIT OR Apache-2.0` (CPUI itself is Apache-2.0). Confirm with the human before the first publish. Docs-site dependencies and any bundled fonts must have compatible licences.

---

## 3. Repository layout

```
leaf-router/
├─ AGENTS.md                      TRACKED. This file.
├─ README.md  CHANGELOG.md  CONTRIBUTING.md  SECURITY.md  LICENSE-*
├─ Cargo.toml                     workspace (resolver = "3" or "2"; see D-004)
├─ rust-toolchain.toml            pinned dev toolchain (MSRV is separate, see §14)
├─ .gitignore                     MUST contain the rules in §4
├─ crates/
│  ├─ leaf-router/                core: zero dependencies, no cpui
│  ├─ leaf-router-cpui/           adapter: Link widget, render glue, compat layer
│  ├─ leaf-router-build/          scanner + code generator (build-dependency)
│  └─ cargo-leaf/                 CLI
├─ compat/
│  ├─ capabilities.toml           capability → CPUI API → min version → fallback (source of truth)
│  ├─ versions.toml               CPUI versions the matrix tests
│  └─ README.md
├─ examples/                      workspace members, each a runnable CPUI app
│  ├─ basic/  nested-layouts/  dynamic-params/  search-params/
│  ├─ guard-redirect/  multi-window/  sidebar-app/
├─ tests/
│  ├─ fixtures/                   route trees for scanner snapshot tests
│  ├─ trybuild/                   compile-fail tests (conflicts, bad signatures)
│  └─ compat/                     harness inputs (see §11)
├─ xtask/                         cargo xtask: ai-docs-init, rename, compat, screenshots,
│                                 docs-snippets, docs-check, release-check
│  └─ templates/ai-docs/          TRACKED templates for the untracked /docs notebook
├─ sites/
│  └─ docs/                       TRACKED. Official documentation (Astro Starlight). See §13.
├─ docs/                          UNTRACKED. Agent notebook. See §16.
└─ .github/workflows/             ci.yml  compat.yml  canary.yml  docs.yml  release.yml
```

**Important:** `sites/docs` (official, tracked) and `docs/` (agent notebook, untracked) are different things with confusingly similar names. Never move content between them without intent; never put official documentation in `docs/`.

Compat testing cannot live in the main workspace: Cargo resolves one `cpui` version per lockfile. The workspace builds against the latest CPUI; older versions are tested by **generated throwaway projects** (see [§11](#11-testing-strategy)).

---

## 4. Gitignore rules (critical)

The root `.gitignore` must contain at least:

```gitignore
# Agent notebook: private, never tracked. ANCHORED to the repo root.
/docs/

# Rust
/target/

# Docs site build artefacts (the site itself is tracked)
/sites/docs/node_modules/
/sites/docs/dist/
/sites/docs/.astro/

# Generated by xtask
/compat/.work/
```

Rules:

- The pattern is `/docs/` **with the leading slash**. An unanchored `docs/` would also ignore `sites/docs/`, silently untracking the official documentation.
- After editing ignore rules, verify: `git check-ignore -v docs` (must match) and `git check-ignore -v sites/docs/astro.config.mjs` (must **not** match). `cargo xtask docs-check` runs both and fails CI if the second matches.
- `AGENTS.md` is tracked (it is the project's instruction contract). Everything the agents write to track plans, decisions, progress, audits and scratch work goes in `docs/`.
- Never `git add -f docs/…`. If you find `docs/` content tracked, stop and tell the human.
- `xtask/templates/ai-docs/` is tracked so a fresh clone can recreate the notebook.

---

## 5. CPUI facts every agent must respect

Source: the CPUI guides at <https://cpui.io> (describing the **latest** release; older versions may differ, see [§7](#7-verification-protocol-for-cpui-api-facts)).

**Model**
- Immediate mode. An app implements `App`; `fn ui(&mut self, ui: &mut Ui<'_>)` describes the **entire** interface on every frame.
- The app owns its state; the framework owns interface state (focus, caret, scroll, open popups). State management is an explicit CPUI non-goal.
- Interaction results are return values (`ui.button("x").clicked()`), not callbacks.

**Frame rules (these shape the router design)**
- `ui` **may run twice per frame**. If input or layout changes state, the interface is rebuilt before presenting. Interaction results are reported only on the first run. Do not count or accumulate anything in `ui` that is unrelated to interaction. Router consequences: navigation intents must be idempotent and applied once per frame; hooks must be pure reads; state initialisers must be safe to call repeatedly.
- Nothing runs while idle. Frames are built on input, resize, running transitions, requested repaints (`ui.request_repaint()`, `ui.request_repaint_after(d)`), or a `Waker` wake. **The router must never request repaints on its own and must never poll.**
- A stable frame **allocates nothing** (builders on the stack, reused text buffer). The router must not allocate on a steady-state frame. Parse and allocate on navigation only.
- Widget identity = parent + kind + index among same-kind siblings. Use `ui.key(key, |ui| …)` to scope identities. The router wraps each route in a key so focus, caret and scroll do not leak between pages.
- A widget borrows `ui` until it is placed. A closure that only declares widgets needs a block body (`|ui| { … }`). `match` arms that declare different widget types need care. Generated code must follow these rules.

**Customisation points we build on**
- `Widget` trait (`fn show(self, ui: &mut Ui<'_>) -> Response`) placed with `ui.add(...)`; the returned `Element` supports `.tooltip()`, `.disabled()`, `.clicked()`. `Link` is a `Widget`.
- Per-instance state exists as `ui.local` / `ui.local_mut` (dropped when the widget is no longer shown). The router does **not** depend on it (own store, for version independence).
- Actions and keymaps (`cpui::actions!`, `Keymap`, `ui.action`) for commands; `ui.back_pressed()` / `ui.forward_pressed()` for mouse/keyboard Back and Forward `[VERIFY min version]`.
- Multiple windows share one `App`; `ui.window()` identifies the window being built; `Window::named(key)`; `ui.open_window(window, options)` `[VERIFY min version]`.
- Scroll offsets: `ui.scroll_offset(&area)` / `ui.set_scroll_offset(&area, offset)` `[VERIFY min version]`.
- Testing: `Offscreen::new(w, h, scale)`, `Context::new(Theme::light())`, `ctx.frame(&mut target, &mut app)`, `ctx.input.pointer / pressed / released`, `target.snapshot()` for pixels.

**API stability rules CPUI documents ([Versioning](https://cpui.io/guides/versioning/))**
- Versions are `0.minor.patch`. A minor bump (0.2 → 0.3) **may be breaking**; a patch is compatible. `cpui` and `cpui-render` share a version.
- Several types are `#[non_exhaustive]` (`Response`, `Input`, `FrameOutput`, `Key`, `FileDialog`, `Font`, …). **Never construct them by listing every field, and always add a `_ =>` arm when matching `Key`.** `Theme`, `Style`, `Options` are not marked; always end struct literals with `..Default`-style spreads or use chained methods.
- Deprecations: new API added first, old marked `#[deprecated]`, removed in the next minor at the earliest. Some changes skip deprecation (changed parameters, new required trait methods).
- Minimum Rust is raised only in minor versions (1.89 at time of writing). Minimum system versions: macOS 13, Windows 10, Linux glibc 2.28, iOS 16, Android 8 (API 26).

**Release and packaging facts that constrain this crate ([Distribution](https://cpui.io/guides/distribution/))**
- A CPUI app is a single executable with no extra files; the router must not read files at runtime.
- The recommended release profile is `lto = "fat"`, `codegen-units = 1`, `strip = true`, `panic = "abort"`. **No `catch_unwind` anywhere**, so panic-based error boundaries are impossible.
- Desktop packaging uses `cargo-packager` (`.app/.dmg`, NSIS/MSI, `.deb/AppImage/pacman`), driven by `before-packaging-command` running a normal `cargo build --release`. Our `build.rs` runs as usual in that flow.
- iOS builds the app as a `staticlib` and Android as a `cdylib`, with platform glue elsewhere; the app may be a **library crate** with `lib.rs` behind `#[cfg(target_os = …)]`. Generated route code must be target-agnostic and must live in the app crate's `OUT_DIR`, whichever crate type it is.
- iOS and Android support a single window; requests to open more are ignored. The router's multi-window features must degrade gracefully.
- Distribution is expected to include licence notices (`cargo-about`); our crates must have clean, permissive dependency trees. The core crate has **zero** dependencies.

---

## 6. CPUI version support policy

**Promise:** `leaf-router-cpui` works with every published CPUI release from **0.1.3** upward. As CPUI publishes new releases, the router is updated as needed; the support window never shrinks silently.

**Why this is non-trivial.** In Cargo, 0.1.x and 0.2.x are semver-incompatible, so an app resolves exactly one `cpui`, and CPUI minors may break the API. The router must compile against whichever one the app picked.

### 6.1 Dependency requirement

- `leaf-router-cpui` declares `cpui = ">=0.1.3"` with **no upper bound** (decision D-001). Rationale: a hard upper bound forces duplicate `cpui` copies and confusing type-mismatch errors the moment CPUI releases a new minor; an open bound lets a compatible new minor work immediately.
- Consequence: an app on an unverified new minor may hit a compile error until we ship a compat release. This is mitigated by the canary job below, which should make that window short.
- Re-evaluate D-001 if CPUI ever ships a breaking minor that cannot be shimmed.
- `leaf-router` (core) and `leaf-router-build` do **not** depend on `cpui`, so they are never affected.

### 6.2 Keeping up: the canary

- `.github/workflows/canary.yml` runs **daily** and on demand. It reads the newest `cpui` published on crates.io plus the `dev` branch of the CPUI repository, runs the compat harness against both, and **opens an issue** on failure (or on a new CPUI release being detected).
- When CPUI releases a new minor: (1) agents run the harness, (2) fix with a shim ([§6.4](#64-how-to-absorb-an-api-difference)), (3) add the version to `compat/versions.toml`, (4) update the capability table, (5) ship a **patch** release of `leaf-router-cpui` and note it in the CHANGELOG and the docs-site compatibility page.
- CPUI breaking changes are read from CPUI's own changelog entries marked **Breaking**.

### 6.3 Capability table (single source of truth)

`compat/capabilities.toml` lists every CPUI API the adapter touches:

```toml
[[capability]]
id        = "back-forward-input"
api       = "Ui::back_pressed, Ui::forward_pressed"
used_for  = "mouse/keyboard Back and Forward navigate history"
since     = "VERIFY"          # first CPUI version that has it
fallback  = "no-op; docs show an actions/keymap recipe"
strategy  = "shadow-trait"    # see 6.4
```

Initial rows to fill in during Phase 0 (all `since` values are `[VERIFY]`): `widget-trait` (`Widget`, `ui.add`; **required**, since `Link` depends on it, so find the true floor), `button-link-style` (`.link()`), `middle-click` (`middle_clicked`), `command-modifier` (`ui.input().command`), `back-forward-input`, `window-id` (`ui.window()`, `Window::named`), `open-window`, `scroll-offset`, `set-title`, `actions-keymap`.

The docs site renders this file as the **Compatibility** page (generated at build time). The harness reads it to know which tests apply to which version.

### 6.4 How to absorb an API difference

Use, in this order of preference:

1. **Inherent-method shadowing (additive methods).** For a method that exists only in newer versions, define an extension trait in `compat.rs` providing a fallback, implemented for the CPUI type. Rust method resolution prefers an inherent method over a trait method at the same receiver level, so the real CPUI method wins automatically when it exists and the fallback is used otherwise. No version sniffing, so it works for future versions too, provided the signature is unchanged. Example shape:

   ```rust
   pub(crate) trait BackFallback { fn back_pressed(&self) -> bool { false } }
   impl BackFallback for cpui::Ui<'_> {}
   // call sites use `ui.back_pressed()` through `compat::`
   ```

   Verify with a test per capability that the inherent method is actually chosen on versions that have it (a `fallback_used()` probe in the harness).
2. **Version-gated cfg (changed signatures, renamed items, different types).** A `build.rs` in `leaf-router-cpui` emits `cfg` flags (with `cargo:rustc-check-cfg`). Ways to learn the resolved CPUI version, in order: an explicit `LEAF_ROUTER_CPUI_VERSION` environment override; explicit Cargo features (`force-cpui-0_1`, `force-cpui-0_2`, …) for users who need to pin behaviour; reading the consumer's `Cargo.lock` located relative to `OUT_DIR` (**fragile**: document the failure mode, and fall back to the baseline 0.1.3 behaviour with a build warning if it cannot be found). Note that `cargo metadata` run from the build script would resolve this crate's own graph, not the consumer's, so it is **not** a valid method. Prefer asking CPUI upstream to export a version constant or `links` metadata; track that as an open question.
3. **Feature-gated extras.** Optional behaviour that exists only on newer CPUI is behind Cargo features, off by default.
4. **Never** copy-paste CPUI source into this repo.

All CPUI calls go through `crates/leaf-router-cpui/src/compat.rs`. No other module may call a CPUI API directly. A unit test greps the crate to enforce this (`xtask docs-check` includes it).

---

## 7. Verification protocol for CPUI API facts

CPUI documentation at cpui.io tracks the latest release. To establish what exists in a given version, use these sources, in order:

1. `docs.rs/cpui/<version>` for that exact version.
2. The crate source: `cargo fetch`, then read `~/.cargo/registry/src/*/cpui-<version>/` (works offline once fetched).
3. CPUI's `CHANGELOG.md` (sections: Added, Changed, Deprecated, Removed, Fixed; **Breaking** entries describe migrations).
4. The cpui.io guides (latest only).

Record each verified fact in `docs/CPUI_NOTES.md` (untracked) and update `compat/capabilities.toml` (tracked). If you cannot verify a fact, keep the `[VERIFY]` tag and design for the safer baseline. If network access is unavailable, say so in `docs/PROGRESS.md` and do not guess.

---

## 8. Architecture and behaviour specification

### 8.1 File conventions (`src/routes/`, configurable)

| File | Purpose | Required signature |
|---|---|---|
| `page.rs` | Makes the folder a routable URL | `pub fn page(app: &mut AppState, ui: &mut Ui<'_>, nav: &mut Nav, params: &Params<'_>)` |
| `layout.rs` | Wraps the page and nested layouts below it | `pub fn layout(app: &mut AppState, ui: &mut Ui<'_>, nav: &mut Nav, params: &Params<'_>, children: &mut dyn FnMut(&mut AppState, &mut Ui<'_>, &mut Nav))` |
| `not_found.rs` | Rendered for unmatched paths and `nav.not_found()` | same as `page` with no params |
| `guard.rs` (root only) | Optional navigation guard | `pub fn guard(app: &mut AppState, to: &Location) -> Guard` |

`Params` is generated per route and is in scope via `use super::Params;` (the page file is emitted as a child module of a generated wrapper that defines `Params<'a>`). Exact signatures are provisional until Phase 1 (decision D-007); keep them consistent across docs, templates and tests.

An optional `pub const TITLE: &str = "…";` in a `page.rs` makes the adapter call `ui.set_title` on arrival (translations are the app's job).

**Folder syntax**

| Folder | Meaning | Example |
|---|---|---|
| `about/` | static segment | `/about` |
| `[id]/` | dynamic, one segment | `/player/42` |
| `[...rest]/` | catch-all, one or more segments | `/docs/a/b/c` |
| `[[...rest]]/` | optional catch-all, zero or more | `/docs` and `/docs/a/b` |
| `(group)/` | grouping, no URL segment (may carry a shared layout) | `(marketing)/pricing` → `/pricing` |
| `_private/` | excluded from routing, free for helpers | n/a |

Cut from the Next.js model on purpose: `template`, `loading`, `error`, `default`, parallel routes (`@slot`), intercepting routes, metadata exports, route handlers.

### 8.2 Route model and matching

- Generated `Route` enum, one variant per routable page, plus `NotFound`. Params live in the variant (owned `String`s; `Vec<String>` for catch-alls), so matching allocates on navigation only.
- `Route::parse(&str) -> Route` and `Route::path(&self) -> String` round-trip. `Route::href()` builds a typed link target.
- **Priority:** static > dynamic > catch-all > optional catch-all. Deterministic ordering is part of the contract and is covered by property tests.
- **Conflicts are build errors**, with a message naming both files, e.g. two pages resolving to the same URL through different groups, an optional catch-all colliding with its parent `page.rs`, or two routes differing only in case (a problem on case-insensitive filesystems).
- Normalisation: leading slash enforced; trailing slash policy configurable (default: strip); empty segments collapsed; `.` and `..` rejected; percent-decoding of segments with strict UTF-8 handling; max path length and segment count caps. Matching is case-sensitive.

### 8.3 Code generation (`leaf-router-build`)

Used from the **app's** `build.rs`:

```rust
fn main() {
    leaf_router_build::Builder::new()
        .routes_dir("src/routes")
        .state_type("crate::AppState")
        .build()
        .expect("route generation failed");
}
```

and in the app: `leaf_router::include_routes!();`

Requirements:
- Scan with `std::fs` only; **do not follow symlinks** that leave the routes root (loop and traversal safe).
- Emit `OUT_DIR/leaf_routes.rs`. `#[path]` values are **absolute, forward-slash** paths so they work on Windows, in cross-compiles, in workspaces, and under `cargo packager -p <crate>`. Bracket and paren names are sanitised into module identifiers; group folders contribute to the module name to avoid collisions.
- Emit `cargo:rerun-if-changed` for the routes directory (and each file), plus `rerun-if-env-changed` for any env override.
- Emit one `match` in `render(route, app, ui, nav)`; layouts nest via `&mut dyn FnMut` closures with block bodies. Each route renders inside `ui.key(route_key, |ui| { … })`.
- Generated code is `#![allow(…)]`-scoped, formatted, contains a header comment (generator version, DO-NOT-EDIT), and compiles under `-D warnings`.
- No dependency on `cpui` in the scanner. The generated code names `cpui::Ui` directly; applications depend on CPUI themselves, and the adapter works against whichever version the application selected. CPUI types are deliberately not re-exported from `leaf-router-cpui` (keeps language-server navigation pointed at the application's own dependency).
- Diagnostics use `cargo:warning=` and `compile_error!` with file paths. Never panic on a malformed tree.
- `route_tree()` debug output is produced by `cargo leaf routes` (same scanner).

### 8.4 Runtime (core crate `leaf-router`, zero dependencies)

- `Router`: owns `History`, the current `Route`/`Location`, a generation counter, and the state store.
- `History`: `Vec<Entry>` + cursor. Push truncates forward entries; configurable cap (default 100). `replace`, `back`, `forward`, `can_go_back/forward`. No dependency on any UI framework.
- `Location`: `path`, `search` (parsed lazily and cached), `hash` (optional, kept but unused).
- `SearchParams`: own implementation (percent-decoding, repeated keys, `get`, `get_all`, `has`, `iter`, `set`/`remove` producing a new `Location`). No `url` crate.
- `Nav`: a **queue of intents** (`push`, `push_path`, `replace`, `back`, `forward`, `refresh`, `redirect`, `not_found`). Pages receive `&mut Nav` because the router lives in the same app struct they borrow mutably. Intents are applied once, after render, in `Router::apply`. Within one frame **the last intent wins**; pushing the current path is ignored; applying is idempotent so a double `ui` run cannot double-push.
- `Router::apply` runs the guard (max 8 redirect hops, then a deterministic error route), updates history, bumps the generation, and drops state that is no longer mounted.
- Persistence: `history.to_paths() -> Vec<String>` and `History::from_paths(...)`. No serialisation dependency; the app chooses how to store them.
- Initial location: `Router::new(Route)` or `Router::from_path(&str)` (for CLI args and, later, deep links). Treat every incoming string as untrusted.

### 8.5 Hooks

Hooks are plain functions reading a scoped context installed by the adapter for the duration of a render (`thread_local!` + scope guard; **no `unsafe`**). They must be callable any number of times per frame.

| Hook | Returns |
|---|---|
| `use_router()` | handle for read access (`can_go_back`, `generation`) and `Nav` access |
| `use_pathname()` | `&str` |
| `use_params()` | untyped `&ParamMap` (`get("id")`); typed access is via the generated `Params` |
| `use_search_params()` | `&SearchParams` |
| `use_selected_layout_segment()` / `_segments()` | next segment(s) below the calling layout |
| `use_is_navigating()` | `bool`, true between a queued intent and its application within a frame |
| `use_route_state::<T>(init)` | `State<T>` handle (`Rc<RefCell<T>>`), reset when the full `Route` value changes |
| `use_layout_state::<T>(init)` | `State<T>` handle, persists while that layout stays mounted |

Notes: hooks return borrows where possible (no per-frame allocation). `init` closures run once per mount and must be side-effect free. Calling a hook outside a render scope is a **descriptive panic in debug, a no-op default in release**, or better, returns `Option`/documented defaults (decide in D-009).

### 8.6 State lifetime rules (provisional, confirm in D-008)

- Route state is keyed by (route variant, params); navigating to the same variant with different params **resets** it unless `Link`/`nav` marks `keep_state`.
- Layout state is keyed by (layout path, that layout's own params); it persists across navigations that keep the layout mounted.
- `nav.refresh()` bumps the generation and remounts the current route's state.
- The router never touches app state. It only stores handles the app asked for through `use_*_state`.

### 8.7 `Link` widget (adapter crate)

- Implements CPUI `Widget`; usable as `ui.add(Link::new("About", Route::About))`, with `.replace()`, `.keep_state()`, `.active_style(...)`, `.exact()`.
- Visuals come from the **theme** only (accent, muted). No hardcoded colours. Built on the CPUI button's link look where available, with a documented fallback on older versions.
- Active state compares against `use_pathname()`.
- A plain click queues `push`. Command/Ctrl-click or middle-click requests a new window when multi-window is supported and the platform allows it; otherwise it behaves as a normal click. (CPUI notes trackpads lack a middle button, so also honour the command modifier.)
- Keyboard and accessibility: reachable by Tab, activated by Enter/Space, exposed to assistive tech as a link `[VERIFY the aria API on the baseline version]`.
- Navigation through a `Link` must still work with `Response`'s `#[non_exhaustive]` semantics (read results, never construct).

### 8.8 Back/forward, actions, scroll restoration

- Back/Forward input uses `ui.back_pressed()` / `ui.forward_pressed()` where present (capability `back-forward-input`). Where absent, document an actions/keymap recipe (`nav.back()` bound to e.g. `alt-left`).
- Provide an optional `actions!`-friendly recipe in the docs (not a hard dependency on CPUI's action macros).
- Scroll restoration is **feature-gated** on the scroll-offset capability. Offsets are stored per history entry and applied after the target route renders (be careful: layout is computed after `ui`, so restoration may need one extra frame; do not request repaints unconditionally).

### 8.9 Multi-window and deep links

- One `Router` per CPUI `Window` (keyed by window identity). `router.open_in_new_window(route)` uses `ui.open_window` where supported; on single-window platforms (iOS, Android) it falls back to a normal `push`.
- Deep links: out of scope for the router itself (CPUI lists them as a future native-integration crate). The router exposes `Router::from_path` so an app, or a future CPUI crate, can feed an initial URL.

### 8.10 Errors, safety, security

- Core, build and CLI crates use `#![forbid(unsafe_code)]`. The adapter should be unsafe-free too; any exception needs a decision record and a safety comment.
- No panics on arbitrary input to `parse`, `SearchParams`, or path normalisation (fuzz or property-test with arbitrary bytes and strings). No unbounded recursion or allocation from user-supplied paths.
- Errors are typed, `std::error::Error`, `#[non_exhaustive]`, hand-written (no `thiserror` in the core to keep zero dependencies; the CLI may use it).
- Scanner must reject path traversal and non-UTF-8 file names with a clear message.

### 8.11 CLI (`cargo-leaf`)

| Command | Behaviour |
|---|---|
| `cargo leaf new <name>` | New CPUI project with `build.rs`, root layout, index page, `not_found`, `Cargo.toml` with the right dependencies and the recommended release profile |
| `cargo leaf add page\|layout\|not-found <path>` | Writes a compilable stub (and creates folders); never edits other files |
| `cargo leaf routes` | Prints the route tree and the file behind each route; `--json` for tools |
| `cargo leaf check` | Detects conflicts, missing `not_found`, files in the tree that no rule recognises, ignored `_private` content |
| `cargo leaf dev` | Optional: thin wrapper around `cargo watch` if installed (not a hard dependency) |

Keep dependencies minimal (`clap` is acceptable; avoid heavy native or TLS dependencies). Templates are plain strings in the binary, covered by snapshot tests, and tested to compile for every CPUI version in `compat/versions.toml`.

---

## 9. Performance and size budgets

These are **tests**, not aspirations.

- **Zero allocation on a steady frame.** An integration test installs a counting global allocator, renders N stable frames through `Offscreen`, and asserts 0 allocations after warm-up. Navigation frames may allocate.
- **Idle is idle.** A test asserts the router never calls `request_repaint*` and spawns no threads or timers.
- **Route matching** is O(segments) with no regex and no backtracking beyond the documented priority rules. Criterion benches track `parse`, `path`, and `apply`.
- **Binary size:** measure the delta against CPUI's `hello` example (about 2 MB with the recommended release profile). Set the target in Phase 0 and enforce with `cargo xtask size`. Aim for a very small single-digit-percent delta.
- **Build time:** codegen for a 200-route fixture must complete in well under a second.
- Must build and run under the recommended release profile, including `panic = "abort"` and `strip = true`.

---

## 10. Constraints for apps that use this router (document these)

- The router never reads files at runtime; routes are in the binary, so single-executable packaging is unaffected.
- Works with `cargo-packager` flows (`before-packaging-command = "cargo build --release …"`) since `build.rs` runs normally.
- Works for apps structured as a library (`staticlib` for iOS, `cdylib` for Android): route generation is in the app crate's `OUT_DIR` and is independent of crate type; example in `examples/` demonstrates the `lib.rs` + `main.rs` split.
- Include `leaf-router`'s notices when generating third-party licence lists (`cargo-about`).
- Windows GUI subsystem attribute and console behaviour are the app's concern, but the docs include a pointer.

---

## 11. Testing strategy

1. **Unit tests** in core: parsing, normalisation, percent-decoding, priority ordering, history, `Nav` coalescing, state lifetimes.
2. **Property tests** (`proptest`, dev-dependency): `parse(path(r)) == r`; arbitrary strings never panic; priority is total and deterministic.
3. **Scanner snapshot tests** (`insta`, dev-dependency) over `tests/fixtures/*` trees, including Windows-style path inputs, groups, optional catch-alls and ignored folders.
4. **Compile-fail tests** (`trybuild`): route conflicts, bad page signatures, missing `state_type`, `#[path]` problems.
5. **Integration tests with CPUI** using `Offscreen` + `Context`: click a `Link` (set `ctx.input.pointer`, `pressed`, `released`, frame between each), assert route, params, history, back/forward, layout state persistence, route state reset, redirect and guard loops, zero-allocation steady state.
6. **Compat harness** (`cargo xtask compat`): for every version in `compat/versions.toml` (at minimum: **exactly `0.1.3`**, the newest 0.1.x, every 0.2.x minor, the newest published release, and `git:dev` as allowed-to-fail), generate a throwaway project under `compat/.work/<version>/` that depends on the local router crates and pins `cpui` precisely (`cargo update -p cpui --precise <v>` or an `=<v>` requirement), then build the example apps and run the integration tests against it. Also run with `-Z minimal-versions` on nightly as a separate job. Assert via `cargo tree -d` that exactly one `cpui` is in the graph.
7. **Per-capability probes**: each capability has a test that records whether the real CPUI method or the fallback was used for that version, and compares with `compat/capabilities.toml`. A mismatch fails CI (it means the table is wrong).
8. **Docs tests**: every public item has a runnable doc example (CPUI does the same). Docs-site code blocks are validated ([§13](#13-official-documentation-site-sitesdocs)).
9. **Cross-platform CI:** Linux, macOS, Windows for the scanner and path handling (separators, case-insensitivity, long paths).

---

## 12. CI/CD

- `ci.yml`: fmt, clippy (`-D warnings`), tests on 3 OSes, MSRV job, `cargo doc` (deny warnings), `cargo deny` (licences, advisories), `cargo-semver-checks` on publishable crates, `cargo xtask docs-check` (ignore rules, doc-reference lint, no `docs/` references in tracked files).
- `compat.yml`: the matrix in [§11](#11-testing-strategy), on PRs that touch `crates/leaf-router-cpui` or `compat/`.
- `canary.yml`: daily; newest crates.io CPUI + `dev`; opens an issue on failure or on detecting a new release.
- `docs.yml`: builds `sites/docs` (`npm ci && npm run build`), runs the link validator, validates snippets, and, on `main`, deploys to the chosen static host (host choice is a human decision, D-011).
- `release.yml`: automatic on pushing a `v<version>` tag for a commit on `main` (ordinary merges into `main` never release; manual dispatch is reserved for the repository owner); runs the full release check, then publishes `leaf-router` → `leaf-router-build` → `leaf-router-cpui` → `cargo-leaf` and creates a GitHub release from the matching CHANGELOG section. Agents must never push release tags, trigger a manual release, or run `cargo publish` without explicit human instruction.
- Conventional Commits; CHANGELOG follows Keep a Changelog sections like CPUI (Added, Changed, Deprecated, Removed, Fixed), with entries starting `**Breaking**` and describing old and new usage on one line each.

---

## 13. Official documentation site (`sites/docs/`)

The official, **tracked**, user-facing documentation is an **Astro Starlight** site at `sites/docs/`. It is separate from the Cargo workspace (own `package.json`, own lockfile) and excluded from crate packages (`exclude = ["sites/**"]` in each publishable crate).

### 13.1 Scaffold and tooling

- Create with the official template: `npm create astro@latest -- --template starlight` inside `sites/`, naming the project `docs`. Use the current Starlight at scaffold time and record the versions in `docs/DECISIONS.md` (untracked).
- Node LTS only; no native build dependencies beyond what Astro itself needs; commit the lockfile; `npm ci` in CI.
- Starlight features to enable and configure in `astro.config.mjs`: site title and description from `site.config.ts`, GitHub social link, edit links, last-updated dates, Pagefind search (default), sitemap, dark/light via Starlight defaults, accent colour via `customCss` using the router's palette, Expressive Code for Rust, TOML, bash and TSX highlighting.
- Plugins to evaluate and record a decision for: `starlight-links-validator` (**required** in CI), `starlight-versions` (docs per router minor), `starlight-llms-txt` (publishes `llms.txt` for AI tools). Prefer fewer plugins; each needs a justification.
- Environment-driven `site` and `base` so the same build deploys to any static host.

### 13.2 Information architecture (sidebar)

```
Start here
  Introduction              what it is, what it is not, who it is for
  Quick start               new project in 5 minutes (CLI and manual)
  Installation              crates, features, CPUI version matrix, MSRV
Concepts
  File-based routing        folders, page/layout/not_found, groups, private folders
  Dynamic and catch-all     [id], [...rest], [[...rest]], Params
  Layouts                   nesting, persistence, layout segments
  Navigation                Nav intents, Link, back/forward, replace, redirect
  Search params             reading, updating, round-tripping
  Hooks                     every hook with signature and gotchas
  State                     route state vs layout state vs your app state (and why the router stays out)
  Guards and redirects
  Scroll restoration
  Multiple windows
  The immediate-mode model  why ui can run twice, why intents are queued
Guides
  Migrating a hand-written enum router
  A sidebar + content app
  Tabs and sub-navigation inside a page
  Passing an initial path (CLI args / deep links)
  Persisting history between runs
  Titles, i18n and theming with the router
  Testing navigation with Offscreen
  Packaging and release notes (panic=abort, single executable, mobile)
Reference
  Route file conventions    full table and grammar
  Generated code            what is generated and where, how to read it
  Router API                core, adapter, build crates
  CLI                       every command and flag
  Configuration             Builder options, Cargo features, env overrides
  Errors and diagnostics    each build error with cause and fix
Compatibility
  CPUI version matrix       generated from compat/capabilities.toml
  How compatibility is maintained   canary, policy, how to report a break
  Capability fallbacks      what degrades on older versions
Project
  Design notes              published rationale (promoted decisions)
  Changelog                 rendered from CHANGELOG.md
  FAQ / Troubleshooting
  Contributing
  Unofficial-project notice
```

### 13.3 Documentation quality rules

- **Every code block compiles.** Snippets are extracted from compiled example crates using region markers (`// docs:start <name>` … `// docs:end <name>`); `cargo xtask docs-snippets` writes them into `sites/docs/src/content/snippets/` (generated, git-ignored or committed per D-012) and the pages embed them via Starlight/Expressive Code (`?raw` imports). Blocks that cannot compile carry an explicit `ignore` marker with a reason. CI fails on stale or missing markers.
- **Screenshots are generated, not pasted.** `cargo xtask screenshots` renders each example with `Offscreen`, writes PNGs from `target.snapshot()` to `sites/docs/src/assets/generated/`, and the pages reference them.
- The Compatibility page is generated from `compat/capabilities.toml` and `compat/versions.toml` at build time.
- Every page: one-sentence summary at the top, minimal runnable example, edge cases, "See also". Concept pages explain *why*; reference pages are exhaustive; guides are task-shaped.
- Every user-visible build error has an entry in *Errors and diagnostics* with the exact message text, cause and fix. Message text is covered by a test so docs cannot drift.
- Do not document planned features as available; mark them **Planned** with the milestone.
- Docs never reference the untracked notebook. Anything the notebook knows that users need is rewritten here.
- Spelling and style: US or UK consistently (pick in D-013), second person, present tense, short sentences, no marketing language. The unofficial notice appears in the footer and on the Introduction page.

---

## 14. Coding standards

- **MSRV:** match CPUI's minimum Rust (1.89 at time of writing) for the adapter; the core, build and CLI crates should target the lowest version that compiles with edition 2024 (decide in D-004). Raising MSRV is a **minor** version change, documented in the CHANGELOG.
- `rustfmt` default config; `clippy::all` and `clippy::pedantic` as warnings with a short, justified allow-list. `#![deny(missing_docs)]` on all library crates; every public item has a doc comment and a runnable example.
- Mark growable public enums and structs `#[non_exhaustive]` (mirroring CPUI's practice); construct via builders/constructors.
- **Deprecate first, remove later** (same policy CPUI documents): new API, old marked `#[deprecated(since, note)]`, removal in the next minor at the earliest. Changes that cannot coexist skip deprecation and carry a **Breaking** CHANGELOG entry.
- The router's own versioning: pre-1.0 `0.minor.patch`; minor may break; patch is compatible. A **CPUI-compat fix is a patch** of `leaf-router-cpui` where possible.
- Keep modules small; one concept per file. No global mutable state except the scoped hook context.
- Dependencies: core has none. Any dependency elsewhere needs a decision record (why, size, licence, maintenance).
- Comments explain *why*, never *what*. No TODOs without an issue reference or a line in `docs/PLAN.md`.

---

## 15. Milestones and tasks

Each milestone ends with: tests green, CHANGELOG entry, docs-site pages updated, `docs/PROGRESS.md` updated, decisions recorded.

**Phase 0: Audit and foundations** *(no feature code before this is done)*
- Establish the real CPUI API surface for 0.1.3, every later 0.1.x, every 0.2.x and the newest release; fill `compat/capabilities.toml` and `compat/versions.toml`; write `docs/COMPAT_AUDIT.md`.
- Decide the `Widget` floor: if `Widget`/`ui.add` is missing in 0.1.3, design `Link` as a function, not a widget, and record it.
- Prior art: read `fs-router` (has a gpui adapter test), `fncc-runtime` (gpui, stack-based router) and `beet_router`; write `docs/RESEARCH/prior-art.md` with what to borrow and avoid.
- Confirm crate-name availability, the trademark position, licence, MSRV, resolver version.
- Set up workspace, CI skeletons, `.gitignore` per [§4](#4-gitignore-rules-critical) with `docs-check` passing, `xtask ai-docs-init`, and the Starlight scaffold with the sidebar from [§13.2](#132-information-architecture-sidebar) (pages may be stubs).
- Measure CPUI `hello` baseline size and set the size budget.
- *Acceptance:* capability table complete with no `VERIFY` left; compat harness runs "hello router" on 0.1.3 and latest.

**Phase 1: Core and scanner**
- `leaf-router`: `Route` abstraction (as generated), `Location`, `SearchParams`, `History`, `Nav`, `Router::apply`, normalisation, errors; unit and property tests.
- `leaf-router-build`: scanner, conflict detection, codegen for static, dynamic and catch-all routes, `render`, `include_routes!`.
- *Acceptance:* fixtures snapshot-tested; conflicts fail the build with readable messages; a hello app navigates between three pages on **0.1.3 and latest**.

**Phase 2: Layouts, hooks, Link**
- Nested layouts, groups, optional catch-all, `not_found`, route/layout state, all hooks, `Link`, back/forward input.
- *Acceptance:* zero-allocation steady-state test passes; idle test passes; examples `nested-layouts` and `dynamic-params` run on the matrix.

**Phase 3: Search params, guard, scroll, titles**
- Search-param updates, guard with redirect loop protection, `TITLE`, scroll restoration (feature-gated), persistence helpers.
- *Acceptance:* guard-redirect example; docs pages for each feature with compiled snippets.

**Phase 4: CLI and scaffolding**
- `new`, `add`, `routes`, `check`, optional `dev`; template snapshot tests; templates compile across the matrix.

**Phase 5: Multi-window, polish, release readiness**
- Per-window routers with graceful single-window fallback; size and perf benchmarks; docs-site completion pass; `cargo about` notices; `release-check` xtask; first release candidate (human publishes).

**Continuous: CPUI tracking**
- Triage canary issues within the same working session when possible; ship compat patches; keep the Compatibility page current.

---

## 16. The agent notebook (`docs/`, untracked)

Create with `cargo xtask ai-docs-init`. Contents:

| File | Purpose |
|---|---|
| `README.md` | Index and how to use the notebook |
| `PLAN.md` | Milestones with status (`todo` / `doing` / `done` / `blocked`) and next actions |
| `DECISIONS.md` | Append-only decision log (ADR style, below) |
| `OPEN_QUESTIONS.md` | Questions for the human, with the default assumed meanwhile |
| `PROGRESS.md` | Append-only dated log: what changed, how it was verified, what is next |
| `CPUI_NOTES.md` | Verified CPUI API facts per version, with the source used |
| `COMPAT_AUDIT.md` | Phase 0 audit output |
| `RESEARCH/` | Prior-art notes and experiments |
| `SCRATCH/` | Throwaway work |

ADR template:

```markdown
## D-0NN: <short title>
- Date: YYYY-MM-DD
- Status: proposed | accepted | superseded by D-0MM
- Context: <what forced a decision>
- Options considered: <A, B, C with trade-offs>
- Decision: <chosen option>
- Consequences: <what gets easier/harder; follow-ups>
- Promote to public docs? yes/no (if yes, where in sites/docs)
```

Rules: the notebook is **private working memory**, so it may be lost between clones; anything that must survive goes in tracked files. Keep entries terse and dated. Never paste secrets. When a decision becomes public rationale, add it to *Design notes* in `sites/docs` and mark the ADR "promoted".

### Seed decisions (record in `docs/DECISIONS.md` at init)

- **D-001** CPUI requirement is `>=0.1.3` with no upper bound; canary-driven compat releases ([§6.1](#61-dependency-requirement)).
- **D-002** Core crate has zero dependencies and no CPUI dependency.
- **D-003** Routing is compile-time via the app's `build.rs`; no runtime filesystem access.
- **D-004** Workspace MSRV and Cargo resolver version: proposed, confirm in Phase 0.
- **D-005** All CPUI calls isolated in `compat.rs`; inherent-method shadowing preferred over version sniffing.
- **D-006** Navigation is a queued-intent model (`Nav`) applied once per frame; last intent wins; idempotent.
- **D-007** Page and layout signatures as in [§8.1](#81-file-conventions-srcroutes-configurable): provisional.
- **D-008** State lifetime rules as in [§8.6](#86-state-lifetime-rules-provisional-confirm-in-d-008): provisional.
- **D-009** Behaviour of hooks outside a render scope.
- **D-010** Next.js features deliberately cut (templates, loading/error boundaries, parallel and intercepting routes, metadata, route handlers).
- **D-011** Docs hosting provider (human).
- **D-012** Whether generated snippets are committed.
- **D-013** Documentation language variant (US/UK).
- **D-014** Licence and crate names (human).

### Seed open questions

1. Can CPUI export its version (a constant or `links` metadata) so the adapter can detect it reliably? Raise upstream.
2. What is the real `Widget` floor in 0.1.3?
3. Should `Link` support `keep_state` in v0.1?
4. Do we want a typed `Params` conversion (`u64`, `Uuid`) in v1 or strings only?
5. Does the docs site need versioned docs from day one (`starlight-versions`) or only after the first minor bump?
6. Is a Chinese translation of the docs desirable (CPUI ships English and Chinese)?

---

## 17. Definition of done (every change)

- [ ] Builds and tests pass on the **0.1.3** harness project **and** the latest CPUI.
- [ ] No new direct CPUI call outside `compat.rs`; capability table updated if a new API is used.
- [ ] Public API documented with a runnable example; `missing_docs` clean.
- [ ] No steady-frame allocations introduced (allocator test green); no repaint requests added.
- [ ] CHANGELOG entry (with **Breaking** marker if applicable).
- [ ] `sites/docs` updated (concept, reference, and any generated pages); `cargo xtask docs-check` and the link validator pass.
- [ ] `docs/PROGRESS.md` and, if relevant, `docs/DECISIONS.md` updated.
- [ ] No tracked file references `docs/` (the notebook) and `git check-ignore -v sites/docs/astro.config.mjs` is **not** ignored.
- [ ] Nothing published, tagged or deployed.

When in doubt: keep the router small, keep the app in charge of its state, and verify before you assume.
