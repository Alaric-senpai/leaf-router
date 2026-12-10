//! Code generation: turn a [`RouteTree`](crate::scanner::RouteTree) into
//! the `leaf_routes.rs` file included by the consuming app.

use crate::error::BuildError;
use crate::scanner::{RouteInfo, RouteTree, Segment};
use std::collections::HashSet;
use std::path::Path;

const KEYWORDS: &[&str] = &[
    "as", "break", "const", "continue", "crate", "else", "enum", "extern", "false", "fn", "for",
    "if", "impl", "in", "let", "loop", "match", "mod", "move", "mut", "pub", "ref", "return",
    "self", "Self", "static", "struct", "super", "trait", "true", "type", "unsafe", "use", "where",
    "while", "async", "await", "dyn", "abstract", "become", "box", "do", "final", "macro",
    "override", "priv", "typeof", "unsized", "virtual", "yield", "try",
];

/// Make a valid Rust identifier, raw-escaping keywords.
pub fn ident(name: &str) -> String {
    if KEYWORDS.contains(&name) {
        format!("r#{name}")
    } else {
        name.to_string()
    }
}

/// PascalCase chunk(s) of a segment name.
fn pascal(name: &str) -> String {
    let mut out = String::new();
    for chunk in name.split(|c: char| !c.is_ascii_alphanumeric()) {
        if chunk.is_empty() {
            continue;
        }
        let mut chars = chunk.chars();
        if let Some(first) = chars.next() {
            out.push(first.to_ascii_uppercase());
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        out.push_str("Segment");
    }
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, 'N');
    }
    out
}

/// Enum variant name for a route pattern. Root is `Home`.
pub fn variant_name(segments: &[Segment]) -> String {
    if segments.is_empty() {
        return "Home".to_string();
    }
    let mut out = String::new();
    for seg in segments {
        match seg {
            Segment::Static(s) => out.push_str(&pascal(s)),
            Segment::Dynamic(p) | Segment::CatchAll(p) | Segment::OptionalCatchAll(p) => {
                out.push_str(&pascal(p))
            }
        }
    }
    out
}

/// snake_case module name from a variant name.
fn snake(variant: &str) -> String {
    let mut out = String::new();
    for (i, c) in variant.chars().enumerate() {
        if c.is_ascii_uppercase() && i > 0 {
            out.push('_');
        }
        out.push(c.to_ascii_lowercase());
    }
    if out.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        out.insert(0, '_');
    }
    out
}

/// kebab-case key for `ui.key`.
fn kebab(segments: &[Segment]) -> String {
    if segments.is_empty() {
        return "home".to_string();
    }
    segments
        .iter()
        .map(|s| match s {
            Segment::Static(v) => v.to_lowercase(),
            Segment::Dynamic(p) | Segment::CatchAll(p) | Segment::OptionalCatchAll(p) => {
                p.to_lowercase()
            }
        })
        .collect::<Vec<_>>()
        .join("-")
}

fn abs_forward(path: &Path) -> String {
    path.to_string_lossy().replace('\\', "/")
}

fn params_struct_fields(segments: &[Segment]) -> String {
    let mut out = String::from("pub _marker: std::marker::PhantomData<&'a ()>,\n");
    for seg in segments {
        match seg {
            Segment::Static(_) => {}
            Segment::Dynamic(p) => out.push_str(&format!("pub {}: &'a str,\n", ident(p))),
            Segment::CatchAll(p) | Segment::OptionalCatchAll(p) => {
                out.push_str(&format!("pub {}: &'a [&'a str],\n", ident(p)))
            }
        }
    }
    out
}

/// Identifiers of variant fields for a route, in segment order.
fn variant_fields(route: &RouteInfo) -> Vec<String> {
    route
        .segments
        .iter()
        .filter_map(|s| s.param().map(ident))
        .collect()
}

fn wrapper_mod_name(route: &RouteInfo) -> String {
    format!("__leaf_{}", snake(&route.variant))
}

