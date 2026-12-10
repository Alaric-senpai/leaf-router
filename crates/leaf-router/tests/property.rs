//! Property tests for the core routing types.
//!
//! These tests exercise the public parsers with arbitrary inputs:
//! parsing must never panic, and values that parse must round-trip
//! through their serialized form.

use leaf_router::{History, Location, SearchParams};
use proptest::prelude::*;

/// Characters allowed inside a generated path segment. The set avoids
/// the structural characters (`/`, `%`, `?`, `#`) so generated paths are
/// valid, while covering spaces, query-like punctuation, and multi-byte
/// Unicode.
const SEGMENT_CHARS: &[char] = &[
    'a', 'b', 'Z', '0', '-', '_', '~', ' ', '+', '&', '=', ':', '@', ',', ';', 'é', '😀',
];

fn segment() -> impl Strategy<Value = String> {
    proptest::collection::vec(proptest::sample::select(SEGMENT_CHARS.to_vec()), 1..=8)
        .prop_map(|chars| chars.into_iter().collect::<String>())
        .prop_filter("segment is not a dot segment", |s| s != "." && s != "..")
}

fn search_component() -> impl Strategy<Value = String> {
    proptest::collection::vec(proptest::sample::select(SEGMENT_CHARS.to_vec()), 0..=8)
        .prop_map(|chars| chars.into_iter().collect::<String>())
}

proptest! {
    /// `Location::parse` accepts arbitrary strings without panicking,
    /// and every accepted location has an absolute path.
    #[test]
    fn location_parse_never_panics(input: String) {
        if let Ok(location) = Location::parse(&input) {
            prop_assert!(location.path().starts_with('/'));
        }
    }

    /// A valid path parses, serializes, and parses back to the same
    /// location.
    #[test]
    fn location_round_trips(segments in proptest::collection::vec(segment(), 0..=6)) {
        let path = if segments.is_empty() {
            "/".to_string()
        } else {
            format!("/{}", segments.join("/"))
        };
        let location = Location::parse(&path).expect("generated path is valid");
        let reparsed = Location::parse(&location.to_url_string())
            .expect("serialized location re-parses");
        prop_assert_eq!(location, reparsed);
    }

    /// Search parameters serialize and parse back to the same entries.
    #[test]
    fn search_params_round_trip(
        pairs in proptest::collection::vec(
            (search_component(), search_component()),
            0..=6,
        )
    ) {
        let params = pairs.into_iter().fold(SearchParams::parse(""), |acc, (k, v)| {
            acc.set(&k, &v)
        });
        let reparsed = SearchParams::parse(&params.to_query_string());
        let original: Vec<(String, String)> = params
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        let round_tripped: Vec<(String, String)> = reparsed
            .iter()
            .map(|(k, v)| (k.to_string(), v.to_string()))
            .collect();
        prop_assert_eq!(original.len(), round_tripped.len());
        for (a, b) in original.iter().zip(round_tripped.iter()) {
            prop_assert_eq!(a, b);
        }
    }

    /// Arbitrary query strings parse without panicking.
    #[test]
    fn search_params_parse_never_panics(input: String) {
        let params = SearchParams::parse(&input);
        let _ = params.to_query_string();
    }

    /// History respects its capacity and serializes every retained
    /// entry.
    #[test]
    fn history_respects_capacity(paths in proptest::collection::vec(segment(), 1..=8)) {
        let locations: Vec<Location> = paths
            .iter()
            .map(|p| Location::parse(&format!("/{p}")).expect("generated path is valid"))
            .collect();
        let mut history = History::with_capacity(locations[0].clone(), 3);
        for location in &locations[1..] {
            history.push(location.clone());
            prop_assert!(history.len() <= 3);
        }
        prop_assert_eq!(history.to_paths().len(), history.len());
        prop_assert_eq!(history.current(), locations.last().expect("non-empty"));
    }
}
