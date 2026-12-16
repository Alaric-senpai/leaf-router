---
title: Design notes
description: "Why the router is shaped the way it is — compile-time routes, queued intents, a zero-dependency core, and deliberate omissions."
---

Design records explain the reasoning behind the router's shape, so the
trade-offs stay visible as CPUI evolves. The short version:

## Routes are compiled in, never read at runtime

The folder tree under `src/routes/` is scanned by your `build.rs` and
turned into Rust code (`OUT_DIR/leaf_routes.rs`). The finished binary
contains every route and reads no routing files. That keeps CPUI
applications single-file executables, makes builds work under
`cargo-packager` and mobile library crates unchanged, and turns route
conflicts into build errors with both file names in the message — instead
of surprising behavior at runtime.

## Navigation is queued, then applied once

A CPUI frame may build its interface twice when input or layout changes
state, and only the first pass reports interaction results. Callbacks that
navigated immediately would run unpredictably under that rule. So pages
and `Link` widgets **queue an intent** on `Nav` (`push`, `replace`,
`back`, …), and the app applies the queue once after rendering. The last
intent of a frame wins, pushing the current URL is ignored, and applying
twice is a no-op — navigation is idempotent by construction. See
[The immediate-mode model](/concepts/immediate-mode/).

## The core crate has zero dependencies

`leaf-router` contains history, locations, search params, and the
navigation state machine with no third-party code and no CPUI dependency.
That keeps the dependency tree clean for license reporting, makes the
core testable without a UI, and confines all CPUI version risk to the thin
adapter crate. Path parsing is hand-written for the same reason: strict
UTF-8 percent-decoding, length caps, and predictable normalization matter
more than reusing a URL library's opinions.

## Compatibility is structural, not a matrix of hacks

All CPUI calls live in one module, and newer APIs are picked up through
inherent-method shadowing with trait fallbacks — no version sniffing, no
`cfg` forests. The `cpui = ">=0.1.3"` requirement (no upper bound) exists
so an app never ends up linking two incompatible CPUI copies; the harness
and daily canary keep the promise honest. See
[How compatibility is maintained](/compatibility/how-maintained/).

## The router stays out of your state

CPUI applications own their state; the router holds only navigation state
and the scoped handles you explicitly request (`use_route_state`,
`use_layout_state`). There is deliberately no store, no context
provider tree, and no selector library — those would fight the host
framework rather than complement it. See [State](/concepts/state/).

## Deliberate omissions

The Next.js App Router model inspired the file conventions, but several
of its features are excluded on purpose, because CPUI's model cannot
carry them honestly:

- **No data loading, suspense, or error boundaries.** The recommended
  release profile aborts on panic, so there is no panic-catching
  mechanism to build boundaries on; loading would need an async runtime
  the router refuses to own.
- **No templates, parallel or intercepting routes, metadata exports, or
  route handlers.** Each presupposes a server, a stream, or a second
  routing dimension CPUI does not have.
- **No repaint or polling.** Frames happen on CPUI's schedule; the router
  reacts to queued intents and never requests repaints itself.

Excluding these keeps the router small, the binary honest, and the
steady frame allocation-free.
