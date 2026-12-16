---
title: Cargo features
description: "The router defines no Cargo features; this page records that and explains why."
---

None of the router crates defines a Cargo feature. Every capability is
always compiled in:

| Crate | Features | Default |
|---|---|---|
| `leaf-router` | none | n/a |
| `leaf-router-cpui` | none | n/a |
| `leaf-router-build` | none | n/a |
| `cargo-leaf` | none | n/a |

## Why no features

Differences between CPUI versions are absorbed at compile time by the
compatibility layer in `leaf-router-cpui`, using inherent-method
shadowing rather than feature flags. Applications therefore never need to
enable or disable anything based on their CPUI version; the same
dependency line works from CPUI 0.1.3 upward.

`leaf-router` has no dependencies at all, so a feature could not gate a
dependency either.

If a future capability genuinely needs opt-in (for example, an optional
integration crate), it will be added here with its default, cost, and
since version.
