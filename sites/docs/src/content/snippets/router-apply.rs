let mut router = Router::<TourRoute>::from_path("/about")?;
let nav = Nav::new();
nav.push_path("/users/42")?;
let changed = router.apply(&nav, |to| {
    if to.path().starts_with("/admin") {
        GuardDecision::Redirect(Location::default())
    } else {
        GuardDecision::Allow
    }
});
assert!(changed);
assert_eq!(router.route(), &TourRoute::User("42".to_owned()));
