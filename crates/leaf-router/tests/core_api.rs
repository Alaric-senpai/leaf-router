//! Core API tests: Location, SearchParams, History, Nav, Router.

use leaf_router::{
    GuardDecision, History, Location, Nav, ParamMap, ParamValue, Route, Router, SearchParams,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum TestRoute {
    Home,
    User(String),
    Docs(Vec<String>),
    NotFound,
}

impl Route for TestRoute {
    fn parse(loc: &Location) -> Self {
        let segs: Vec<&str> = loc
            .path()
            .trim_matches('/')
            .split('/')
            .filter(|s| !s.is_empty())
            .collect();
        match segs.as_slice() {
            [] => TestRoute::Home,
            ["users", id] => TestRoute::User(id.to_string()),
            ["docs", rest @ ..] if !rest.is_empty() => {
                TestRoute::Docs(rest.iter().map(|s| s.to_string()).collect())
            }
            _ => TestRoute::NotFound,
        }
    }

    fn path(&self) -> String {
        match self {
            TestRoute::Home => "/".into(),
            TestRoute::User(id) => format!("/users/{id}"),
            TestRoute::Docs(rest) => format!("/docs/{}", rest.join("/")),
            TestRoute::NotFound => "/404".into(),
        }
    }

    fn not_found() -> Self {
        TestRoute::NotFound
    }

    fn param_map(&self) -> ParamMap {
        match self {
            TestRoute::User(id) => ParamMap::from_pairs([("id", ParamValue::One(id.clone()))]),
            TestRoute::Docs(rest) => {
                ParamMap::from_pairs([("rest", ParamValue::Many(rest.clone()))])
            }
            _ => ParamMap::default(),
        }
    }
}

#[test]
fn location_parses_path_query_and_hash() {
    let loc = Location::parse("/users/42?tab=a&tab=b#top").unwrap();
    assert_eq!(loc.path(), "/users/42");
    assert_eq!(loc.search_params().get_all("tab"), vec!["a", "b"]);
    assert_eq!(loc.hash(), Some("top"));
    assert_eq!(loc.to_url_string(), "/users/42?tab=a&tab=b#top");
}

#[test]
fn location_normalizes_slashes_and_rejects_dotdot() {
    assert_eq!(Location::parse("a//b/").unwrap().path(), "/a/b");
    assert_eq!(Location::parse("").unwrap().path(), "/");
    assert!(Location::parse("/../etc").is_err());
    assert!(Location::parse("/%2e%2e/etc").is_err());
    assert!(Location::parse("/a/./b").is_err());
}

#[test]
fn location_percent_decodes_segments_strictly() {
    assert_eq!(Location::parse("/caf%C3%A9").unwrap().path(), "/café");
    assert!(Location::parse("/bad%FF").is_err());
    assert!(
        Location::parse("/a%2Fb").is_err(),
        "encoded slash must not split segments"
    );
    assert!(Location::parse("/bad%2").is_err());
}

#[test]
fn search_params_repeated_keys_and_immut_updates() {
    let sp = SearchParams::parse("a=1&a=2&flag&empty=");
    assert_eq!(sp.get("a"), Some("1"));
    assert_eq!(sp.get_all("a"), vec!["1", "2"]);
    assert_eq!(sp.get("flag"), Some(""));
    assert!(sp.has("empty"));
    let sp2 = sp.set("a", "9");
    assert_eq!(sp.get("a"), Some("1"), "set returns a new value");
    assert_eq!(sp2.get_all("a"), vec!["9"]);
    let sp3 = sp.remove("a");
    assert!(!sp3.has("a"));
    assert_eq!(sp3.len(), 2);
}

#[test]
fn search_params_query_decoding_roundtrips() {
    let sp = SearchParams::parse("q=a+b%26c");
    assert_eq!(sp.get("q"), Some("a b&c"));
    let encoded = sp.to_query_string();
    let sp2 = SearchParams::parse(&encoded);
    assert_eq!(sp2.get("q"), Some("a b&c"));
}

#[test]
fn history_push_back_forward_truncates_and_caps() {
    let mut h = History::with_capacity(Location::parse("/").unwrap(), 3);
    h.push(Location::parse("/a").unwrap());
    h.push(Location::parse("/b").unwrap());
    assert!(h.can_go_back());
    assert!(h.back());
    assert_eq!(h.current().path(), "/a");
    assert!(h.can_go_forward());
    h.push(Location::parse("/c").unwrap());
    assert!(!h.can_go_forward(), "push truncates forward entries");
    h.push(Location::parse("/d").unwrap());
    h.push(Location::parse("/e").unwrap());
    assert_eq!(h.len(), 3, "cap drops oldest entries");
    assert_eq!(h.current().path(), "/e");
}

#[test]
fn history_paths_roundtrip() {
    let mut h = History::new(Location::parse("/?x=1").unwrap(), 100);
    h.push(Location::parse("/a?y=2#h").unwrap());
    let paths = h.to_paths();
    let h2 = History::from_paths(paths, 100).unwrap();
    assert_eq!(h2.to_paths(), h.to_paths());
    assert!(h2.can_go_back());
}

#[test]
fn router_applies_nav_last_intent_wins_and_ignores_same_path() {
    let mut router = Router::<TestRoute>::from_path("/").unwrap();
    let gen0 = router.generation();
    let mut nav = Nav::new();
    nav.push_path("/users/7").unwrap();
    nav.push_path("/users/8").unwrap();
    assert!(router.apply_without_guard(&mut nav));
    assert_eq!(router.route(), &TestRoute::User("8".into()));
    assert_eq!(router.generation(), gen0 + 1);
    // Second apply of drained nav is a no-op (idempotent double-ui-run).
    assert!(!router.apply_without_guard(&mut nav));
    // Pushing current path ignored.
    nav.push_path("/users/8").unwrap();
    assert!(!router.apply_without_guard(&mut nav));
    assert_eq!(router.generation(), gen0 + 1);
}

#[test]
fn router_back_forward_and_search() {
    let mut router = Router::<TestRoute>::from_path("/?q=hi").unwrap();
    let mut nav = Nav::new();
    nav.push(&TestRoute::User("3".into()));
    assert!(router.apply_without_guard(&mut nav));
    nav.back();
    assert!(router.apply_without_guard(&mut nav));
    assert_eq!(router.route(), &TestRoute::Home);
    assert_eq!(router.location().search_params().get("q"), Some("hi"));
    nav.forward();
    assert!(router.apply_without_guard(&mut nav));
    assert_eq!(router.route(), &TestRoute::User("3".into()));
}

#[test]
fn router_guard_redirects_and_loop_falls_to_not_found() {
    let mut router = Router::<TestRoute>::from_path("/").unwrap();
    let mut nav = Nav::new();
    nav.push_path("/users/1").unwrap();
    let changed = router.apply(&mut nav, |to| {
        if to.path() == "/users/1" {
            GuardDecision::Redirect(Location::parse("/users/2").unwrap())
        } else {
            GuardDecision::Allow
        }
    });
    assert!(changed);
    assert_eq!(router.route(), &TestRoute::User("2".into()));

    nav.push_path("/users/9").unwrap();
    let changed = router.apply(&mut nav, |to| {
        GuardDecision::Redirect(Location::parse(to.path()).unwrap())
    });
    assert!(changed);
    assert_eq!(router.route(), &TestRoute::NotFound);
}

#[test]
fn router_from_path_is_untrusted_and_never_panics() {
    assert!(Router::<TestRoute>::from_path("/%FF").is_err());
    assert!(Router::<TestRoute>::from_path(&"a".repeat(5000)).is_err());
    let r = Router::<TestRoute>::from_path("/nope").unwrap();
    assert_eq!(r.route(), &TestRoute::NotFound);
}

#[test]
fn nav_open_new_window_intent_is_taken_separately_from_navigation() {
    let mut nav = Nav::new();
    nav.open_new_window_path("/users/7?tab=a").unwrap();
    assert!(nav.has_pending());
    let location = nav
        .take_new_window_location()
        .expect("new-window intent queued");
    assert_eq!(location.path(), "/users/7");
    assert_eq!(location.search_params().get("tab"), Some("a"));
    assert!(!nav.has_pending());

    // Only the new-window intent is taken; a queued navigation is left
    // untouched for `Router::apply`.
    nav.push_path("/about").unwrap();
    assert_eq!(nav.take_new_window_location(), None);
    assert!(nav.has_pending());
    nav.clear();
    assert!(!nav.has_pending());
}
