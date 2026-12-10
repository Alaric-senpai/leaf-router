//! The `Link` widget: a themed button that navigates to a route.

use leaf_router::Route;

use crate::compat::{Response, Ui, Widget};

/// A clickable link to a typed route.
///
/// Place it with `ui.add(Link::new("About", Route::About))`. Activating
/// the link queues a push navigation in the current scope's navigation
/// queue; see [`crate::with_scope`]. Links rendered outside a scope
/// display normally and queue nothing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Link<R: Route> {
    label: String,
    target: R,
    replace: bool,
    keep_state: bool,
    exact: bool,
}

impl<R: Route> Link<R> {
    /// Creates a link with `label` that navigates to `target` on click.
    pub fn new(label: impl Into<String>, target: R) -> Self {
        Self {
            label: label.into(),
            target,
            replace: false,
            keep_state: false,
            exact: false,
        }
    }

    /// Replaces the current history entry instead of pushing a new one.
    pub fn replace(mut self) -> Self {
        self.replace = true;
        self
    }

    /// Carries route state across this navigation instead of resetting it
    /// when the destination differs from the current route.
    pub fn keep_state(mut self) -> Self {
        self.keep_state = true;
        self
    }

    /// Marks the link active only when the current path matches the
    /// target path exactly. By default a link is also active for paths
    /// below its target; the root link is active only at the root.
    pub fn exact(mut self) -> Self {
        self.exact = true;
        self
    }

    /// Returns the link label.
    pub fn label(&self) -> &str {
        &self.label
    }

    /// Returns the navigation target.
    pub fn target(&self) -> &R {
        &self.target
    }

    /// Returns whether activation replaces the current history entry.
    pub fn is_replace(&self) -> bool {
        self.replace
    }

    /// Returns whether activation carries route state across navigation.
    pub fn is_keep_state(&self) -> bool {
        self.keep_state
    }

    /// Returns whether active matching requires an exact path match.
    pub fn is_exact(&self) -> bool {
        self.exact
    }
}

fn compute_active(pathname: &str, target_path: &str, exact: bool) -> bool {
    if exact || target_path == "/" {
        return pathname == target_path;
    }
    pathname == target_path
        || pathname
            .strip_prefix(target_path)
            .is_some_and(|rest| rest.starts_with('/'))
}

impl<R: Route> Widget for Link<R> {
    fn show(self, ui: &mut Ui<'_>) -> Response {
        let target_path = self.target.path();
        let active = crate::hooks::with_current(|data| {
            compute_active(data.pathname(), &target_path, self.exact)
        })
        .unwrap_or(false);
        let (outcome, response) = crate::compat::show_link_button(ui, &self.label, active);
        if outcome.clicked {
            // Modified clicks (command key or middle click) navigate in
            // the current window, like a plain click.
            if let Some(nav) = crate::hooks::current_nav() {
                let mut nav = nav.borrow_mut();
                match (self.replace, self.keep_state) {
                    (true, true) => {
                        let _ = nav.replace_path_keep_state(&target_path);
                    }
                    (true, false) => {
                        let _ = nav.replace_path(&target_path);
                    }
                    (false, true) => nav.push_keep_state(&self.target),
                    (false, false) => nav.push(&self.target),
                }
            }
        }
        response
    }
}