/// Layout wrapper modules, deduped by file, sorted by path for determinism.
fn layout_wrappers(tree: &RouteTree) -> Vec<(String, std::path::PathBuf, Vec<Segment>)> {
    let mut seen: Vec<(std::path::PathBuf, Vec<Segment>)> = Vec::new();
    for route in &tree.routes {
        for layout in &route.layouts {
            if !seen.iter().any(|(f, _)| f == &layout.file) {
                seen.push((layout.file.clone(), layout.prefix_segments.clone()));
            }
        }
    }
    seen.sort_by(|a, b| a.0.cmp(&b.0));
    seen.into_iter()
        .enumerate()
        .map(|(i, (file, prefix))| (format!("__leaf_layout_{i}"), file, prefix))
        .collect()
}

fn layout_wrapper_for<'a>(
    wrappers: &'a [(String, std::path::PathBuf, Vec<Segment>)],
    file: &Path,
) -> &'a str {
    wrappers
        .iter()
        .find(|(_, f, _)| f == file)
        .map(|(name, _, _)| name.as_str())
        .unwrap_or("")
}

/// Priority: lexicographic segment ranks, then shorter routes first.
fn priority_key(route: &RouteInfo) -> (Vec<u8>, usize) {
    (
        route.segments.iter().map(Segment::rank).collect(),
        route.segments.len(),
    )
}

