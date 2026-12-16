let map = ParamMap::from_pairs([
    ("id", ParamValue::One("42".to_owned())),
    (
        "rest",
        ParamValue::Many(vec!["guide".to_owned(), "intro".to_owned()]),
    ),
]);
assert_eq!(map.get_str("id"), Some("42"));
assert_eq!(map.get_all("rest").len(), 2);
assert_eq!(map.get("id").and_then(ParamValue::first), Some("42"));
