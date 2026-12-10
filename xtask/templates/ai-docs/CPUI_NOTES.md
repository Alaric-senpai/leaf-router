# CPUI notes (verified facts)

Source protocol (AGENTS.md §7): docs.rs exact version → crate source → CHANGELOG Breaking entries → cpui.io guides (latest only). Unverified items stay tagged `[VERIFY]`; none remain open as of 2026-12-10.

## Published versions (crates.io, verified 2026-12-10)

0.1.0, 0.1.1, 0.1.2, 0.1.3, 0.1.4, 0.2.0, 0.2.1. Latest/newest = 0.2.1 (2026-12-10). All: MSRV 1.89, edition 2024, licence Apache-2.0. Repo: github.com/DEEIX-AI/cpui.

## Baseline 0.1.3 (crate source audited)

Present from 0.1.3:
- `Widget` trait + `Ui::add<W>(W) -> Element` (ui.rs:784) — Link can be a Widget on baseline.
- `Ui::key<R>(key: impl Hash, f) -> R` (ui.rs:758), `Ui::local<T: Clone>(..) -> T` (ui.rs:980).
- `Ui::window(&self) -> Window` (window.rs:129), `Ui::open_window(&mut self, Window, Options)` (window.rs:151), `Window::named`.
- `Ui::set_title(&mut self, impl Display)` (ui.rs:649).
- `actions!` macro, `Keymap`, `Button::link` (ui/button.rs:186), `ui.input().command`.
- Offscreen testing: `Offscreen`, `Context`, `snapshot()`, `request_repaint`.
- Public re-exports used by adapter: `cpui::Length`, `cpui::Response`.

Absent in 0.1.3, added in 0.1.4 (CHANGELOG #144, #196, #204):
- `Ui::back_pressed`, `Ui::forward_pressed`, `Response::middle_clicked` / `Element::middle_clicked`.
- `Ui::scroll_offset(&Response) -> f32`, `Ui::set_scroll_offset(&mut self, &Response, impl Length)`, `Ui::request_repaint_after`.
- Signatures identical across 0.1.4 / 0.2.0 / 0.2.1 → inherent-method shadowing in `compat.rs` is viable; no signature cfg needed.

## 0.2.0 breaking changes (CHANGELOG)

- `Style::radius` becomes `Corners` with per-corner radii (#257).
- `icon`/`icon_end` take `impl Into<IconSource>` instead of `IconName` (#314).
- `Ui::custom` / `CustomOptions` removed (#362).
- Adds `Ui::monitors`, `Options::parent`, scroll metrics. Adapter must not use removed/changed APIs; check before Phase 2.

## 0.2.1 additions

`Ui::breadcrumb`, `Ui::tooltip_with`, `Ui::radio_group`, wayland transparency — not needed by router baseline.

## Trademark (TRADEMARKS.md, fetched 2026-12-10)

Apache-2.0 covers code, not the CPUI name/logo. Descriptive use is allowed ("built with CPUI", "a file-based router for CPUI"); a modified/forked distribution needs its own name and must not use the logo suggestively. Our phrasing plus "unofficial, not affiliated with the CPUI project" notice is compliant.
