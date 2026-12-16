//! Runnable examples used by the API reference.
//!
//! Each marked region is extracted into the documentation by
//! `cargo xtask docs-snippets`, so every reference example compiles.

use leaf_router::{
    GuardDecision, History, Location, Nav, ParamMap, ParamValue, Route, RouteError, Router,
    SearchParams,
};

fn main() {
    location_examples().expect("location examples");
    search_params_examples();
    param_map_example();
    history_example().expect("history example");
    nav_example().expect("nav example");
    router_example().expect("router example");
}

fn location_examples() -> Result<(), RouteError> {
    // docs:start location-parse
    let location = Location::parse("/users/42?tab=posts#top")?;
    assert_eq!(location.path(), "/users/42");
    assert_eq!(location.search(), "tab=posts");
    assert_eq!(location.hash(), Some("top"));
    assert_eq!(location.search_params().get("tab"), Some("posts"));
    // docs:end location-parse

    // docs:start location-parts
    let built = Location::from_parts("/search".to_owned(), "page=2".to_owned(), None)?;
    assert_eq!(built.to_url_string(), "/search?page=2");
    assert_eq!(built.segments(), vec!["search"]);
    // docs:end location-parts

    // docs:start location-normalize
    let messy = Location::parse("a//b/")?;
    assert_eq!(messy.path(), "/a/b");
    assert!(Location::parse("/../etc").is_err());
    // docs:end location-normalize
    Ok(())
}

fn search_params_examples() {
    // docs:start search-params-read
    let params = SearchParams::parse("tag=rust&tag=cpui&flag");
    assert_eq!(params.get("tag"), Some("rust"));
    assert_eq!(params.get_all("tag"), vec!["rust", "cpui"]);
    assert_eq!(params.get("flag"), Some(""));
    assert!(params.has("tag"));
    assert_eq!(params.len(), 3);
    // docs:end search-params-read

    // docs:start search-params-update
    let next = params.set("page", "2").remove("flag");
    assert_eq!(next.to_query_string(), "tag=rust&tag=cpui&page=2");
    let reparsed = SearchParams::parse(&next.to_query_string());
    assert_eq!(reparsed.get("page"), Some("2"));
    assert_eq!(params.get("page"), None);
    // docs:end search-params-update
}

fn param_map_example() {
    // docs:start param-map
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
    // docs:end param-map
}

fn history_example() -> Result<(), RouteError> {
    // docs:start history-persist
    let mut history = History::new(Location::default(), 100);
    history.push(Location::parse("/about")?);
    history.push(Location::parse("/users/42")?);
    let saved: Vec<String> = history.to_paths();
    assert!(history.back());
    assert_eq!(history.current().path(), "/about");
    let restored = History::from_paths(saved, 100)?;
    assert_eq!(restored.current().path(), "/users/42");
    // docs:end history-persist
    Ok(())
}

fn nav_example() -> Result<(), RouteError> {
    // docs:start nav-queue
    let nav = Nav::new();
    nav.push_path("/about")?;
    nav.push_path("/users/42")?;
    assert!(nav.has_pending());
    // Only the last intent survives; applying drains the queue.
    // docs:end nav-queue
    Ok(())
}

#[derive(Clone, Debug, PartialEq, Eq)]
enum TourRoute {
    Home,
    About,
    User(String),
    NotFound,
}

impl Route for TourRoute {
    fn parse(location: &Location) -> Self {
        match location.path() {
            "/" => Self::Home,
            "/about" => Self::About,
            "/404" => Self::NotFound,
            path => path
                .strip_prefix("/users/")
                .map_or(Self::NotFound, |id| Self::User(id.to_owned())),
        }
    }

    fn path(&self) -> String {
        match self {
            Self::Home => "/".to_owned(),
            Self::About => "/about".to_owned(),
            Self::User(id) => format!("/users/{id}"),
            Self::NotFound => "/404".to_owned(),
        }
    }

    fn not_found() -> Self {
        Self::NotFound
    }
}

fn router_example() -> Result<(), RouteError> {
    // docs:start router-apply
    let mut router = Router::<TourRoute>::from_path("/about")?;
    let nav = Nav::new();
    nav.push_path("/users/42")?;
    let changed = router.apply(&nav, |to| {
        if to.path().starts_with("/admin") {
            GuardDecision::Redirect(Location::default())
        } else {
            GuardDecision::Allow
        }
    });
    assert!(changed);
    assert_eq!(router.route(), &TourRoute::User("42".to_owned()));
    // docs:end router-apply

    // docs:start router-state
    let counter = router.route_state(|| 0u32);
    {
        let mut value = counter.borrow_mut();
        *value += 1;
    }
    assert_eq!(*counter.borrow(), 1);
    let sidebar = router.layout_state("sidebar", || false);
    assert!(!*sidebar.borrow());
    // docs:end router-state
    Ok(())
}
