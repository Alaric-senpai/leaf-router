---
title: CPUI version matrix
description: "Every CPUI release from 0.1.3 upward is supported — which versions are tested, and what each crate requires."
---

Leaf Router supports **every published CPUI release from 0.1.3 upward**,
including future ones. You do not need to ask permission from a version
table before upgrading CPUI: the adapter declares

```toml
cpui = ">=0.1.3"
```

with **no upper bound**, so your application resolves exactly one CPUI —
the one you chose — and the router works against it. The core, build, and
CLI crates do not depend on CPUI at all and are unaffected by CPUI releases.

## Tested versions

| CPUI | Role |
|---|---|
| 0.1.3 | Supported floor — the oldest release the adapter compiles against |
| 0.1.4 | Newest 0.1.x; adds back/forward input, middle-click, scroll offsets |
| 0.2.0 | First 0.2.x (includes upstream breaking changes in styling/icon APIs) |
| 0.2.1 | Previous release |
| 0.3.0 | Previous release |
| 0.4.0 | Previous release |
| 0.4.1 | Previous release |
| 0.4.2 | Previous release |
| 0.4.3 | Newest published release |
| `git:dev` | Upstream development branch — exercised daily by the canary, allowed to fail |

The example applications are built against both the floor (0.1.3) and the
newest release, and the compatibility harness type-checks the adapter
against every version above.

## What a new CPUI release means for you

Because there is no upper bound, a compatible new CPUI release works
immediately. In the rare case a CPUI minor changes an API the adapter
relies on in a breaking way, that CPUI version may not compile until an
adapter patch release lands — the daily canary exists to make that window
as short as possible (see [How compatibility is
maintained](/compatibility/how-maintained/)). If you are pinned to an
older CPUI, nothing changes for you: every release from 0.1.3 upward keeps
working.

## Requirements by crate

| Crate | CPUI requirement | Rust requirement |
|---|---|---|
| `leaf-router` (core) | none | 1.85 |
| `leaf-router-build` | none | 1.85 |
| `leaf-router-cpui` (adapter) | `>=0.1.3`, no upper bound | 1.89 (CPUI's own minimum) |
| `cargo-leaf` (CLI) | none | 1.85 |

All crates use edition 2024, matching CPUI.

## Pinning CPUI

Pin when you need reproducibility, exactly as you would for any
dependency:

```toml
cpui = "=0.1.3"   # or any other published release ≥ 0.1.3
```

Only one CPUI can be linked into an application at a time — the router is
designed so the adapter and your app always share the same copy, never a
second, mismatched one.

## See also

- [How compatibility is maintained](/compatibility/how-maintained/) — the
  harness, the canary, and how to report a break.
- [Capability fallbacks](/compatibility/capability-fallbacks/) — what
  differs between 0.1.3 and 0.1.4.
- [Installation](/installation/) — dependency setup.
