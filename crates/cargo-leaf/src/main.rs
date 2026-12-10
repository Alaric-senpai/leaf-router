//! `cargo leaf` command-line tool for Leaf Router projects.
//!
//! Commands:
//! - `routes [--routes-dir <dir>] [--json]` lists every route in the tree.
//! - `check [--routes-dir <dir>]` validates the tree and reports problems.
//! - `add page|layout|not-found <path>` writes a new route file stub.
//! - `new <name>` scaffolds a runnable application.
//! - `dev [-- <cargo arguments>]` rebuilds and reruns the application on
//!   file changes, using `cargo watch` when it is installed.

use std::path::{Path, PathBuf};
use std::process::ExitCode;

const USAGE: &str = "\
Usage: cargo leaf <command> [options]

Commands:
  new <name>                          Scaffold a new application
  add page|layout|not-found <path>    Add a route file stub
  routes [--routes-dir <dir>] [--json]
                                      List routes in the routes directory
  check [--routes-dir <dir>]          Validate the routes directory
  dev [-- <cargo arguments>]          Rebuild and rerun on file changes (requires cargo-watch)

Options:
  --routes-dir <dir>                  Routes directory (default: src/routes)
  --state-type <type>                 App state type for stubs (default: crate::AppState)
  --json                              Print routes as JSON (routes command only)
  -h, --help                          Show this help
";

/// Parsed command-line options shared by the subcommands.
#[derive(Debug)]
struct Options {
    routes_dir: PathBuf,
    state_type: String,
    json: bool,
    help: bool,
    positional: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            routes_dir: PathBuf::from("src/routes"),
            state_type: "crate::AppState".to_string(),
            json: false,
            help: false,
            positional: Vec::new(),
        }
    }
}

fn main() -> ExitCode {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    // Cargo passes the subcommand name as the first argument (`cargo leaf ...`).
    if args.first().map(String::as_str) == Some("leaf") {
        args.remove(0);
    }
    match run(&args) {
        Ok(code) => code,
        Err(message) => {
            eprintln!("error: {message}");
            ExitCode::from(2)
        }
    }
}

fn run(args: &[String]) -> Result<ExitCode, String> {
    let Some(command) = args.first() else {
        eprint!("{USAGE}");
        return Ok(ExitCode::from(2));
    };
    if command == "-h" || command == "--help" || command == "help" {
        print!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }
    // `dev` forwards the rest of the command line to `cargo watch`, so it
    // is handled before the shared option parser, which would reject the
    // forwarded flags.
    if command == "dev" {
        return dev(&args[1..]);
    }
    let options = parse_options(&args[1..])?;
    if options.help {
        print!("{USAGE}");
        return Ok(ExitCode::SUCCESS);
    }
    match command.as_str() {
        "routes" => routes(&options),
        "check" => check(&options),
        "add" => add(&options),
        "new" => new_project(&options),
        other => Err(format!("unknown command \"{other}\"\n\n{USAGE}")),
    }
}

/// Parse flags that may appear in any order after the subcommand.
fn parse_options(args: &[String]) -> Result<Options, String> {
    let mut options = Options::default();
    let mut i = 0;
    while i < args.len() {
        let arg = &args[i];
        let take_value = |name: &str, i: &mut usize| -> Result<String, String> {
            if let Some(value) = arg.strip_prefix(&format!("{name}=")) {
                return Ok(value.to_string());
            }
            *i += 1;
            args.get(*i)
                .cloned()
                .ok_or_else(|| format!("option {name} requires a value"))
        };
        match arg.as_str() {
            "-h" | "--help" => options.help = true,
            "--json" => options.json = true,
            _ if arg == "--routes-dir" || arg.starts_with("--routes-dir=") => {
                options.routes_dir = PathBuf::from(take_value("--routes-dir", &mut i)?);
            }
            _ if arg == "--state-type" || arg.starts_with("--state-type=") => {
                options.state_type = take_value("--state-type", &mut i)?;
            }
            _ if arg.starts_with('-') => {
                return Err(format!("unknown option \"{arg}\"\n\n{USAGE}"));
            }
            _ => options.positional.push(arg.clone()),
        }
        i += 1;
    }
    Ok(options)
}