/// Generate `leaf_routes.rs` contents.
pub fn generate(tree: &RouteTree, state_type: &str) -> Result<String, BuildError> {
    if state_type.trim().is_empty() {
        return Err(BuildError::MissingStateType);
    }
    // Duplicate variant check.
    let mut seen_variants: HashSet<&str> = HashSet::new();
    for route in &tree.routes {
        if !seen_variants.insert(route.variant.as_str()) {
            return Err(BuildError::DuplicateRoute {
                first: route.page_file.clone(),
                second: route.page_file.clone(),
                pattern: route.variant.clone(),
            });
        }
    }

    let wrappers = layout_wrappers(tree);
    let mut sorted: Vec<&RouteInfo> = tree.routes.iter().collect();
    sorted.sort_by_key(|r| priority_key(r));

    let mut s = String::new();
    s.push_str("// @generated by leaf-router-build. DO NOT EDIT.\n");
    s.push_str("// Regenerate by running the consuming crate's build script.\n\n");

    // ---- Route enum ----
    s.push_str("#[allow(clippy::all)]\n");
    s.push_str("#[derive(Debug, Clone, PartialEq, Eq)]\n");
    s.push_str("pub enum Route {\n");
    for route in &tree.routes {
        let fields: Vec<String> = route
            .segments
            .iter()
            .filter_map(|seg| match seg {
                Segment::Static(_) => None,
                Segment::Dynamic(_) => Some("String".to_string()),
                Segment::CatchAll(_) | Segment::OptionalCatchAll(_) => {
                    Some("Vec<String>".to_string())
                }
            })
            .collect();
        if fields.is_empty() {
            s.push_str(&format!("    {},\n", route.variant));
        } else {
            s.push_str(&format!("    {}({}),\n", route.variant, fields.join(", ")));
        }
    }
    s.push_str("    NotFound,\n");
    s.push_str("}\n\n");

    // ---- encode helper ----
    s.push_str("#[allow(clippy::all)]\n");
    s.push_str("fn __leaf_encode(raw: String) -> String {\n");
    s.push_str("    leaf_router::Location::from_parts(raw.clone(), String::new(), None)\n");
    s.push_str("        .map(|loc| loc.to_url_string())\n");
    s.push_str("        .unwrap_or(raw)\n");
    s.push_str("}\n\n");

    // ---- impl leaf_router::Route ----
    s.push_str("#[allow(clippy::all)]\n");
    s.push_str("impl leaf_router::Route for Route {\n");

    // parse
    s.push_str("    fn parse(loc: &leaf_router::Location) -> Self {\n");
    s.push_str("        let segs = loc.segments();\n");
    for route in &sorted {
        s.push_str(&gen_parse_arm(route));
    }
    s.push_str("        Route::NotFound\n");
    s.push_str("    }\n\n");

    // path
    s.push_str("    fn path(&self) -> String {\n");
    s.push_str("        match self {\n");
    for route in &tree.routes {
        s.push_str(&gen_path_arm(route));
    }
    s.push_str("            Route::NotFound => \"/404\".to_string(),\n");
    s.push_str("        }\n    }\n\n");

    // not_found
    s.push_str("    fn not_found() -> Self { Route::NotFound }\n\n");

    // param_map
    s.push_str("    fn param_map(&self) -> leaf_router::ParamMap {\n");
    s.push_str("        match self {\n");
    for route in &tree.routes {
        s.push_str(&gen_param_map_arm(route));
    }
    s.push_str("            Route::NotFound => leaf_router::ParamMap::default(),\n");
    s.push_str("        }\n    }\n");
    s.push_str("}\n\n");

    // ---- per-route wrapper modules ----
    for route in &tree.routes {
        let fields = params_struct_fields(&route.segments);
        s.push_str("#[allow(clippy::all, dead_code)]\n");
        s.push_str(&format!("mod {} {{\n", wrapper_mod_name(route)));
        s.push_str("    #[allow(dead_code)]\n");
        s.push_str(&format!("    pub struct Params<'a> {{\n{fields}    }}\n"));
        s.push_str(&format!(
            "    #[path = \"{}\"]\n",
            abs_forward(&route.page_file)
        ));
        s.push_str("    pub mod page_file;\n");
        s.push_str("}\n\n");
    }

    // ---- layout wrapper modules ----
    for (name, file, prefix) in &wrappers {
        let fields = params_struct_fields(prefix);
        s.push_str("#[allow(clippy::all, dead_code)]\n");
        s.push_str(&format!("mod {name} {{\n"));
        s.push_str("    #[allow(dead_code)]\n");
        s.push_str(&format!("    pub struct Params<'a> {{\n{fields}    }}\n"));
        s.push_str(&format!("    #[path = \"{}\"]\n", abs_forward(file)));
        s.push_str("    pub mod layout_file;\n");
        s.push_str("}\n\n");
    }

    // ---- not_found wrapper ----
    if let Some(nf) = &tree.not_found {
        s.push_str("#[allow(clippy::all, dead_code)]\n");
        s.push_str("mod __leaf_not_found {\n");
        s.push_str("    #[allow(dead_code)]\n");
        s.push_str("    pub struct Params<'a> { pub _marker: std::marker::PhantomData<&'a ()> }\n");
        s.push_str(&format!("    #[path = \"{}\"]\n", abs_forward(nf)));
        s.push_str("    pub mod page_file;\n");
        s.push_str("}\n\n");
    }

    // ---- guard wrapper ----
    if let Some(g) = &tree.guard {
        s.push_str("#[allow(clippy::all, dead_code)]\n");
        s.push_str("mod __leaf_guard {\n");
        s.push_str(&format!("    #[path = \"{}\"]\n", abs_forward(g)));
        s.push_str("    pub mod guard_file;\n");
        s.push_str("}\n\n");
        s.push_str("#[allow(clippy::all)]\n");
        s.push_str(&format!(
            "pub fn guard(app: &mut {state_type}, to: &leaf_router::Location) -> leaf_router::GuardDecision {{\n"
        ));
        s.push_str("    __leaf_guard::guard_file::guard(app, to)\n");
        s.push_str("}\n\n");
    }

    // ---- render ----
    s.push_str("#[allow(clippy::all)]\n");
    s.push_str(&format!(
        "pub fn render(route: &Route, app: &mut {state_type}, ui: &mut leaf_router_cpui::Ui<'_>, nav: &mut leaf_router::Nav) {{\n"
    ));
    s.push_str("    match route {\n");
    for route in &tree.routes {
        s.push_str(&gen_render_arm(route, &wrappers));
    }
    // NotFound arm
    s.push_str("        Route::NotFound => {\n");
    s.push_str("            ui.key(\"not-found\", |ui| {\n");
    if tree.not_found.is_some() {
        s.push_str("                let params = __leaf_not_found::Params { _marker: std::marker::PhantomData };\n");
        s.push_str(
            "                __leaf_not_found::page_file::not_found(app, ui, nav, &params);\n",
        );
    } else {
        s.push_str("                let _ = nav;\n");
        s.push_str("                ui.text(\"Not Found\");\n");
    }
    s.push_str("            });\n");
    s.push_str("        }\n");
    s.push_str("    }\n");
    s.push_str("}\n");

    Ok(s)
}

