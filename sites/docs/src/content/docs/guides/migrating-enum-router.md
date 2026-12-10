---
title: Migrating a hand-written enum router
description: "Move an existing enum router to file-based routes."
---
Many CPUI applications start with a hand-written enum and a `match` in `ui`. Migrating to file-based routing is incremental: keep your existing route enum cases as folders, move each screen's rendering into the corresponding `page.rs`, and let the generated `Route` enum replace the hand-written one.

Shared chrome moves into `layout.rs` files, parameters that used to be stored beside the enum become typed route fields, and navigation calls that used to assign the enum become `Nav` intents. Application state, widgets, and event handling carry over unchanged.