/// Scan the routes directory selected by the options.
fn scan(options: &Options) -> Result<leaf_router_build::RouteTree, String> {
    leaf_router_build::Builder::new()
        .routes_dir(&options.routes_dir)
        .scan()
        .map_err(|e| e.to_string())
}

/// Human-readable URL pattern for a route, using folder syntax.
fn pattern_display(segments: &[leaf_router_build::Segment]) -> String {
    use leaf_router_build::Segment;
    if segments.is_empty() {
        return "/".to_string();
    }
    let mut out = String::new();
    for seg in segments {
        out.push('/');
        match seg {
            Segment::Static(name) => out.push_str(name),
            Segment::Dynamic(name) => out.push_str(&format!("[{name}]")),
            Segment::CatchAll(name) => out.push_str(&format!("[...{name}]")),
            Segment::OptionalCatchAll(name) => out.push_str(&format!("[[...{name}]]")),
        }
    }
    out
}

fn routes(options: &Options) -> Result<ExitCode, String> {
    let tree = scan(options)?;
    if options.json {
        print!("{}", routes_json(&tree));
    } else {
        for route in &tree.routes {
            let pattern = pattern_display(&route.segments);
            match &route.title {
                Some(title) => println!(
                    "{pattern}\t{}\t{}\t\"{title}\"",
                    route.variant,
                    route.page_file.display()
                ),
                None => println!(
                    "{pattern}\t{}\t{}",
                    route.variant,
                    route.page_file.display()
                ),
            }
            for layout in &route.layouts {
                println!("  layout\t{}", layout.file.display());
            }
        }
        if let Some(not_found) = &tree.not_found {
            println!("not-found\t{}", not_found.display());
        }
        if let Some(guard) = &tree.guard {
            println!("guard\t{}", guard.display());
        }
    }
    Ok(ExitCode::SUCCESS)
}

/// Serialize the route list as JSON for consumption by tooling.
fn routes_json(tree: &leaf_router_build::RouteTree) -> String {
    let mut out = String::from("[\n");
    for (index, route) in tree.routes.iter().enumerate() {
        if index > 0 {
            out.push_str(",\n");
        }
        let title = match &route.title {
            Some(title) => format!("\"{}\"", json_escape(title)),
            None => "null".to_string(),
        };
        let layouts: Vec<String> = route
            .layouts
            .iter()
            .map(|layout| format!("\"{}\"", json_escape(&layout.file.display().to_string())))
            .collect();
        out.push_str(&format!(
            "  {{\"pattern\": \"{}\", \"variant\": \"{}\", \"page_file\": \"{}\", \"title\": {}, \"layouts\": [{}]}}",
            json_escape(&pattern_display(&route.segments)),
            json_escape(&route.variant),
            json_escape(&route.page_file.display().to_string()),
            title,
            layouts.join(", "),
        ));
    }
    out.push_str("\n]\n");
    out
}

fn json_escape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    for ch in value.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            '\t' => out.push_str("\\t"),
            c if (c as u32) < 0x20 => out.push_str(&format!("\\u{:04x}", c as u32)),
            c => out.push(c),
        }
    }
    out
}

fn check(options: &Options) -> Result<ExitCode, String> {
    let tree = match scan(options) {
        Ok(tree) => tree,
        Err(message) => {
            eprintln!("error: {message}");
            return Ok(ExitCode::FAILURE);
        }
    };
    if tree.not_found.is_none() {
        println!(
            "warning: no not_found.rs page was found; unmatched paths will use the generated fallback page"
        );
    }
    const KNOWN_FILES: [&str; 4] = ["page.rs", "layout.rs", "not_found.rs", "guard.rs"];
    for file in &tree.files {
        let recognized = file
            .file_name()
            .map(|name| KNOWN_FILES.iter().any(|known| name == *known))
            .unwrap_or(false);
        if !recognized {
            println!(
                "warning: {} is not a recognized route file and will be ignored",
                file.display()
            );
        }
    }
    println!("ok: {} route(s) found", tree.routes.len());
    Ok(ExitCode::SUCCESS)
}