fn gen_parse_arm(route: &RouteInfo) -> String {
    let n = route.segments.len();
    let mut conds: Vec<String> = Vec::new();
    let mut args: Vec<String> = Vec::new();
    let mut catch_idx: Option<usize> = None;
    for (i, seg) in route.segments.iter().enumerate() {
        match seg {
            Segment::Static(v) => conds.push(format!("segs[{i}] == {v:?}")),
            Segment::Dynamic(_) => args.push(format!("segs[{i}].to_string()")),
            Segment::CatchAll(_) | Segment::OptionalCatchAll(_) => {
                catch_idx = Some(i);
                args.push(format!(
                    "segs[{i}..].iter().map(|s| s.to_string()).collect()"
                ));
            }
        }
    }
    let _ = catch_idx;
    if route
        .segments
        .iter()
        .any(|s| matches!(s, Segment::OptionalCatchAll(_)))
    {
        // prefix length = n-1
        conds.insert(0, format!("segs.len() >= {}", n - 1));
    } else if route
        .segments
        .iter()
        .any(|s| matches!(s, Segment::CatchAll(_)))
    {
        conds.insert(0, format!("segs.len() >= {n}"));
    } else {
        conds.insert(0, format!("segs.len() == {n}"));
    }
    let variant = &route.variant;
    if args.is_empty() {
        format!(
            "        if {} {{ return Route::{variant}; }}\n",
            conds.join(" && ")
        )
    } else {
        format!(
            "        if {} {{ return Route::{variant}({}); }}\n",
            conds.join(" && "),
            args.join(", ")
        )
    }
}

fn raw_path_expr(route: &RouteInfo) -> String {
    let fields = variant_fields(route);
    if route.segments.is_empty() {
        return "\"/\".to_string()".to_string();
    }
    let mut parts: Vec<String> = Vec::new();
    let mut fi = 0;
    for seg in &route.segments {
        match seg {
            Segment::Static(v) => parts.push(format!("{v:?}.to_string()")),
            Segment::Dynamic(_) => {
                parts.push(format!("{}.clone()", fields[fi]));
                fi += 1;
            }
            Segment::CatchAll(_) | Segment::OptionalCatchAll(_) => {
                parts.push(format!("{}.join(\"/\")", fields[fi]));
                fi += 1;
            }
        }
    }
    format!("format!(\"/{{}}\", [{}].join(\"/\"))", parts.join(", "))
}

fn gen_path_arm(route: &RouteInfo) -> String {
    let fields = variant_fields(route);
    let binding = |route: &RouteInfo| -> String {
        if fields.is_empty() {
            route.variant.clone()
        } else {
            let refs: Vec<String> = fields.to_vec();
            // bind by ref in pattern via `ref` is implicit when matching &self;
            // generated code matches on `self` (a &Route), bindings are &T.
            format!("{}({})", route.variant, refs.join(", "))
        }
    };
    // Optional catch-all: empty rest => parent path.
    let has_opt = route
        .segments
        .iter()
        .any(|s| matches!(s, Segment::OptionalCatchAll(_)));
    let mut out = String::new();
    if has_opt {
        let prefix_segments = &route.segments[..route.segments.len() - 1];
        let prefix_route = RouteInfo {
            segments: prefix_segments.to_vec(),
            variant: route.variant.clone(),
            page_file: route.page_file.clone(),
            layouts: route.layouts.clone(),
            title: route.title.clone(),
            dir: route.dir.clone(),
        };
        let last_field = fields.last().cloned().unwrap_or_default();
        out.push_str(&format!(
            "            Route::{} if {}.is_empty() => __leaf_encode({}),\n",
            binding(route),
            last_field,
            raw_path_expr(&prefix_route)
        ));
    }
    out.push_str(&format!(
        "            Route::{} => __leaf_encode({}),\n",
        binding(route),
        raw_path_expr(route)
    ));
    out
}

