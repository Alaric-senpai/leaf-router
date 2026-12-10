use std::rc::Rc;

use leaf_router::{Location, Nav, ParamMap, Route, Router};

#[derive(Debug, Clone, PartialEq, Eq)]
enum TestRoute {
    Home,
    About,
    User(String),
    NotFound,
}

impl Route for TestRoute {
    fn parse(location: &Location) -> Self {
        let segments = location.segments();
        match segments.as_slice() {
            [] => TestRoute::Home,
            [segment] if *segment == "about" => TestRoute::About,
            [user, id] if *user == "users" => TestRoute::User(id.to_string()),
            _ => TestRoute::NotFound,
        }
    }

    fn path(&self) -> String {
        match self {
            TestRoute::Home => "/".to_string(),
            TestRoute::About => "/about".to_string(),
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
                ParamMap::from_pairs(vec![("id", leaf_router::ParamValue::One(id.clone()))])
            }
            _ => ParamMap::default(),
        }
    }
}

fn router_at(path: &str) -> Router<TestRoute> {
    Router::<TestRoute>::from_path(path).expect("valid test path")
}

fn navigate(router: &mut Router<TestRoute>, nav: &mut Nav) {
    assert!(router.apply_without_guard(nav));
}

#[test]
fn route_state_persists_within_same_route() {
    let router = router_at("/");
    let first = router.route_state(|| 41_u32);
    *first.borrow_mut() += 1;
    let second = router.route_state(|| 0_u32);
    assert!(Rc::ptr_eq(first.inner(), second.inner()));
    assert_eq!(*second.borrow(), 42);
}

#[test]
fn route_state_resets_after_leaving_and_returning() {
    let mut router = router_at("/");
    let mut nav = Nav::new();

    let first = router.route_state(Vec::<String>::new);
    first.borrow_mut().push("home".to_string());

    nav.push_path("/about").expect("valid path");
    navigate(&mut router, &mut nav);
    nav.push_path("/").expect("valid path");
    navigate(&mut router, &mut nav);

    let second = router.route_state(Vec::<String>::new);
    assert!(!Rc::ptr_eq(first.inner(), second.inner()));
    assert!(second.borrow().is_empty());
}

#[test]
fn route_state_resets_when_params_change() {
    let mut router = router_at("/users/1");
    let mut nav = Nav::new();

    let first = router.route_state(|| "one".to_string());
    nav.push_path("/users/2").expect("valid path");
    navigate(&mut router, &mut nav);

    let second = router.route_state(|| "fresh".to_string());
    assert!(!Rc::ptr_eq(first.inner(), second.inner()));
    assert_eq!(second.borrow().as_str(), "fresh");
}

#[test]
fn keep_state_navigation_carries_route_state() {
    let mut router = router_at("/users/1");
    let mut nav = Nav::new();

    let first = router.route_state(|| 7_u32);
    nav.push_path_keep_state("/users/2").expect("valid path");
    navigate(&mut router, &mut nav);

    let second = router.route_state(|| 0_u32);
    assert!(Rc::ptr_eq(first.inner(), second.inner()));
    assert_eq!(*second.borrow(), 7);
}

#[test]
fn refresh_remounts_route_state() {
    let mut router = router_at("/");
    let mut nav = Nav::new();

    let first = router.route_state(|| 3_u32);
    nav.refresh();
    navigate(&mut router, &mut nav);

    let second = router.route_state(|| 9_u32);
    assert!(!Rc::ptr_eq(first.inner(), second.inner()));
    assert_eq!(*second.borrow(), 9);
}

#[test]
fn layout_state_persists_across_route_changes() {
    let mut router = router_at("/");
    let mut nav = Nav::new();

    let first = router.layout_state("root-layout", || vec!["shell".to_string()]);
    nav.push_path("/about").expect("valid path");
    navigate(&mut router, &mut nav);

    let second = router.layout_state("root-layout", Vec::<String>::new);
    assert!(Rc::ptr_eq(first.inner(), second.inner()));
    assert_eq!(second.borrow().as_slice(), ["shell"]);
}

#[test]
fn layout_state_is_scoped_by_key_and_type() {
    let router = router_at("/");
    let text = router.layout_state("shared", || "text".to_string());
    let other_scope = router.layout_state("other", || "other".to_string());
    let number = router.layout_state("shared", || 12_u32);

    assert!(!Rc::ptr_eq(text.inner(), other_scope.inner()));
    assert_eq!(*number.borrow(), 12);
}

#[test]
fn retained_layout_scopes_prune_unmounted_layouts() {
    let router = router_at("/");

    let first = router.layout_state("root-layout", || 5_u32);
    router.retain_layout_scopes(&[]);

    let second = router.layout_state("root-layout", || 6_u32);
    assert!(!Rc::ptr_eq(first.inner(), second.inner()));
    assert_eq!(*second.borrow(), 6);
}