/// Parameter reference used inside a generated page stub.
enum ParamRef {
    Dynamic(String),
    CatchAll(String),
}

/// Extract `[param]` and catch-all names from a route path given in
/// folder syntax, e.g. `users/[id]` or `docs/[...rest]`.
fn path_params(path: &str) -> Vec<ParamRef> {
    let mut params = Vec::new();
    for segment in path.split('/').filter(|s| !s.is_empty()) {
        if let Some(inner) = segment
            .strip_prefix("[[...")
            .and_then(|s| s.strip_suffix("]]"))
        {
            params.push(ParamRef::CatchAll(ident(inner).to_string()));
        } else if let Some(inner) = segment
            .strip_prefix("[...")
            .and_then(|s| s.strip_suffix(']'))
        {
            params.push(ParamRef::CatchAll(ident(inner).to_string()));
        } else if let Some(inner) = segment.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            params.push(ParamRef::Dynamic(ident(inner).to_string()));
        }
    }
    params
}

/// Turn a folder name into a valid Rust identifier fragment.
fn ident(name: &str) -> String {
    let cleaned: String = name
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect();
    if cleaned.chars().next().is_some_and(|c| c.is_ascii_digit()) {
        format!("_{cleaned}")
    } else if cleaned.is_empty() {
        "_".to_string()
    } else {
        cleaned
    }
}

fn add(options: &Options) -> Result<ExitCode, String> {
    let Some(kind) = options.positional.first() else {
        return Err("add requires a kind: page, layout, or not-found".to_string());
    };
    let state = &options.state_type;
    let (target, body) = match kind.as_str() {
        "page" => {
            let path = required_path(&options.positional, "page")?;
            let dir = options.routes_dir.join(&path);
            let body = page_stub(state, &path);
            (dir.join("page.rs"), body)
        }
        "layout" => {
            let path = required_path(&options.positional, "layout")?;
            let dir = options.routes_dir.join(&path);
            let body = layout_stub(state);
            (dir.join("layout.rs"), body)
        }
        "not-found" => {
            if let Some(path) = options.positional.get(1) {
                if path != "." && path != "not_found" && path != "not-found" {
                    return Err("not_found.rs is only supported at the routes root".to_string());
                }
            }
            (
                options.routes_dir.join("not_found.rs"),
                not_found_stub(state),
            )
        }
        other => {
            return Err(format!(
                "unknown add kind \"{other}\" (expected page, layout, or not-found)"
            ));
        }
    };
    if target.exists() {
        eprintln!(
            "error: {} already exists; refusing to overwrite it",
            target.display()
        );
        return Ok(ExitCode::FAILURE);
    }
    if let Some(parent) = target.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
    }
    std::fs::write(&target, body).map_err(|e| format!("cannot write {}: {e}", target.display()))?;
    println!("created {}", target.display());
    Ok(ExitCode::SUCCESS)
}

/// Validate and return the path argument for `add page|layout <path>`.
fn required_path(positional: &[String], kind: &str) -> Result<PathBuf, String> {
    let raw = positional
        .get(1)
        .ok_or_else(|| format!("add {kind} requires a path"))?;
    let path = Path::new(raw);
    if path.is_absolute()
        || path.components().any(|c| {
            matches!(
                c,
                std::path::Component::ParentDir | std::path::Component::RootDir
            )
        })
    {
        return Err(format!("invalid route path \"{raw}\""));
    }
    Ok(path.to_path_buf())
}

