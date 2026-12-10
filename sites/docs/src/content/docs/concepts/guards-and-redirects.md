---
title: Guards and redirects
description: "Optional navigation guards and loop protection."
---
An optional root `guard.rs` can allow or redirect any navigation before it is committed to history. Guards receive your application state and the destination location, which makes them a natural place for authentication checks and canonical-path enforcement.

## Writing a guard

Place `guard.rs` at the root of your routes directory:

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

Returning `GuardDecision::Allow` commits the navigation as requested. Returning `GuardDecision::Redirect(location)` substitutes the destination; the guard is then consulted again for the new destination.

A `guard.rs` below the routes root is a build error: there is exactly one guard, at the root.

## Wiring the guard

The generated code exposes a `guard` function with the same signature. Pass it to `Router::apply`:

```rust
router.apply(&mut nav, |to| guard(&mut app_state, to));
```

When the application borrows the router and the state at the same time, destructure the application struct so each field is borrowed independently:

```rust
let App { state, router } = &mut self;
router.apply(&mut nav, |to| guard(state, to));
```

## Redirect bounds

Redirects are followed for at most eight hops. A guard that redirects in a loop, or redirects a destination to itself, resolves to the not-found route. Navigation always terminates with a deterministic result, and history is updated only once, with the final destination.

The guard runs for push, replace, redirect, back, and forward targets. A refresh re-renders the current location without consulting the guard.

## See also

- [Navigation](/concepts/navigation/) — queuing navigations with `Nav`
- [Search params](/concepts/search-params/) — inspecting the destination before allowing it
