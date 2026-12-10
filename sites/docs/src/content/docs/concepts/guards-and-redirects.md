---
title: Guards and redirects
description: "Intercept navigation before it commits — allow or redirect any destination, with loop protection."
---

A guard is a single function that runs **before a navigation commits**.
It receives your application state and the destination `Location`, and
answers with one of two decisions:

```rust
pub enum GuardDecision {
    Allow,
    Redirect(Location),
}
```

That is the entire mechanism — and it covers the everyday cases: keeping
signed-out users out of signed-in screens, canonicalizing paths, and
rewriting legacy URLs. This page covers writing a guard, wiring it, and
the exact rules for when it runs.

## Writing a guard

Place `guard.rs` at the **root** of your routes directory:

```rust
use leaf_router::{GuardDecision, Location};

pub fn guard(_app: &mut crate::AppState, to: &Location) -> GuardDecision {
    if to.path() == "/users/0" {
        GuardDecision::Redirect(Location::default())
    } else {
        GuardDecision::Allow
    }
}
```

Returning `Allow` commits the navigation as requested. Returning
`Redirect(location)` substitutes the destination — and the guard is then
consulted again for the new destination, so redirects can chain.

The guard decides from `app` state and the destination. Typical checks:

- **Authentication:** `if !app.signed_in && to.path().starts_with("/settings")`
  redirect to `/login`.
- **Canonical paths:** send `/home` to `/`, `/index.html` to `/`.
- **Feature flags / locked sections:** redirect gated routes elsewhere
  while a condition holds.

The destination is fully inspectable — path, search params, and hash:

```rust
pub fn guard(app: &mut crate::AppState, to: &Location) -> GuardDecision {
    if to.path() == "/settings" && !app.signed_in {
        if let Ok(login) = Location::parse("/login?next=/settings") {
            return GuardDecision::Redirect(login);
        }
    }
    GuardDecision::Allow
}
```

Keep the guard a fast, pure decision: it runs during navigation
application, and anything slow or fallible belongs in your pages instead.

A `guard.rs` below the routes root is a build error — there is exactly one
guard, at the root. Run `cargo leaf check` to catch mistakes early.

## Wiring the guard

The generator exposes a `guard` function with the same signature as yours.
Pass it to `Router::apply` (apps without a guard file use
`apply_without_guard`):

```rust
router.apply(&nav, |to| guard(&mut app_state, to));
```

When your app struct owns both the router and the state, destructure it so
each field is borrowed independently — the closure needs `&mut state` while
`apply` needs `&mut router`:

```rust
let App { state, router } = &mut self;
let _ = router.apply(&nav, |to| guard(state, to));
```

(As elsewhere, `nav` is the frame's shared `Nav` — see
[Navigation](/concepts/navigation/).)

## When the guard runs

- **Push, replace, redirect, back, and forward** targets are guarded.
  Back/forward are checked against their destination entry; a redirect
  there behaves like a push of the final destination.
- **Refresh is not guarded** — it re-renders the current location.
- **The initial route is not guarded** — whatever `Router::from_path`
  or `Router::new` started with stands until the first navigation intent.

## Redirect bounds and loops

Redirects are followed for at most **eight hops**. If the guard keeps
redirecting — including redirecting a destination to itself — the
navigation resolves to the **not-found route** instead of spinning. The
result is always deterministic: one final destination, written to history
once. Intermediate redirect targets never appear in history, so Back never
lands on a URL that only existed mid-redirect.

## Writing redirect targets

`Location::default()` is `"/"`. For anything else, build with
`Location::parse("/login?next=/settings")` (fallible, so handle the
`Err` if your strings are dynamic) or `Location::from_parts(path, query,
hash)`. A redirect target that fails to parse is a programming error in
your guard — construct targets from constants where you can.

## See also

- [Navigation](/concepts/navigation/) — the intents guards intercept.
- [Search params](/concepts/search-params/) — inspecting and building
  destination query strings.
- [File-based routing](/concepts/file-based-routing/) — where `guard.rs`
  is allowed to live.
