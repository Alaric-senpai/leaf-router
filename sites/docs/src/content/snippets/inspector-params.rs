ui.separator();
section_label(ui, "Params");
match leaf_router_cpui::use_params() {
    Some(params) if !params.is_empty() => {
        for (key, value) in params.iter() {
            let text = match value {
                leaf_router::ParamValue::One(v) => v.clone(),
                leaf_router::ParamValue::Many(v) => v.join(", "),
            };
            stat_row(ui, key, &text);
        }
    }
    _ => stat_row(ui, "none", "—"),
}

ui.separator();
section_label(ui, "Search params");
match leaf_router_cpui::use_search_params() {
    Some(params) if !params.is_empty() => {
        for (key, value) in params.iter() {
            stat_row(ui, key, value);
        }
    }
    _ => stat_row(ui, "none", "—"),
}
