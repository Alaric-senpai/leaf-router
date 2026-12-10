// docs:start route-guard
use leaf_router::{GuardDecision, Location};

pub fn guard(app: &mut crate::AppState, to: &Location) -> GuardDecision {
    if to.path() == "/users/0" {
        return GuardDecision::Redirect(Location::default());
    }
    let protected =
        to.path() == "/settings" || to.path().starts_with("/settings/");
    if protected && !app.signed_in {
        if let Ok(login) = Location::parse(&format!("/login?next={}", to.path())) {
            return GuardDecision::Redirect(login);
        }
    }
    GuardDecision::Allow
}
// docs:end route-guard
