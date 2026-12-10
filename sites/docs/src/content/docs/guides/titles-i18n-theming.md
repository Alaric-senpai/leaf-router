---
title: Titles, i18n and theming
description: "Page title constants, localization ownership, and theme-consistent navigation."
---
A page can declare its window title with a `TITLE` constant in `page.rs`:

```rust
pub const TITLE: &str = "About";
```

When the page becomes current, the router sets the window title to this value. The constant must be a string literal; the value is read at build time, so the title cannot be computed from runtime state. A malformed declaration is reported as a build error.

## Localization

Translating the title remains your application's responsibility. Because the constant is a literal, localized titles are selected at build time — for example with `cfg` — or set directly by the page after arrival:

```rust
pub fn page(
    app: &mut crate::AppState,
    ui: &mut leaf_router_cpui::Ui<'_>,
    _nav: &mut leaf_router::Nav,
    _params: &Params<'_>,
) {
    ui.set_title(app.strings.about_title());
    // ...render the page
}
```

Setting the title from the page itself overrides the declared constant. Choose one source of truth per page so the displayed title is never ambiguous.

## Theming

Navigation visuals draw from the active CPUI theme. Link styling follows the theme's accent and muted colors, and active states are derived from the current location rather than from hard-coded colors. Dark and light themes therefore work without router configuration, and applications remain free to compose navigation inside their own themed layout chrome.

Do not hard-code colors in pages that should follow the theme; use the styling helpers CPUI provides on its widgets.

## See also

- [Guards and redirects](/concepts/guards-and-redirects/) — controlling which titles and pages are reached
- [State](/concepts/state/) — keeping application state, including locale, outside the router
