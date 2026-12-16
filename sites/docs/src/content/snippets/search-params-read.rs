let params = SearchParams::parse("tag=rust&tag=cpui&flag");
assert_eq!(params.get("tag"), Some("rust"));
assert_eq!(params.get_all("tag"), vec!["rust", "cpui"]);
assert_eq!(params.get("flag"), Some(""));
assert!(params.has("tag"));
assert_eq!(params.len(), 3);
