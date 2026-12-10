---
title: FAQ / Troubleshooting
description: "Common questions, and fixes for the problems people actually hit."
---

## Frequently asked

**Is Leaf Router a framework?**
No. It is a routing layer for CPUI applications. State management,
theming, windowing, notifications, and packaging stay with your
application and CPUI; the router moves you between screens and remembers
which screen you are on.

**Does the router read files at runtime?**
No. Routes are scanned and generated at build time and compiled into your
binary. A packaged application is still a single executable.

**Which CPUI and Rust versions do I need?**
CPUI 0.1.3 or newer (any published release), Rust 1.89 for the adapter
(matching CPUI's minimum) and 1.85 for the core, build, and CLI crates.
See [Installation](/installation/).

**Do parameter values arrive typed (numbers, UUIDs)?**
No — segments arrive as strings (`&str` in pages, owned `String` in the
route enum). Convert at the edge: `params.id.parse::<u64>()` with
whatever error handling your app prefers. String-only keeps generation
simple and predictable across every route shape.

**Why queue navigation instead of calling back into the app?**
Because a CPUI frame may build twice, and only the first pass reports
clicks. Queued intents applied once after rendering are idempotent under
that rule. See [The immediate-mode model](/concepts/immediate-mode/).

**Can state live in the router?**
Only screen-scoped scratch state, through `use_route_state` /
`use_layout_state`. Application state belongs in your own state type —
the router never touches it. See [State](/concepts/state/).

**What happens on iOS/Android, where there is one window?**
Multi-window requests degrade to ordinary navigation in the current
window. Nothing errors; the same code runs everywhere. See
[Multiple windows](/concepts/multiple-windows/).

**Is this an official CPUI project?**
No — Leaf Router is independent and unofficial. See the
[Unofficial-project notice](/project/unofficial-notice/).

## Troubleshooting

**A URL shows the not-found page.**
Check, in order: does the folder contain a `page.rs` with the exact
`pub fn page(...)` signature? Is the folder name what you think it is
(brackets matter: `[id]`, not `id`)? Run `cargo leaf routes` to see the
resolved table, then `cargo leaf check` for conflicts and unrecognized
files. A leading `[` typo makes a dynamic segment static, and vice versa.

**The build fails mentioning two route files.**
That is a route conflict — two files resolving to the same URL (for
example through different route groups), differing only in parameter
names, or in letter case. The message names both files. See the conflict
catalogue in [Errors and diagnostics](/reference/errors-and-diagnostics/).

**A guard redirects forever / lands on not-found.**
Guards are consulted again for every redirect target, up to eight hops;
after that, navigation resolves to not-found. Log or trace the `to` values
your guard sees — a redirect to a path the guard itself rewrites is the
usual loop. See [Guards and redirects](/concepts/guards-and-redirects/).

**Hooks return `None` everywhere.**
`with_scope` is not installed around your render (or the component is
rendered outside it, e.g. in a separately drawn dialog). Install the
scope in `App::ui` around `render(...)` and apply the `Nav` afterwards.
See [Hooks](/concepts/hooks/).

**Back goes somewhere unexpected after a redirect.**
Redirect targets replace the original destination in history — Back
returns to the page before the guarded navigation, never to the
intermediate redirect source. That is intentional; see
[Navigation](/concepts/navigation/).

**My generated pages stop recompiling.**
The generator watches the routes directory and every file in it. If you
generate route files with another tool, make sure that tool finishes
before `cargo build` starts; `cargo leaf check` verifies the tree
independently of the build.

## Still stuck?

Open an issue with your routes tree (`cargo leaf routes` output), the
failing URL, and — for compile errors — the full compiler message.
