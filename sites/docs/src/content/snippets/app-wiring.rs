impl App for HelloApp {
    fn ui(&mut self, ui: &mut Ui<'_>) {
        let nav = std::rc::Rc::new(Nav::new());
        let route = self.router.route().clone();
        self.state.scroll_offset = self.router.current_scroll_offset();
        leaf_router_cpui::with_scope(&self.router, nav.clone(), || {
            render(&route, &mut self.state, ui, &nav);
        });
        // Keep only the layout scopes this frame actually mounted.
        self.router
            .retain_layout_scopes(&["shell".to_string(), "settings".to_string()]);
        let scroll = self.state.scroll_offset;
        let HelloApp { state, router } = self;
        let _ = router.apply(&nav, |to| guard(state, to));
        router.set_current_scroll_offset(scroll);
    }
}
