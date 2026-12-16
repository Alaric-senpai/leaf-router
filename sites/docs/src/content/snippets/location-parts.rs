let built = Location::from_parts("/search".to_owned(), "page=2".to_owned(), None)?;
assert_eq!(built.to_url_string(), "/search?page=2");
assert_eq!(built.segments(), vec!["search"]);
