---
title: Tabs and sub-navigation inside a page
description: "Three ways to build tabs — local state, a search parameter, or nested routes — and when to pick each."
---

Tabs sit *inside* a page, so there are three legitimate ways to build
them. Pick based on whether the selected tab should be addressable
(shareable, back-button friendly) or purely local:

| Approach | In the URL? | Back button | Best for |
|---|---|---|---|
| Local state | No | Tab switch is not a history entry | View-only tabs (preview modes, wizards) |
| Search parameter (`?tab=`) | Yes, as a query | Restores the tab, same page | Lightweight sub-navigation, filters |
| Nested routes | Yes, as a path | Full history per tab | Tabs with their own pages, titles, scroll |

## Local state tabs

Keep the selection in app state (or route state, if it should reset per
page) and switch content in the page body:

```rust
let tabs = ["Profile", "Posts", "Settings"];
for (index, tab) in tabs.iter().enumerate() {
    if ui.button(*tab).clicked() {
        app.selected_tab = index;
    }
}
match app.selected_tab {
    0 => draw_profile(ui),
    1 => draw_posts(ui),
    _ => draw_settings(ui),
}
```

Nothing reaches the URL: refreshing or deep-linking always lands on tab
0, and Back leaves the page entirely. That is often exactly right.

## Search-parameter tabs

Model the tab as a query parameter on one page. The tab is then part of
the location — shareable, restored by Back/forward, and unique per
history entry — without adding routes:

```rust
let tab = leaf_router_cpui::use_search_params()
    .and_then(|params| params.get("tab").map(str::to_owned))
    .unwrap_or_else(|| "profile".to_owned());

for name in ["profile", "posts", "settings"] {
    if ui.button(name).clicked() {
        // Queue the same page with a different query string.
        let _ = nav.push_path(&format!("/settings?tab={name}"));
    }
}

// render the section named by `tab`
```

Because the query lives in the location, navigation to an identical URL
is ignored as a duplicate, while a different `?tab=` is a real history
entry. To keep per-tab scratch state across switches, mark the intent
keep-state (`nav.push_path_keep_state(...)`) — see
[State](/concepts/state/).

## Nested-route tabs

When each tab deserves its own page — its own title, scroll position,
and route state — make the tabs nested routes under a layout that draws
the tab bar:

```
src/routes/settings/
├── layout.rs          ← tab bar + children
├── profile/page.rs    ← /settings/profile
└── posts/page.rs      ← /settings/posts
```

The tab bar is then ordinary links in the layout, with `exact()`
active-styling for the selected tab:

```rust
ui.add(leaf_router_cpui::Link::new("Profile", Route::SettingsProfile).exact());
ui.add(leaf_router_cpui::Link::new("Posts", Route::SettingsPosts).exact());
children(app, ui, nav);
```

Each tab gets full history, its own `TITLE`, per-entry scroll offsets,
and route state that resets when you leave it. The cost is one page file
per tab and the nesting rules from [Layouts](/concepts/layouts/).

## Choosing

Start with local state. Promote to a search parameter when users need to
share or restore the tab, and to nested routes when tabs grow into
screens of their own. The three compose: a nested-route tab bar can
still use a `?filter=` search parameter inside one of its pages.

## See also

- [Search params](/concepts/search-params/) — the query-string toolkit.
- [Layouts](/concepts/layouts/) — nested pages and tab-bar layouts.
- [State](/concepts/state/) — route state and keep-state navigation.
