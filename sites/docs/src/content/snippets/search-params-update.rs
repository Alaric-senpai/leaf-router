let next = params.set("page", "2").remove("flag");
assert_eq!(next.to_query_string(), "tag=rust&tag=cpui&page=2");
let reparsed = SearchParams::parse(&next.to_query_string());
assert_eq!(reparsed.get("page"), Some("2"));
assert_eq!(params.get("page"), None);
