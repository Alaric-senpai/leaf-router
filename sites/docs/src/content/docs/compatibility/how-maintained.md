---
title: How compatibility is maintained
description: "One compatibility module, automatic fallbacks, a full version harness, and a daily canary — how support for every CPUI release works."
---

Supporting every CPUI release from 0.1.3 upward sounds like a lot of
versions to chase. It works because compatibility is handled
**structurally** — by where code is allowed to live and how new APIs are
adopted — rather than by testing combinations by hand.

## One module touches CPUI

Every CPUI call the adapter makes goes through a single module,
`crates/leaf-router-cpui/src/compat.rs`. Nothing else in the adapter names
CPUI APIs directly. When CPUI changes an API, there is exactly one place
to absorb the difference, and the rest of the router — hooks, `Link`,
window management — is untouched.

## Newer APIs are adopted automatically

Some capabilities arrived after 0.1.3 (back/forward input, middle-click,
scroll offsets in 0.1.4). For each, the compatibility module defines a
small extension trait with a documented fallback implementation:

- On CPUI versions that provide the real method, Rust's method resolution
  prefers the inherent method — **the real API is used automatically**.
- On older versions, the trait's fallback (for example, "no back input")
  is used instead.

No version numbers are sniffed at compile time, which means a future
CPUI release gets the same treatment: if it ships the method, the router
uses it; if a signature ever changes incompatibly, that is the one case
handled with a targeted compatibility update.

## The capability table is the source of truth

`compat/capabilities.toml` in the repository lists every CPUI API the
adapter touches, the version that introduced it, and the fallback used
before that version. The [Capability fallbacks](/compatibility/capability-fallbacks/)
page is generated from the same facts. If the table and reality ever
disagree, that is treated as a bug.

## The harness proves it

`cargo xtask compat` generates a throwaway project per CPUI version —
0.1.3 through the newest published release (currently 0.4.3) — that depends on the local adapter and pins
CPUI precisely, type-checks it, and asserts that **exactly one** CPUI
version appears in the dependency graph (a duplicate would mean the
adapter and the app linked different CPUI copies, which fails loudly instead).

## The canary watches upstream

A scheduled workflow runs daily from `main`. It asks crates.io for the
newest published CPUI version, runs the compatibility harness against exactly
that version, and reports the result without waiting for the version to be
added to the regular matrix first. If the check fails, it opens one issue for
that CPUI version (repeating failures update the same issue with the new run
link) so the adapter can be updated promptly. Compatibility fixes ship as patch
releases of `leaf-router-cpui`.

## Reporting a break

If a CPUI version fails to compile against the adapter, please report:

1. The CPUI version (from `cargo tree -d` or your `Cargo.toml`),
2. The full compiler error,
3. Whether a direct `cpui = "=<version>"` pin reproduces it.

That is enough to reproduce the issue in the harness.

## See also

- [Version matrix](/compatibility/version-matrix/) — tested releases and
  per-crate requirements.
- [Capability fallbacks](/compatibility/capability-fallbacks/) — what
  behaves differently on 0.1.3.
