# Progress (append-only)

## 2026-12-10 — Phase 0 started
- Read AGENTS.md; delivered roadmap; human accepted all defaults,
  licence MIT, authorized Phase 0. No commits (none requested).
- Audited CPUI 0.1.3/0.1.4/0.2.0/0.2.1 crate sources + CHANGELOG +
  TRADEMARKS.md; crates.io: 7 versions, latest 0.2.1, MSRV 1.89.
- Verified: Widget floor is 0.1.3; back/forward, middle-click, scroll
  offsets gated to 0.1.4. All four crate names available.
- Wrote `.gitignore` (§4), workspace `Cargo.toml`, `rust-toolchain.toml`,
  four crate skeletons, xtask (`ai-docs-init`, `docs-check`), compat TOMLs.
- Next: run `cargo xtask ai-docs-init`; verify `cargo metadata`;
  Starlight scaffold; hello size baseline.
