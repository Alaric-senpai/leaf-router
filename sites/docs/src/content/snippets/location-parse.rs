let location = Location::parse("/users/42?tab=posts#top")?;
assert_eq!(location.path(), "/users/42");
assert_eq!(location.search(), "tab=posts");
assert_eq!(location.hash(), Some("top"));
assert_eq!(location.search_params().get("tab"), Some("posts"));
