# Compat audit — Phase 0 (2026-12-10)

## Versions checked

Crates.io via API: exactly 7 versions (0.1.0–0.1.4, 0.2.0, 0.2.1); latest 0.2.1 published 2026-12-10; MSRV 1.89, edition 2024 for all. Compat matrix in `compat/versions.toml`: 0.1.3 (floor), 0.1.4 (newest 0.1.x), 0.2.0, 0.2.1 (newest), git:dev allowed-to-fail.

## Capability floors (zero VERIFY remaining)

Baseline (0.1.3): widget-trait (`Widget`, `Ui::add`, required), ui-key, ui-local, window-id (`Ui::window`, `Window::named`), open-window, set-title, actions-keymap, button-link-style (`Button::link`), command-modifier.
Gated to 0.1.4 (shadow-trait fallback = no-op/false/0.0, documented recipe): back-forward-input (`back_pressed`/`forward_pressed`), middle-click (`middle_clicked`), scroll-offset (`scroll_offset`), set-scroll-offset (`set_scroll_offset`).

All CPUI calls isolated in `crates/leaf-router-cpui/src/compat.rs` (D-005). Inherent methods win over trait fallbacks automatically; no version sniffing, no `cargo metadata` from build.rs.

## Widget floor — resolved

`Widget`/`Ui::add` present in 0.1.3 crate source (§7 source 2). `Link` is a `Widget` on the baseline; no function-based fallback needed. Open question Q2 closed.

## Crate names

Checked crates.io API 2026-12-10: `leaf-router`, `leaf-router-cpui`, `leaf-router-build`, `cargo-leaf` all return 404 (available/unpublished). Working names centralized in workspace `[workspace.metadata.leaf-router]` and `sites/docs/src/site.config.ts`; rename via `cargo xtask rename` (stub until implemented).

## Trademark

TRADEMARKS.md fetched from repo: descriptive use of the CPUI name is permitted; modified distributions need their own name; no logo use. Planned phrasing "a file-based router for CPUI" + "unofficial, not affiliated with the CPUI project" notice in README/docs footer complies. Licence: MIT (D-014, human override; CPUI itself is Apache-2.0 — MIT is compatible for linking/using, we do not copy CPUI source).

## Prior art — gap recorded

AGENTS.md §15 names fs-router (gpui adapter), fncc-runtime (gpui stack router), beet_router. GitHub API searches for `fs-router gpui`, `fncc-runtime gpui`, `beet_router` returned no usable repos on 2026-12-10. Do not fabricate notes; retry with web search/other spellings before Phase 1. Meanwhile design follows documented CPUI/Next.js App Router patterns.

## Acceptance status

Phase 0 acceptance (capability table complete, hello router on 0.1.3 + latest, docs-check passing) is not yet fully met: capability table written, workspace/xtask/docs-check being verified now; harness hello-router and Starlight scaffold remain (see PROGRESS.md next steps).
