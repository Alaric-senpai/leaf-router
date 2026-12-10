impl App for HelloApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let nav = std::rc::Rc::new(Nav::new());
        let route = self.router.route().clone();
        leaf_router_cpui::with_scope(&self.router, nav.clone(), || {
            render(&route, &mut self.state, ui, &nav);
        });
        let HelloApp { state, router } = self;
        let _ = router.apply(&nav, |to| guard(state, to));
    }
}
