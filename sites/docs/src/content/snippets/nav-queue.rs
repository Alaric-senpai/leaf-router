let nav = Nav::new();
nav.push_path("/about")?;
nav.push_path("/users/42")?;
assert!(nav.has_pending());
// Only the last intent survives; applying drains the queue.
