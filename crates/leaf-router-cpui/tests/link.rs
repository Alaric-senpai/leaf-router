use std::rc::Rc;

use cpui::{App, Context, Offscreen, Theme, Ui};
use leaf_router::{Location, Nav, ParamMap, ParamValue, Route as RouteTrait, Router};
use leaf_router_cpui::{Link, with_scope};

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

/// Application wired the way the examples wire theirs: one shared
/// navigation queue for the frame, the page rendered with that queue,
/// then the queue applied. Clicking the link must queue through the
/// same shared queue while the page is being drawn.
struct ClickApp {
    router: Router<TestRoute>,
}

impl App for ClickApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let nav = Rc::new(Nav::new());
        let route = self.router.route().clone();
        with_scope(&self.router, nav.clone(), || {
            if route == TestRoute::Home {
                let _ = ui.add(Link::new("About", TestRoute::About));
            }
        });
        let _ = self.router.apply_without_guard(&nav);
    }
}

#[test]
fn clicking_a_link_navigates_with_the_example_wiring() {
    let mut target = Offscreen::new(320.0, 240.0, 1.0).expect("offscreen target");
    let mut ctx = Context::new(Theme::light());
    let mut app = ClickApp {
        router: Router::<TestRoute>::from_path("/").expect("initial path"),
    };

    // First frame builds the interface so the link has a position.
    ctx.frame(&mut target, &mut app);
    let (_, node) = ctx
        .accessibility()
        .nodes
        .into_iter()
        .find(|(_, node)| node.label() == Some("About"))
        .expect("link is in the accessibility tree");
    let bounds = node.bounds().expect("link has bounds");
    let at = (
        ((bounds.x0 + bounds.x1) / 2.0) as f32,
        ((bounds.y0 + bounds.y1) / 2.0) as f32,
    );

    // Press and release take one frame each.
    ctx.input.pointer = Some(at);
    ctx.input.pressed = true;
    ctx.input.down = true;
    ctx.frame(&mut target, &mut app);
    ctx.input.released = true;
    ctx.input.down = false;
    ctx.frame(&mut target, &mut app);

    assert_eq!(app.router.location().path(), "/about");
}
