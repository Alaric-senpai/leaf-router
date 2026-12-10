use leaf_router::{Location, ParamMap, ParamValue, Route as RouteTrait};
use leaf_router_cpui::Link;

#[derive(Debug, Clone, PartialEq, Eq)]
enum TestRoute {
    Home,
    About,
    User(String),
    NotFound,
}

impl RouteTrait for TestRoute {
    fn parse(location: &Location) -> Self {
        match location.segments().as_slice() {
            [] => TestRoute::Home,
            [section] if *section == "about" => TestRoute::About,
            [section, id] if *section == "users" => TestRoute::User((*id).to_owned()),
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
            TestRoute::User(id) => ParamMap::from_pairs(vec![("id", ParamValue::One(id.clone()))]),
            _ => ParamMap::default(),
        }
    }
}

#[test]
fn link_defaults_to_push_navigation() {
    let link = Link::new("About", TestRoute::About);
    assert_eq!(link.label(), "About");
    assert_eq!(link.target(), &TestRoute::About);
    assert!(!link.is_replace());
    assert!(!link.is_keep_state());
    assert!(!link.is_exact());
    assert!(!link.is_new_window());
}

#[test]
fn link_builders_set_navigation_options() {
    let link = Link::new("User", TestRoute::User("42".to_string()))
        .replace()
        .keep_state()
        .exact()
        .new_window();
    assert_eq!(link.label(), "User");
    assert_eq!(link.target(), &TestRoute::User("42".to_string()));
    assert!(link.is_replace());
    assert!(link.is_keep_state());
    assert!(link.is_exact());
    assert!(link.is_new_window());
}