fn page_stub(state: &str, path: &Path) -> String {
    let params = path_params(&path.to_string_lossy());
    let pattern = if path.as_os_str().is_empty() || path == Path::new(".") {
        "/".to_string()
    } else {
        format!("/{}", path.to_string_lossy().replace('\\', "/"))
    };
    let mut body = String::new();
    body.push_str(&format!(
        "use super::Params;\n\n/// Page for `{pattern}`.\npub fn page(\n    _app: &mut {state},\n    ui: &mut leaf_router_cpui::Ui<'_>,\n    _nav: &mut leaf_router::Nav,\n"
    ));
    if params.is_empty() {
        body.push_str("    _params: &Params<'_>,\n) {\n    ui.heading(\"TODO: page title\");\n}\n");
    } else {
        body.push_str("    params: &Params<'_>,\n) {\n");
        for param in &params {
            match param {
                ParamRef::Dynamic(name) => {
                    body.push_str(&format!(
                        "    ui.text(format_args!(\"{name}: {{}}\", params.{name}));\n"
                    ));
                }
                ParamRef::CatchAll(name) => {
                    body.push_str(&format!(
                        "    ui.text(format_args!(\"{name}: {{}}\", params.{name}.join(\"/\")));\n"
                    ));
                }
            }
        }
        body.push_str("}\n");
    }
    body
}

fn layout_stub(state: &str) -> String {
    format!(
        "use super::Params;\n\n/// Layout: wraps every page below this folder.\npub fn layout(\n    _app: &mut {state},\n    ui: &mut leaf_router_cpui::Ui<'_>,\n    nav: &mut leaf_router::Nav,\n    _params: &Params<'_>,\n    children: &mut dyn FnMut(&mut {state}, &mut leaf_router_cpui::Ui<'_>, &mut leaf_router::Nav),\n) {{\n    ui.column().children(|ui| {{\n        children(_app, ui, nav);\n    }});\n}}\n"
    )
}

fn not_found_stub(state: &str) -> String {
    format!(
        "use super::Params;\n\n/// Page shown for unmatched paths.\npub fn not_found(\n    _app: &mut {state},\n    ui: &mut leaf_router_cpui::Ui<'_>,\n    _nav: &mut leaf_router::Nav,\n    _params: &Params<'_>,\n) {{\n    ui.heading(\"Page not found\");\n}}\n"
    )
}

fn new_project(options: &Options) -> Result<ExitCode, String> {
    let name = options
        .positional
        .first()
        .ok_or_else(|| "new requires a project name".to_string())?;
    if !valid_project_name(name) {
        return Err(format!(
            "invalid project name \"{name}\" (use letters, digits, '-' and '_', starting with a letter)"
        ));
    }
    let root = PathBuf::from(name);
    if root.exists() {
        eprintln!(
            "error: {} already exists; refusing to overwrite it",
            root.display()
        );
        return Ok(ExitCode::FAILURE);
    }
    let state = &options.state_type;
    let pascal = pascal_case(name);
    let files: Vec<(PathBuf, String)> = vec![
        (root.join("Cargo.toml"), project_manifest(name)),
        (root.join("build.rs"), project_build_script(state)),
        (root.join("src/main.rs"), project_main(name, &pascal, state)),
        (root.join("src/routes/page.rs"), project_home_page(state)),
        (root.join("src/routes/layout.rs"), layout_stub(state)),
        (root.join("src/routes/not_found.rs"), not_found_stub(state)),
    ];
    for (path, body) in &files {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)
                .map_err(|e| format!("cannot create {}: {e}", parent.display()))?;
        }
        std::fs::write(path, body).map_err(|e| format!("cannot write {}: {e}", path.display()))?;
    }
    println!("created new Leaf Router project in {}", root.display());
    println!("run `cargo run` inside it to start the application");
    Ok(ExitCode::SUCCESS)
}

