//! Per-window router tests: each window owns an independent router,
//! and opening a route in a new window leaves the current window's
//! navigation untouched.

use std::cell::RefCell;
use std::rc::Rc;

use cpui::{App, Context, Offscreen, Theme, Ui};
use leaf_router::{Location, Route as RouteTrait};
use leaf_router_cpui::WindowRouters;

#[derive(Debug, Clone, PartialEq, Eq)]
enum TestRoute {
    Home,
    About,
    NotFound,
}

impl RouteTrait for TestRoute {
    fn parse(location: &Location) -> Self {
        match location.segments().as_slice() {
            [] => TestRoute::Home,
            [section] if *section == "about" => TestRoute::About,
            _ => TestRoute::NotFound,
        }
    }

    fn path(&self) -> String {
        match self {
            TestRoute::Home => "/".to_string(),
            TestRoute::About => "/about".to_string(),
            TestRoute::NotFound => "/404".to_string(),
        }
    }

    fn not_found() -> Self {
        TestRoute::NotFound
    }
}

struct MultiWindowApp {
    routers: Rc<RefCell<WindowRouters<TestRoute>>>,
    open_once: bool,
    seen_path: String,
}

impl App for MultiWindowApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let path = {
            let mut routers = self.routers.borrow_mut();
            if self.open_once {
                self.open_once = false;
                routers.open_in_new_window(ui, TestRoute::About);
            }
            let router = routers.router_for(ui, || TestRoute::Home);
            router.location().path().to_owned()
        };
        self.seen_path = path;
        ui.text(format_args!("route: {}", self.seen_path));
    }
}

#[test]
fn each_window_gets_its_own_router_and_new_window_keeps_current_route() {
    let mut target = Offscreen::new(320.0, 240.0, 1.0).expect("offscreen target");
    let mut ctx = Context::new(Theme::light());
    let routers = Rc::new(RefCell::new(WindowRouters::<TestRoute>::new()));
    let mut app = MultiWindowApp {
        routers: Rc::clone(&routers),
        open_once: true,
        seen_path: String::new(),
    };

    ctx.frame(&mut target, &mut app);

    // The current window kept its own route.
    assert_eq!(app.seen_path, "/");
    let routers = routers.borrow();
    assert_eq!(routers.window_count(), 1);
    // The requested window is queued with its initial route; its
    // router is created when that window draws its first frame.
    assert_eq!(routers.pending_count(), 1);
}
