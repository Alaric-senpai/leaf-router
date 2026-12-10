---
title: How compatibility is maintained
description: "The canary, the policy, and how to report a break."
---
Compatibility is maintained structurally. Every CPUI call in the adapter goes through one module, and newer APIs are preferred automatically through inherent-method shadowing: where a newer CPUI provides a method, it is used; where it does not, a trait fallback supplies documented default behavior. No version sniffing is required, which also keeps future releases working.

The capability table in `compat/capabilities.toml` is the single source of truth mapping each CPUI API the adapter touches to the version that introduced it and the fallback used before that version. Generated compatibility projects pin CPUI precisely and assert that exactly one CPUI version appears in the dependency graph.
