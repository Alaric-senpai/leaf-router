use std::alloc::{GlobalAlloc, Layout, System};
use std::cell::RefCell;
use std::rc::Rc;
use std::sync::atomic::{AtomicUsize, Ordering};

use cpui::{App, Context, Offscreen, Theme, Ui};
use leaf_router::{Location, Nav, ParamMap, ParamValue, Route as RouteTrait, Router};
use leaf_router_cpui::with_scope;

static ALLOCS: AtomicUsize = AtomicUsize::new(0);

struct CountingAlloc;

unsafe impl GlobalAlloc for CountingAlloc {
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOCS.fetch_add(1, Ordering::Relaxed);
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        unsafe { System.dealloc(ptr, layout) }
    }
}

#[global_allocator]
static GLOBAL: CountingAlloc = CountingAlloc;

#[derive(Debug, Clone, PartialEq, Eq)]
enum TestRoute {
    Home,
    NotFound,
}

impl RouteTrait for TestRoute {
    fn parse(loc: &Location) -> Self {
        if loc.segments().is_empty() {
            TestRoute::Home
        } else {
            TestRoute::NotFound
        }
    }

    fn path(&self) -> String {
        match self {
            TestRoute::Home => "/".to_string(),
            TestRoute::NotFound => "/404".to_string(),
        }
    }

    fn not_found() -> Self {
        TestRoute::NotFound
    }

    fn param_map(&self) -> ParamMap {
        ParamMap::from_pairs(Vec::<(String, ParamValue)>::new())
    }
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum Mode {
    Empty,
    Text,
    ScopedText,
}

struct TestApp {
    router: Router<TestRoute>,
    nav: Rc<RefCell<Nav>>,
    mode: Mode,
}

impl App for TestApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        match self.mode {
            Mode::Empty => {}
            Mode::Text => {
                let _ = ui.text("Leaf Router");
            }
            Mode::ScopedText => {
                let nav = self.nav.clone();
                with_scope(&self.router, nav, || {
                    let _ = ui.text("Leaf Router");
                });
            }
        }
    }
}

struct Measurement {
    allocs: usize,
    repaint: bool,
    drawn: bool,
    generation_before: u64,
    generation_after: u64,
}

fn measure(mode: Mode) -> Measurement {
    let mut ctx = Context::new(Theme::light());
    let mut target = Offscreen::new(800.0, 600.0, 1.0).expect("offscreen");
    let mut app = TestApp {
        router: Router::<TestRoute>::from_path("/").expect("router"),
        nav: Rc::new(RefCell::new(Nav::new())),
        mode,
    };
    // Warm-up frames fill the renderer's internal caches, so the measured
    // frames below reflect steady-state behaviour only.
    for _ in 0..5 {
        let _ = ctx.frame(&mut target, &mut app);
    }
    let generation_before = app.router.generation();
    ALLOCS.store(0, Ordering::Relaxed);
    let mut last_repaint = false;
    let mut last_drawn = false;
    for _ in 0..10 {
        let out = ctx.frame(&mut target, &mut app);
        last_repaint = out.repaint;
        last_drawn = out.drawn;
    }
    Measurement {
        allocs: ALLOCS.load(Ordering::Relaxed),
        repaint: last_repaint,
        drawn: last_drawn,
        generation_before,
        generation_after: app.router.generation(),
    }
}

#[test]
fn steady_frames_allocate_nothing_and_request_no_repaint() {
    // The counting allocator is installed for this test binary only. It
    // delegates every allocation to the system allocator and records how
    // many allocations happen.
    //
    // A scoped render reuses its snapshot while the route is unchanged (see
    // the hook scope implementation), and the navigation queue is stored in
    // application state, so steady frames through a scope allocate nothing
    // either. Measured with these variants: empty and text frames allocated
    // nothing before the snapshot cache existed, while scoped frames
    // allocated for the rebuilt snapshot on every frame.
    let empty = measure(Mode::Empty);
    let text = measure(Mode::Text);
    let scoped = measure(Mode::ScopedText);

    assert_eq!(empty.allocs, 0, "empty steady frames must not allocate");
    assert_eq!(text.allocs, 0, "text steady frames must not allocate");
    assert_eq!(scoped.allocs, 0, "scoped steady frames must not allocate");

    assert!(text.drawn, "steady frames are drawn offscreen");
    assert!(scoped.drawn, "scoped steady frames are drawn offscreen");
    assert!(!empty.repaint, "idle frames must not request a repaint");
    assert!(!text.repaint, "idle frames must not request a repaint");
    assert!(!scoped.repaint, "idle frames must not request a repaint");

    assert_eq!(empty.generation_before, empty.generation_after);
    assert_eq!(text.generation_before, text.generation_after);
    assert_eq!(scoped.generation_before, scoped.generation_after);
}
