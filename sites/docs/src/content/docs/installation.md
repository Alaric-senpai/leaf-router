---
title: Installation
description: "Crates, features, the CPUI version matrix, and MSRV."
---
Leaf Router supports CPUI 0.1.3 and later with no upper bound on the CPUI version requirement, so your application resolves a single CPUI version and the router adapts through a small compatibility layer.

```toml
[dependencies]
leaf-router = "0.1"
leaf-router-cpui = "0.1"
cpui = ">=0.1.3"

[build-dependencies]
leaf-router-build = "0.1"
```

The core crate has no dependencies and does not depend on CPUI. The adapter crate depends on CPUI and isolates every version-sensitive call behind compatibility traits, which lets a newer CPUI release work without forcing your application to pin an older copy. See [Version matrix](/compatibility/version-matrix/) for the tested versions.