fn gen_param_map_arm(route: &RouteInfo) -> String {
    let fields = variant_fields(route);
    if fields.is_empty() {
        return format!(
            "            Route::{} => leaf_router::ParamMap::default(),\n",
            route.variant
        );
    }
    let mut entries: Vec<String> = Vec::new();
    let mut fi = 0;
    for seg in &route.segments {
        match seg {
            Segment::Static(_) => {}
            Segment::Dynamic(p) => {
                entries.push(format!(
                    "({p:?}, leaf_router::ParamValue::One({}.clone()))",
                    fields[fi]
                ));
                fi += 1;
            }
            Segment::CatchAll(p) | Segment::OptionalCatchAll(p) => {
                entries.push(format!(
                    "({p:?}, leaf_router::ParamValue::Many({}.clone()))",
                    fields[fi]
                ));
                fi += 1;
            }
        }
    }
    format!(
        "            Route::{}({}) => leaf_router::ParamMap::from_pairs(vec![{}]),\n",
        route.variant,
        fields.join(", "),
        entries.join(", ")
    )
}

/// Build the Params construction for `segments` (of a route), using the
/// match-arm bindings named by `bindings` (parallel to param segments).
fn params_construction(
    qualifier: &str,
    segments: &[Segment],
    bindings: &[String],
    route_segments: &[Segment],
    route_bindings: &[String],
    temp_prefix: &str,
    prelude: &mut Vec<String>,
) -> String {
    let mut fields: Vec<String> = Vec::new();
    for seg in segments {
        if let Some(p) = seg.param() {
            // find this param in the route pattern
            let pos = route_segments
                .iter()
                .filter_map(|s| s.param())
                .position(|rp| rp == p);
            if let Some(pos) = pos {
                let binding = &route_bindings[pos];
                match seg {
                    Segment::Dynamic(_) => {
                        fields.push(format!("{}: {}.as_str()", ident(p), binding))
                    }
                    Segment::CatchAll(_) | Segment::OptionalCatchAll(_) => {
                        let tmp = format!("__leaf_{temp_prefix}_{}", ident(p));
                        prelude.push(format!(
                            "let {tmp}: Vec<&str> = {binding}.iter().map(|s| s.as_str()).collect();"
                        ));
                        fields.push(format!("{}: &{tmp}", ident(p)));
                    }
                    Segment::Static(_) => unreachable!(),
                }
            }
        }
    }
    let _ = bindings;
    fields.push("_marker: std::marker::PhantomData".to_string());
    format!("{qualifier}::Params {{ {} }}", fields.join(", "))
}

fn gen_render_arm(
    route: &RouteInfo,
    wrappers: &[(String, std::path::PathBuf, Vec<Segment>)],
) -> String {
    let fields = variant_fields(route);
    let pattern = if fields.is_empty() {
        format!("Route::{}", route.variant)
    } else {
        format!("Route::{}({})", route.variant, fields.join(", "))
    };
    let wmod = wrapper_mod_name(route);
    let key = kebab(&route.segments);

    let mut prelude: Vec<String> = Vec::new();
    let route_bindings = fields.clone();
    // positional bindings parallel to route param segments
    let mut pos_bindings: Vec<String> = Vec::new();
    {
        let mut fi = 0;
        for seg in &route.segments {
            if seg.param().is_some() {
                pos_bindings.push(fields[fi].clone());
                fi += 1;
            }
        }
    }

    let page_params = params_construction(
        &wmod,
        &route.segments,
        &pos_bindings,
        &route.segments,
        &pos_bindings,
        "page",
        &mut prelude,
    );

    // Build body: innermost page call, wrapped by layouts innermost-last.
    let mut body = format!("{wmod}::page_file::page(app, ui, nav, &{page_params});");
    if let Some(title) = &route.title {
        body = format!("leaf_router_cpui::set_title(ui, {title:?}); {body}");
    }
    for (li, layout) in route.layouts.iter().enumerate().rev() {
        let wrapper_name = layout_wrapper_for(wrappers, &layout.file);
        let lparams = params_construction(
            wrapper_name,
            &layout.prefix_segments,
            &[],
            &route.segments,
            &pos_bindings,
            &format!("layout{li}"),
            &mut prelude,
        );
        body = format!(
            "{wrapper_name}::layout_file::layout(app, ui, nav, &{lparams}, &mut |app, ui, nav| {{ {body} }});"
        );
    }

    let mut out = String::new();
    out.push_str(&format!("        {pattern} => {{\n"));
    for line in &prelude {
        out.push_str(&format!("            {line}\n"));
    }
    out.push_str(&format!(
        "            ui.key({key:?}, |ui| {{ {body} }});\n"
    ));
    out.push_str("        }\n");
    let _ = route_bindings;
    out
}
