//! Single boundary between the adapter and CPUI.
//!
//! For APIs added after 0.1.3 we define extension traits with a safe fallback.
//! Rust prefers an inherent method over a trait method with the same name, so
//! newer CPUI versions use their real implementation automatically and 0.1.3
//! uses the fallback. This avoids version sniffing and works for future minors.

/// CPUI UI type, re-exported so generated route code can name it without
/// depending on the app's chosen CPUI version directly.
pub use cpui::Ui;

/// Fallback for `Ui::back_pressed`, added in CPUI 0.1.4.
pub trait BackPressedFallback {
    /// Returns `false` on CPUI versions without the inherent method.
    fn back_pressed(&self) -> bool {
        false
    }
}

impl BackPressedFallback for cpui::Ui<'_> {}

/// Fallback for `Ui::forward_pressed`, added in CPUI 0.1.4.
pub trait ForwardPressedFallback {
    /// Returns `false` on CPUI versions without the inherent method.
    fn forward_pressed(&self) -> bool {
        false
    }
}

impl ForwardPressedFallback for cpui::Ui<'_> {}

/// Fallback for `Ui::scroll_offset`, added in CPUI 0.1.4.
pub trait ScrollOffsetFallback {
    /// Returns `0.0` on CPUI versions without the inherent method.
    fn scroll_offset(&self, _area: &cpui::Response) -> f32 {
        0.0
    }
}

impl ScrollOffsetFallback for cpui::Ui<'_> {}

/// Fallback for `set_scroll_offset`, added in CPUI 0.1.4.
pub trait SetScrollOffsetFallback {
    /// No-op on CPUI versions without the inherent method.
    fn set_scroll_offset(&mut self, _area: &cpui::Response, _offset: impl cpui::Length) {}
}

impl SetScrollOffsetFallback for cpui::Ui<'_> {}

/// Reads the vertical scroll offset of a scroll area, in pixels.
/// Returns 0 on the CPUI versions that provide no scroll offset query.
pub fn scroll_offset(ui: &Ui<'_>, area: &Response) -> f32 {
    // The inherent method wins where present; the trait is needed only
    // on older versions, so the import is unused there by design.
    #[allow(unused_imports)]
    use ScrollOffsetFallback as _;
    ui.scroll_offset(area)
}

/// Requests that a scroll area be scrolled to `offset` pixels. This is
/// a silent no-op on the CPUI versions that provide no scroll control,
/// so a feature built on it must degrade gracefully there.
pub fn restore_scroll(ui: &mut Ui<'_>, area: &Response, offset: f32) {
    #[allow(unused_imports)]
    use SetScrollOffsetFallback as _;
    ui.set_scroll_offset(area, offset);
}

/// CPUI widget types used by the adapter's widgets.
pub use cpui::{Element, Response, Widget};

/// Fallback for `Response::middle_clicked`, added in CPUI 0.1.4.
pub trait MiddleClickedFallback {
    /// Returns `false` on CPUI versions without the inherent method.
    fn middle_clicked(&self) -> bool {
        false
    }
}

impl MiddleClickedFallback for Response {}

/// Outcome of showing a link-styled button.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LinkOutcome {
    /// Whether the button was clicked.
    pub clicked: bool,
    /// Whether the click was modified with the command key or a middle click.
    pub modified: bool,
}

/// Shows a button in link style (or primary style when `active`) and
/// reports whether it was clicked. All CPUI interaction for links is
/// funnelled through this helper so version differences stay in one place.
pub fn show_link_button(ui: &mut Ui<'_>, label: &str, active: bool) -> (LinkOutcome, Response) {
    let element = ui.button(label);
    let element = if active {
        element.primary()
    } else {
        element.link()
    };
    let response = element.response();
    let clicked = response.clicked();
    let modified = clicked && (ui.input().command || response.middle_clicked());
    (LinkOutcome { clicked, modified }, response)
}

/// Sets the window title. Funnelled through this module so the CPUI
/// version boundary stays in one place.
pub fn set_title(ui: &mut Ui<'_>, title: &str) {
    ui.set_title(title);
}

/// Queues back or forward navigation when the corresponding input is
/// reported on CPUI versions that provide it. On older versions this is
/// a no-op and applications bind back and forward to actions instead.
pub fn poll_back_forward(ui: &Ui<'_>, nav: &mut leaf_router::Nav) {
    if ui.back_pressed() {
        nav.back();
    } else if ui.forward_pressed() {
        nav.forward();
    }
}

/// CPUI window identity and options, re-exported for the multi-window
/// support in [`crate::windows`].
pub use cpui::{Options, Window};

/// Returns the window currently being built.
pub fn current_window(ui: &Ui<'_>) -> Window {
    ui.window()
}

/// Opens `window` with the given title after the current frame, or
/// raises it if it is already open. Platforms with a single window
/// ignore the request.
pub fn open_window(ui: &mut Ui<'_>, window: Window, title: &str) {
    ui.open_window(window, Options::new(title.to_owned()));
}