fn valid_project_name(name: &str) -> bool {
    !name.is_empty()
        && name
            .chars()
            .next()
            .is_some_and(|c| c.is_ascii_alphabetic() || c == '_')
        && name
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

/// Convert a kebab-case project name to PascalCase for type names.
fn pascal_case(name: &str) -> String {
    let mut out = String::new();
    for part in name.split(['-', '_']).filter(|p| !p.is_empty()) {
        let mut chars = part.chars();
        if let Some(first) = chars.next() {
            out.extend(first.to_uppercase());
            out.push_str(chars.as_str());
        }
    }
    if out.is_empty() {
        "App".to_string()
    } else {
        out
    }
}

fn project_manifest(name: &str) -> String {
    format!(
        "[package]\nname = \"{name}\"\nversion = \"0.1.0\"\nedition = \"2024\"\n\n[dependencies]\nleaf-router = \"0.1\"\nleaf-router-cpui = \"0.1\"\ncpui = \">=0.1.3\"\n\n[build-dependencies]\nleaf-router-build = \"0.1\"\n\n[profile.release]\nlto = \"fat\"\ncodegen-units = 1\nstrip = true\npanic = \"abort\"\n"
    )
}

fn project_build_script(state: &str) -> String {
    format!(
        "fn main() {{\n    leaf_router_build::Builder::new()\n        .routes_dir(\"src/routes\")\n        .state_type(\"{state}\")\n        .build()\n        .expect(\"route generation failed\");\n}}\n"
    )
}

fn project_main(name: &str, pascal: &str, _state: &str) -> String {
    format!(
        "//! {name}: a Leaf Router application.\n\nuse cpui::{{App, Options, Ui}};\nuse leaf_router::{{Nav, Router}};\n\n/// Application state owned by the app, passed to every page and layout.\npub struct AppState;\n\nleaf_router::include_routes! {{}}\n\nstruct {pascal}App {{\n    state: AppState,\n    router: Router<Route>,\n}}\n\nimpl App for {pascal}App {{\n    fn ui(&mut self, ui: &mut Ui<'_>) {{\n        let nav = std::rc::Rc::new(std::cell::RefCell::new(Nav::new()));\n        let route = self.router.route().clone();\n        leaf_router_cpui::with_scope(&self.router, nav.clone(), || {{\n            render(&route, &mut self.state, ui, &mut nav.borrow_mut());\n        }});\n        let _ = self.router.apply_without_guard(&mut nav.borrow_mut());\n    }}\n}}\n\nfn main() -> Result<(), cpui::Error> {{\n    let router = Router::from_path(\"/\").expect(\"initial path is valid\");\n    cpui::run(\n        Options::new(\"{name}\"),\n        {pascal}App {{\n            state: AppState,\n            router,\n        }},\n    )\n}}\n"
    )
}

fn project_home_page(state: &str) -> String {
    format!(
        "use super::Params;\n\n/// Home page.\npub fn page(\n    _app: &mut {state},\n    ui: &mut leaf_router_cpui::Ui<'_>,\n    _nav: &mut leaf_router::Nav,\n    _params: &Params<'_>,\n) {{\n    ui.heading(\"Welcome\");\n}}\n"
    )
}

/// Rebuild and rerun the application whenever a source file changes.
///
/// This is a thin wrapper around `cargo watch`; the tool stays optional,
/// so a missing `cargo-watch` installation is reported with install
/// guidance rather than being a hard dependency. Arguments after `--`
/// are forwarded to the watched `cargo run` invocation.
fn dev(args: &[String]) -> Result<ExitCode, String> {
    let forwarded: Vec<&str> = match args.first().map(String::as_str) {
        Some("--") => args[1..].iter().map(String::as_str).collect(),
        _ => args.iter().map(String::as_str).collect(),
    };
    let cargo_args: &[&str] = if forwarded.is_empty() {
        &["run"]
    } else {
        &forwarded
    };
    let probe = std::process::Command::new("cargo")
        .args(["watch", "--version"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    if !matches!(probe, Ok(status) if status.success()) {
        return Err(
            "`cargo leaf dev` requires cargo-watch, which is not installed.\n\
             Install it with `cargo install cargo-watch`, then run this command again."
                .to_string(),
        );
    }
    let watch_command = format!("run {}", cargo_args.join(" "));
    let status = std::process::Command::new("cargo")
        .args(["watch", "--exec", &watch_command])
        .status()
        .map_err(|e| format!("failed to start cargo watch: {e}"))?;
    Ok(match status.code() {
        Some(code) => ExitCode::from(code.min(i32::from(u8::MAX)) as u8),
        None => ExitCode::FAILURE,
    })
}
