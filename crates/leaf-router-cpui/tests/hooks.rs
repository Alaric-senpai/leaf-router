use std::cell::RefCell;
use std::rc::Rc;

use leaf_router::{Location, Nav, ParamMap, ParamValue, Route as RouteTrait, Router};
use leaf_router_cpui::{
    use_is_navigating, use_layout_state, use_params, use_pathname, use_route_state, use_router,
    use_search_params, use_selected_layout_segment, use_selected_layout_segments, with_scope,
};

#[derive(Debug, Clone, PartialEq, Eq)]
enum TestRoute {
    Home,
    About,
    User(String),
    NotFound,
}

impl RouteTrait for TestRoute {
    fn parse(location: &Location) -> Self {
        let segments = location.segments();
        match segments.as_slice() {
            [] => Self::Home,
            ["about"] => Self::About,
            ["users", id] => Self::User((*id).to_owned()),
            _ => Self::NotFound,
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

    fn param_map(&self) -> ParamMap {
        match self {
            Self::User(id) => ParamMap::from_pairs([("id", ParamValue::One(id.clone()))]),
            _ => ParamMap::default(),
        }
    }
}

fn nav_rc() -> Rc<RefCell<Nav>> {
    Rc::new(RefCell::new(Nav::new()))
}

#[test]
fn hooks_return_none_outside_a_scope() {
    assert!(use_pathname().is_none());
    assert!(use_params().is_none());
    assert!(use_search_params().is_none());
    assert!(use_selected_layout_segment().is_none());
    assert!(use_selected_layout_segments().is_none());
    assert!(use_is_navigating().is_none());
    assert!(use_router().is_none());
    assert!(use_route_state(|| 1_u32).is_none());
    assert!(use_layout_state("root", || 1_u32).is_none());
}

#[test]
fn hooks_report_the_current_route() {
    let router = Router::<TestRoute>::from_path("/users/42?tab=posts").expect("valid initial path");
    let nav = nav_rc();
    with_scope(&router, nav.clone(), || {
        assert_eq!(use_pathname().as_deref(), Some("/users/42"));
        let params = use_params().expect("params inside a scope");
        assert_eq!(params.get_str("id"), Some("42"));
        let search = use_search_params().expect("search params inside a scope");
        assert_eq!(search.get("tab"), Some("posts"));
        assert_eq!(use_selected_layout_segment().as_deref(), Some("users"));
        assert_eq!(
            use_selected_layout_segments(),
            Some(vec!["users".to_owned(), "42".to_owned()])
        );
        assert_eq!(use_is_navigating(), Some(false));
        let handle = use_router().expect("router handle inside a scope");
        assert_eq!(handle.pathname(), "/users/42");
        assert_eq!(handle.generation(), router.generation());
        assert!(!handle.can_go_back());
        assert!(!handle.can_go_forward());
    });
}

#[test]
fn router_handle_queues_navigation() {
    let router = Router::<TestRoute>::from_path("/").expect("valid initial path");
    let nav = nav_rc();
    let queued = with_scope(&router, nav.clone(), || {
        let handle = use_router().expect("router handle inside a scope");
        handle.push_path("/about").expect("valid path");
        assert_eq!(use_is_navigating(), Some(true));
        nav.borrow().has_pending()
    });
    assert!(queued);
    let mut router = router;
    assert!(router.apply_without_guard(&mut nav.borrow_mut()));
    assert_eq!(router.location().path(), "/about");
}

#[test]
fn route_state_hook_follows_route_lifetime() {
    let mut router = Router::<TestRoute>::from_path("/").expect("valid initial path");
    let nav = nav_rc();
    let (first, second) = with_scope(&router, nav.clone(), || {
        let first = use_route_state(|| 10_u32).expect("route state inside a scope");
        *first.borrow_mut() += 1;
        let second = use_route_state(|| 0_u32).expect("route state inside a scope");
        (first, second)
    });
    assert!(Rc::ptr_eq(first.inner(), second.inner()));
    assert_eq!(*second.borrow(), 11);

    let mut nav_value = Nav::new();
    nav_value.push_path("/about").expect("valid path");
    assert!(router.apply_without_guard(&mut nav_value));
    nav_value.push_path("/").expect("valid path");
    assert!(router.apply_without_guard(&mut nav_value));

    let nav = nav_rc();
    let third = with_scope(&router, nav, || {
        use_route_state(|| 10_u32).expect("route state inside a scope")
    });
    assert!(!Rc::ptr_eq(first.inner(), third.inner()));
    assert_eq!(*third.borrow(), 10);
}

#[test]
fn layout_state_hook_persists_across_routes() {
    let mut router = Router::<TestRoute>::from_path("/").expect("valid initial path");
    let nav = nav_rc();
    let first = with_scope(&router, nav, || {
        let state = use_layout_state("root", || vec!["shell".to_owned()])
            .expect("layout state inside a scope");
        state.borrow_mut().push("content".to_owned());
        state
    });

    let mut nav_value = Nav::new();
    nav_value.push_path("/about").expect("valid path");
    assert!(router.apply_without_guard(&mut nav_value));

    let nav = nav_rc();
    let second = with_scope(&router, nav, || {
        use_layout_state("root", Vec::<String>::new).expect("layout state inside a scope")
    });
    assert!(Rc::ptr_eq(first.inner(), second.inner()));
    assert_eq!(
        *second.borrow(),
        vec!["shell".to_owned(), "content".to_owned()]
    );
}
