---
title: Guards and redirects
description: "Optional navigation guards and loop protection."
---
An optional root `guard.rs` can allow or redirect any navigation before it is committed. Redirects are followed up to a fixed bound; a guard that redirects in a loop resolves to the not-found route, keeping navigation deterministic and safe.

Guards receive your application state and the destination location, which makes them a natural place for authentication checks and canonical-path enforcement before history is updated.

The complete reference for this topic is in preparation. The concepts and conventions described in the surrounding documentation apply in the meantime.
