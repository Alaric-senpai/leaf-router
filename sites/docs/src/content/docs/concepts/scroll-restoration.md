---
title: Scroll restoration
description: "Remember each history entry's scroll offset and restore it on back/forward — recording, restoring, and lifecycle rules."
---

Each history entry remembers the scroll offset of the page that produced
it. Traveling back or forward restores the destination entry's offset, so
returning to a long page lands where the reader left it — the behavior
everyone expects from a browser, built into `History` itself.

Two helpers in `leaf-router-cpui` do the work; both take the scroll
area's `Response` (the return value of building the area):

```rust
// record — after building the scrollable content
router.set_current_scroll_offset(leaf_router_cpui::scroll_offset(ui, &area));

// restore — when rendering an entry arrived at via back/forward
leaf_router_cpui::restore_scroll(ui, &area, router.current_scroll_offset());
```

Offsets are `f32` values in the same unit CPUI's scroll area reports.

## Recording

Read the offset **every frame** after building the area and store it on
the current history entry. Recording is a cheap read — the common pattern
is to do it wherever the scroll area is built, with access to both the
`Response` and a router handle (your app glue, or a field on your own
state that the page writes and the glue reads).

```rust
let (_, area) = ui.scroll().h(240).children_with_response(|ui| {
    // Build the scrollable content here.
});
router.set_current_scroll_offset(leaf_router_cpui::scroll_offset(ui, &area));
```

`children_with_response` hands you the area's `Response` — the handle
both helpers need. Pages with several independent scroll areas record the
one that carries the reading position (usually the page's main area).

## Restoring

Apply the stored offset for the current entry when rendering it:

```rust
leaf_router_cpui::restore_scroll(ui, &area, router.current_scroll_offset());
```

Because layout is computed after widgets are declared, restoration takes
effect in the frame that follows the navigation — the router does not
request extra repaints to make it happen sooner. Restoring the offset of
a freshly pushed entry (which starts at `0`) is a harmless scroll-to-top.

## Lifecycle

The router keeps offsets parallel to history entries, so every history
operation carries them along:

| Event | Effect on stored offsets |
|---|---|
| Push a new entry | The new entry starts at `0`; the previous entry keeps its recorded offset. |
| Replace the current entry | That entry's offset resets to `0`. |
| Back or forward | The destination entry's offset is restored. |
| Refresh | The current entry keeps its offset. |
| Push after going back | Forward entries — and their offsets — are discarded, exactly like the entries themselves. |
| History restored from paths | Every entry starts at `0`. |

## Availability

Scroll-offset control arrived in CPUI 0.1.4. The helpers compile and run
on every supported CPUI version: on versions without scroll control they
read `0` and treat restoration as a no-op. Content remains fully
reachable in that case — navigation simply starts at the top of the new
page; only position recall is unavailable.

## See also

- [Navigation](/concepts/navigation/) — history, back/forward, and how
  entries are created.
- [State](/concepts/state/) — what the router stores versus what your
  application owns.
- [Compatibility: capability fallbacks](/compatibility/capability-fallbacks/)
  — version-by-version behavior.
