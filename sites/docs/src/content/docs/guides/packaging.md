---
title: Packaging and release notes
description: "panic=abort, single executable, and mobile packaging."
---
Routes are compiled into your binary, so packaging is unaffected by the router: there are no runtime files to bundle, and the single-executable model CPUI recommends continues to hold. `cargo-packager` flows work unchanged because build scripts run as usual before packaging.

For mobile targets, where the application may be built as a library crate, route generation still happens in your crate's build output directory and the generated code is target-agnostic. Release builds may use CPUI's recommended profile (`lto = "fat"`, `codegen-units = 1`, `strip = true`, `panic = "abort"`) without modification.
