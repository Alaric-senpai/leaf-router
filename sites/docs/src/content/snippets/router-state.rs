let counter = router.route_state(|| 0u32);
{
    let mut value = counter.borrow_mut();
    *value += 1;
}
assert_eq!(*counter.borrow(), 1);
let sidebar = router.layout_state("sidebar", || false);
assert!(!*sidebar.borrow());
