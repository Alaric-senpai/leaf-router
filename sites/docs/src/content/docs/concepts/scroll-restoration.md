---
title: Scroll restoration
description: "Recalling and restoring the scroll offset of each history entry."
---
Each history entry remembers the scroll offset of the page that produced it. When the user travels back or forward, the offset recorded for that entry is restored, so returning to a long page lands where the reader left it.

## Recording an offset

After building a scrollable area, read its current offset and store it on the router:

```rust
let (_, area) = ui.scroll().h(240).children_with_response(|ui| {
    // Build the scrollable content here.
});
router.set_current_scroll_offset(leaf_router_cpui::scroll_offset(ui, &area));
```

The router keeps one offset per history entry. Offsets are recorded in the same unit the underlying scroll area reports.

## Restoring an offset

After rendering the page for a newly committed location, apply the stored offset for the current entry:

```rust
leaf_router_cpui::restore_scroll(ui, &area, router.current_scroll_offset());
```

Because layout is computed after widgets are declared, restoration takes effect in the frame that follows the navigation rather than by requesting extra repaints.

## Lifecycle

| Event | Effect on the stored offset |
|---|---|
| Push a new entry | The new entry starts at offset `0`; the previous entry keeps its recorded offset. |
| Replace the current entry | The offset resets to `0`. |
| Back or forward | The destination entry's offset is restored. |
| Refresh | The current entry keeps its offset. |
| Push after going back | Forward entries, and their offsets, are discarded. |

History restored from paths starts every entry at offset `0`.

## Availability

The helpers are available on every supported CPUI version. On versions without scroll-offset control they read `0` and treat restoration as a no-op, so navigation simply starts at the top of the new page. Content remains fully reachable in that case; only position recall is unavailable.

## See also

- [Navigation](/concepts/navigation/) — back and forward between entries
- [State](/concepts/state/) — what the router stores versus what your application owns
