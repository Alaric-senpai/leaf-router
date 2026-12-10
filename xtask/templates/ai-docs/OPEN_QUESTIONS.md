# Open questions for the human

Each entry: question, assumed default meanwhile, revisit trigger.

1. Can CPUI export its version (constant or `links` metadata) so the
   adapter can detect it reliably? Raise upstream.
   Default: trait shadowing, no sniffing (D-005). Revisit: if a capability
   needs cfg version-gating we cannot probe.
2. What is the real `Widget` floor in 0.1.3?
   RESOLVED 2026-12-10: `Widget`/`ui.add` exist in 0.1.3 (verified in
   crate source) → `Link` is a widget from day one.
3. Should `Link` support `keep_state` in v0.1?
   Default: yes (accepted). Revisit: Phase 2 design.
4. Typed `Params` conversion (u64, Uuid) in v1 or strings only?
   Default: strings only in v0.1 (accepted).
5. Versioned docs from day one (`starlight-versions`)?
   Default: no (accepted); revisit at first minor bump.
6. Chinese translation of the docs site?
   Default: no for v0.1; revisit after first release.
