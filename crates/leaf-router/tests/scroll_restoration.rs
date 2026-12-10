use leaf_router::{History, Location, Nav, ParamMap, Route, Router};

#[derive(Clone, Debug, Eq, PartialEq)]
enum TestRoute {
    Home,
    User(String),
    NotFound,
}

impl Route for TestRoute {
    fn parse(location: &Location) -> Self {
        let segments = location.segments();
        match segments.as_slice() {
            [] => TestRoute::Home,
            ["users", id] => TestRoute::User((*id).to_string()),
            _ => TestRoute::NotFound,
        }
    }

    fn path(&self) -> String {
        match self {
            TestRoute::Home => "/".to_string(),
            TestRoute::User(id) => format!("/users/{id}"),
            TestRoute::NotFound => "/404".to_string(),
        }
    }

    fn not_found() -> Self {
        TestRoute::NotFound
    }

    fn param_map(&self) -> ParamMap {
        match self {
            TestRoute::User(id) => {
                ParamMap::from_pairs([("id", leaf_router::ParamValue::One(id.clone()))])
            }
            _ => ParamMap::default(),
        }
    }
}

fn loc(path: &str) -> Location {
    Location::parse(path).expect("valid location")
}

#[test]
fn scroll_offset_is_stored_per_history_entry() {
    let mut history = History::with_capacity(loc("/"), 100);
    assert_eq!(history.scroll_offset(), 0.0);

    history.set_current_scroll_offset(120.0);
    assert_eq!(history.scroll_offset(), 120.0);

    history.push(loc("/users/7"));
    assert_eq!(
        history.scroll_offset(),
        0.0,
        "a pushed entry starts at the top"
    );

    history.set_current_scroll_offset(42.5);
    assert!(history.back());
    assert_eq!(
        history.scroll_offset(),
        120.0,
        "going back restores the first offset"
    );

    assert!(history.forward());
    assert_eq!(
        history.scroll_offset(),
        42.5,
        "going forward restores the second offset"
    );
    assert_eq!(
        history.scroll_offsets().len(),
        history.len(),
        "offsets stay aligned with entries"
    );
}

#[test]
fn pushing_truncates_forward_scroll_offsets() {
    let mut history = History::with_capacity(loc("/"), 100);
    history.set_current_scroll_offset(10.0);
    history.push(loc("/users/1"));
    history.set_current_scroll_offset(20.0);
    assert!(history.back());

    history.push(loc("/users/2"));
    assert_eq!(history.scroll_offsets(), &[10.0, 0.0]);
    assert!(!history.forward());
}

#[test]
fn replace_resets_the_current_scroll_offset() {
    let mut history = History::with_capacity(loc("/"), 100);
    history.set_current_scroll_offset(80.0);
    history.replace(loc("/users/3"));
    assert_eq!(history.scroll_offset(), 0.0);
}

#[test]
fn restored_history_starts_with_zero_offsets() {
    let history = History::from_paths(vec!["/".to_string(), "/users/9".to_string()], 100)
        .expect("valid paths");
    assert_eq!(history.scroll_offsets(), &[0.0, 0.0]);
}

#[test]
fn router_tracks_and_restores_scroll_across_navigation() {
    let mut router = Router::<TestRoute>::from_path("/").expect("valid path");
    router.set_current_scroll_offset(64.0);
    assert_eq!(router.current_scroll_offset(), 64.0);

    let mut nav = Nav::new();
    nav.push_path("/users/5").expect("valid path");
    assert!(router.apply_without_guard(&mut nav));
    assert_eq!(router.current_scroll_offset(), 0.0);

    router.set_current_scroll_offset(12.0);

    let mut nav = Nav::new();
    nav.back();
    assert!(router.apply_without_guard(&mut nav));
    assert_eq!(router.current_scroll_offset(), 64.0);

    let mut nav = Nav::new();
    nav.refresh();
    assert!(router.apply_without_guard(&mut nav));
    assert_eq!(
        router.current_scroll_offset(),
        64.0,
        "refresh keeps the stored offset"
    );
}
