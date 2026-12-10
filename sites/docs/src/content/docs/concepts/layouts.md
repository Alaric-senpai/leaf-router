---
title: Layouts
description: "Wrap pages in shared chrome that stays mounted while you navigate — nesting, parameters, and layout state."
---

A layout is shared frame around your pages: a header, a sidebar, a toolbar.
You define it once in a `layout.rs` file, and it wraps the page in its
folder plus **every page and layout below it**.

```text
src/routes/
├── layout.rs            ← wraps everything
├── page.rs              ← /
└── settings/
    ├── layout.rs        ← wraps everything under /settings
    ├── page.rs          ← /settings
    └── profile/
        └── page.rs      ← /settings/profile
```

At `/settings/profile`, the rendered tree is:

```text
root layout
└── settings layout
    └── profile page
```

Remove the profile page and the settings page renders in the same place.
The layouts do not remount when you move between their children — that is
the point, and it is what makes layouts the right home for navigation bars,
sidebars, and anything with its own scroll position or form state.

## Writing a layout

A layout file exports a `layout` function. It receives the same arguments
as a page, plus a `children` callback that renders the wrapped content:

```rust
use super::Params;

pub fn layout(
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    nav: &leaf_router::Nav,
    _params: &Params<'_>,
    children: &mut dyn FnMut(
        &mut crate::AppState,
        &mut cpui::Ui<'_>,
        &leaf_router::Nav,
    ),
) {
    ui.column().children(|ui| {
        ui.heading("Settings");
        children(app, ui, nav);
    });
}
```

How to read it:

- Draw your chrome first, then call `children(app, ui, nav)` where the page
  belongs. The call renders the next layout down, or the page itself.
- Call `children` **exactly where the content should appear**. Calling it
  twice renders the page twice. Not calling it hides the page entirely —
  a common first-layout bug that looks like "my page does not render".
- The closure takes `app`, `ui`, and `nav` explicitly because CPUI builders
  borrow `ui` until placed; the generated nesting handles the plumbing.
- Layouts draw inside the same per-route widget key as their page, so
  widget identity (focus, caret, scroll) does not leak between routes.

## Layout parameters

A layout receives its **own** generated `Params` — the parameters of its
own prefix, not the page's. A layout at `users/[id]/layout.rs` sees the
`id` of the user section it wraps, while the page below it sees its own
full parameter set. This lets a layout fetch or display section-scoped
data before delegating.

## Layouts in group folders

A `(group)/` folder contributes no URL segment, but it may carry a
`layout.rs` that applies to every page inside the group. This is how two
unrelated URL trees share different chrome:

```text
src/routes/
├── (marketing)/
│   ├── layout.rs        ← marketing header/footer
│   └── pricing/page.rs  ← /pricing
└── (app)/
    ├── layout.rs        ← app sidebar
    └── dashboard/page.rs
```

See [File-based routing](/concepts/file-based-routing/) for more on
groups.

## State that outlives navigation

Because a layout stays mounted, state stored in it survives moving between
its pages — a sidebar's scroll position, a filter box, an expanded tree.
Two mechanisms are available; pick by lifetime:

- **Module-level state in your app struct.** Layouts receive `&mut AppState`
  every frame, so fields on your state naturally persist wherever the
  layout renders. This is the default and usually enough.
- **Layout state from the router.** `use_layout_state` (see
  [Hooks](/concepts/hooks/)) gives you a handle keyed to the layout's
  position; it is dropped when the layout unmounts. Use it when several
  instances of a layout could exist, or when you want the router to own
  the lifetime.

Page-level state is different — it resets when the route value changes.
[State](/concepts/state/) explains both lifetimes and when to use each.

## Highlighting navigation inside a layout

Layouts commonly render navigation. Two hooks help:

- `use_pathname()` returns the current path, so a layout can compare it
  against each destination.
- `use_selected_layout_segment()` returns the segment **below** the
  calling layout, which is how you highlight "which settings section am I
  in" without parsing the full path yourself.

The `Link` widget also highlights itself on the active route when rendered
inside the hook scope. See [Hooks](/concepts/hooks/) and
[Navigation](/concepts/navigation/).

## Common layout patterns

- **Root shell:** one root layout with the app header and a content area;
  optional section layouts below it.
- **Sidebar + content:** layout draws a row — sidebar widget, then
  `children` — and the sidebar uses `use_selected_layout_segment` to
  highlight the current section.
- **Wizard steps:** a layout renders a step indicator derived from the
  selected segment, with pages for each step below.

## See also

- [State](/concepts/state/) — route state vs. layout state lifetimes.
- [Hooks](/concepts/hooks/) — selected-segment and state hooks.
- [A sidebar + content app](/guides/sidebar-app/) — the pattern worked
  end to end.
