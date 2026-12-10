// docs:start route-guard
use leaf_router::{GuardDecision, Location};

pub fn guard(_app: &mut crate::AppState, to: &Location) -> GuardDecision {
    if to.path() == "/users/0" {
        GuardDecision::Redirect(Location::default())
    } else {
        GuardDecision::Allow
    }
}
// docs:end route-guard
