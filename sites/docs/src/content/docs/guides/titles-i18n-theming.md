---
title: Titles, i18n and theming
description: "Declare window titles at build time, localize them yourself, and let navigation follow the CPUI theme."
---

Every page can declare its window title once, next to its rendering code:

```rust
// src/routes/about/page.rs
pub const TITLE: &str = "About";
```

When that page becomes current, the generated rendering code sets the
window title before the page body runs. The value must be a
**string-literal `const`** — it is read at build time by the route
scanner, so it cannot be computed from runtime state. A malformed
declaration (an expression instead of a literal, a missing type) is a
build error that names the file; see
[Errors and diagnostics](/reference/errors-and-diagnostics/).

`TITLE` lives in `page.rs` only — one title per page, applied when the
page becomes the current route. Layouts do not declare titles; the
innermost page being rendered owns the window title.

## Localization

Translating strings is always your application's responsibility — the
router has no locale machinery. Because `TITLE` is a build-time literal,
localization keys off it at build time:

```rust
#[cfg(feature = "fr")]
pub const TITLE: &str = "À propos";

#[cfg(not(feature = "fr"))]
pub const TITLE: &str = "About";
```

Or skip the constant for pages whose title depends on runtime state
(they all come from your own strings table) and set it directly in the
page:

```rust
pub fn page(
    app: &mut crate::AppState,
    ui: &mut cpui::Ui<'_>,
    _nav: &leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.set_title(app.strings.about_title());
    // ...render the page
}
```

Setting the title from the page overrides the declared `TITLE` constant
for that page. Pick one source of truth per page so the displayed title
is never ambiguous.

## Theming

Navigation visuals are drawn from the active CPUI theme — `Link` uses
the theme's accent color for its active state and muted styling
otherwise, and nothing in the router hard-codes colors. Practical
consequences:

- Light and dark themes work with zero router configuration; switching
  theme restyles navigation automatically.
- Custom chrome around navigation should use the styling helpers CPUI
  provides (`ui.theme()` values and widget modifiers) rather than
  literals, so your shell and the router's links age together.
- Active states derive from the current location, not from colors you
  pass in — a `Link` knows whether it points at the current page (see
  [Navigation](/concepts/navigation/)).

## See also

- [Guards and redirects](/concepts/guards-and-redirects/) — controlling
  which pages (and their titles) are reached.
- [State](/concepts/state/) — keeping locale and preference state
  outside the router, in your app state.
- [Route file conventions](/reference/route-file-conventions/) — the
  `TITLE` rule among the other special files.
