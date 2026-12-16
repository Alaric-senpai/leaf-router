let mut history = History::new(Location::default(), 100);
history.push(Location::parse("/about")?);
history.push(Location::parse("/users/42")?);
let saved: Vec<String> = history.to_paths();
assert!(history.back());
assert_eq!(history.current().path(), "/about");
let restored = History::from_paths(saved, 100)?;
assert_eq!(restored.current().path(), "/users/42");
