let messy = Location::parse("a//b/")?;
assert_eq!(messy.path(), "/a/b");
assert!(Location::parse("/../etc").is_err());
