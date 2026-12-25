//! Workspace automation tasks. Run with `cargo xtask <task>`.

use std::env;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    match args.first().map(String::as_str) {
        Some("ai-docs-init") => ai_docs_init(),
        Some("docs-check") => docs_check(),
        Some("docs-lint") => docs_lint(),
        Some("docs-api") => docs_api(&args[1..]),
        Some("rename") => rename_project(&args[1..]),
        Some("compat") => compat_harness(&args[1..]),
        Some("canary") => canary(&args[1..]),
        Some("size") => size_check(&args[1..]),
        Some("release-check") => release_check(&args[1..]),
        Some("docs-snippets") => docs_snippets(&args[1..]),
        Some("screenshots") => screenshots(),
        _ => {
            eprintln!(
                "usage: cargo xtask <ai-docs-init|docs-check|docs-lint|docs-api|rename|compat|canary|size|release-check|docs-snippets|screenshots>"
            );
            ExitCode::from(2)
        }
    }
}

fn workspace_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .expect("xtask lives at workspace root")
        .to_path_buf()
}

fn ai_docs_init() -> ExitCode {
    let root = workspace_root();
    let templates = root.join("xtask/templates/ai-docs");
    let dest = root.join("docs");
    if let Err(e) = copy_templates(&templates, &dest) {
        eprintln!("ai-docs-init: {e}");
        return ExitCode::FAILURE;
    }
    for sub in ["RESEARCH", "SCRATCH"] {
        let dir = dest.join(sub);
        if let Err(e) = fs::create_dir_all(&dir) {
            eprintln!("ai-docs-init: {e}");
            return ExitCode::FAILURE;
        }
        let keep = dir.join(".gitkeep");
        if !keep.exists() {
            let _ = fs::write(&keep, "");
        }
    }
    println!("ai-docs-init: notebook ready at {}", dest.display());
    ExitCode::SUCCESS
}

fn copy_templates(src: &Path, dest: &Path) -> Result<(), String> {
    fs::create_dir_all(dest).map_err(|e| format!("create {}: {e}", dest.display()))?;
    for entry in fs::read_dir(src).map_err(|e| format!("read {}: {e}", src.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        let out = dest.join(entry.file_name());
        if path.is_dir() {
            copy_templates(&path, &out)?;
        } else if !out.exists() {
            fs::copy(&path, &out)
                .map_err(|e| format!("copy {} -> {}: {e}", path.display(), out.display()))?;
            println!("  created {}", out.display());
        }
    }
    Ok(())
}

fn docs_check() -> ExitCode {
    let root = workspace_root();
    // Probe files under docs/, not the directory itself: git only matches
    // directory ignore patterns for directories that exist, and a fresh
    // checkout has no docs/ directory yet.
    let expected_ignored = ["docs/PROGRESS.md", "docs/DECISIONS.md"];
    let must_not_ignore = ["sites/docs/astro.config.mjs"];
    let mut ok = true;
    for p in expected_ignored {
        if !is_ignored(&root, p) {
            eprintln!("docs-check: FAIL `{p}` is not ignored (expected /docs/ rule)");
            ok = false;
        }
    }
    for p in must_not_ignore {
        if is_ignored(&root, p) {
            eprintln!("docs-check: FAIL `{p}` is ignored (would untrack official docs)");
            ok = false;
        }
    }
    // No tracked file may reference the untracked notebook. The notebook
    // machinery itself (AGENTS.md, the instruction contract; xtask, which
    // creates and checks the notebook; the documentation guidelines that
    // describe how to use it) is exempt by definition.
    let tracked = Command::new("git")
        .args(["ls-files"])
        .current_dir(&root)
        .output();
    if let Ok(out) = tracked {
        if out.status.success() {
            let files = String::from_utf8_lossy(&out.stdout);
            for file in files.lines() {
                if file == "AGENTS.md"
                    || file == "sites/docs/GUIDELINES.md"
                    || file.starts_with("xtask/")
                {
                    continue;
                }
                let path = root.join(file);
                if let Ok(text) = fs::read_to_string(&path) {
                    if text.contains("docs/PROGRESS.md")
                        || text.contains("docs/DECISIONS.md")
                        || text.contains("docs/COMPAT_AUDIT.md")
                    {
                        eprintln!("docs-check: FAIL `{file}` references the untracked notebook");
                        ok = false;
                    }
                }
            }
        }
    }
    if ok {
        println!("docs-check: PASS");
        ExitCode::SUCCESS
    } else {
        ExitCode::FAILURE
    }
}

/// Versions exercised by the regular compatibility harness. The newest
/// published CPUI version must also be added here once the canary has
/// proved it and the compatibility pages have been updated.
const COMPAT_VERSIONS: &[&str] = &[
    "0.1.3", "0.1.4", "0.2.0", "0.2.1", "0.3.0", "0.4.0", "0.4.1", "0.4.2", "0.4.3",
];

/// Compatibility harness: for each CPUI version, generate a throwaway
/// project under `compat/.work/hello-<v>` that depends on the local
/// `leaf-router-cpui` and pins `cpui` precisely, then `cargo check` it
/// and assert exactly one `cpui` version is in the tree.
/// Usage: `cargo xtask compat [0.1.3 ...]` (`--canary` is accepted for
/// compatibility; use `cargo xtask canary` for newest-version checks).
fn compat_harness(args: &[String]) -> ExitCode {
    let root = workspace_root();
    let explicit: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|a| *a != "--canary")
        .collect();
    let versions: Vec<String> = if explicit.is_empty() {
        COMPAT_VERSIONS.iter().map(|s| s.to_string()).collect()
    } else {
        explicit.iter().map(|s| s.to_string()).collect()
    };
    let adapter = root
        .join("crates/leaf-router-cpui")
        .to_string_lossy()
        .replace('\\', "/");
    println!("compat: testing CPUI versions {}", versions.join(", "));
    let mut all_ok = true;
    for version in &versions {
        if version.split('.').count() != 3
            || !version.chars().all(|c| c.is_ascii_digit() || c == '.')
        {
            eprintln!("compat: skipping invalid version `{version}`");
            all_ok = false;
            continue;
        }
        let dir = root.join("compat/.work").join(format!("hello-{version}"));
        let src = dir.join("src");
        let manifest = format!(
            "[package]\nname = \"compat-hello\"\nversion = \"0.0.0\"\nedition = \"2024\"\nrust-version = \"1.89\"\npublish = false\n\n[dependencies]\nleaf-router-cpui = {{ path = \"{adapter}\" }}\ncpui = \"={version}\"\n\n[workspace]\n"
        );
        let main_rs = "use leaf_router_cpui::compat::{\n    BackPressedFallback, ForwardPressedFallback, ScrollOffsetFallback,\n    SetScrollOffsetFallback,\n};\n\nfn _check<T: BackPressedFallback + ForwardPressedFallback + ScrollOffsetFallback>(_: &T) {}\nfn _check_set<T: SetScrollOffsetFallback>(_: &mut T) {}\n\nfn main() {\n    println!(\"hello router\");\n}\n";
        if let Err(e) = fs::create_dir_all(&src)
            .and_then(|()| fs::write(dir.join("Cargo.toml"), &manifest))
            .and_then(|()| fs::write(src.join("main.rs"), main_rs))
        {
            eprintln!("compat {version}: FAIL writing throwaway project: {e}");
            all_ok = false;
            continue;
        }
        let _ = fs::remove_file(dir.join("Cargo.lock"));
        // `leaf-router-cpui` requires cpui ">=0.1.3" with no upper bound
        // (D-001), so initial resolution picks the newest cpui for the
        // adapter edge while the direct `=v` pin picks a second copy.
        // Unify onto the target version before checking.
        let lockfile = Command::new("cargo")
            .args(["generate-lockfile"])
            .current_dir(&dir)
            .status();
        if !matches!(lockfile, Ok(s) if s.success()) {
            println!("compat {version}: FAIL generate-lockfile");
            all_ok = false;
            continue;
        }
        let mut unify_ok = true;
        for other in cpui_versions(&dir) {
            if other != *version {
                let upd = Command::new("cargo")
                    .args([
                        "update",
                        "-p",
                        &format!("cpui@{other}"),
                        "--precise",
                        version,
                    ])
                    .current_dir(&dir)
                    .status();
                if !matches!(upd, Ok(s) if s.success()) {
                    eprintln!("compat {version}: unify cpui@{other} -> {version} failed");
                    unify_ok = false;
                }
            }
        }
        if !unify_ok || cpui_versions(&dir).len() != 1 {
            println!("compat {version}: FAIL could not unify cpui versions");
            all_ok = false;
            continue;
        }
        print!("compat {version}: cargo check ... ");
        let check = Command::new("cargo")
            .args(["check"])
            .current_dir(&dir)
            .status();
        let check_ok = matches!(check, Ok(s) if s.success());
        if !check_ok {
            println!("FAIL");
            all_ok = false;
            continue;
        }
        // Exactly one cpui version in the dependency tree.
        let found = cpui_versions(&dir);
        if found.len() == 1 && found.contains(version.as_str()) {
            println!("PASS (single cpui v{})", found.iter().next().unwrap());
        } else {
            println!("FAIL (expected single cpui v{version}, found {found:?})");
            all_ok = false;
        }
    }
    if all_ok {
        println!("compat: PASS");
        ExitCode::SUCCESS
    } else {
        eprintln!("compat: FAIL");
        ExitCode::FAILURE
    }
}

/// Detects and tests the newest published CPUI version.
///
/// The canary workflow calls `cargo xtask canary latest` to write the
/// newest crates.io version to `$GITHUB_OUTPUT`, then this command is
/// run with that exact version. Keeping the index lookup in xtask makes
/// the workflow's reporting step independent of crates.io JSON details.
fn canary(args: &[String]) -> ExitCode {
    match args.first().map(String::as_str) {
        Some("latest") => canary_latest(),
        Some(version) if is_release_version(version) => compat_harness(&[version.to_string()]),
        _ => {
            eprintln!("usage: cargo xtask canary <latest|<version>>");
            ExitCode::from(2)
        }
    }
}

fn canary_latest() -> ExitCode {
    let root = workspace_root();
    let tracked = match tracked_cpui_versions(&root) {
        Ok(versions) => versions,
        Err(message) => {
            eprintln!("canary: {message}");
            return ExitCode::FAILURE;
        }
    };
    if tracked.is_empty() {
        eprintln!("canary: no numeric CPUI versions found in compat/versions.toml");
        return ExitCode::FAILURE;
    }
    let latest = match latest_published_cpui_version() {
        Ok(version) => version,
        Err(message) => {
            eprintln!("canary: {message}");
            return ExitCode::FAILURE;
        }
    };
    let newest_tracked = tracked
        .iter()
        .max_by(|a, b| compare_versions(a, b))
        .expect("tracked versions checked non-empty")
        .clone();
    if let Ok(path) = env::var("GITHUB_OUTPUT") {
        if let Err(message) =
            fs::OpenOptions::new()
                .append(true)
                .open(&path)
                .and_then(|mut file| {
                    use std::io::Write;
                    writeln!(file, "version={latest}")
                        .and_then(|()| writeln!(file, "tracked={newest_tracked}"))
                        .and_then(|()| {
                            writeln!(
                                file,
                                "uncovered={}",
                                compare_versions(&latest, &newest_tracked)
                                    == std::cmp::Ordering::Greater
                            )
                        })
                })
        {
            eprintln!("canary: writing GITHUB_OUTPUT: {message}");
            return ExitCode::FAILURE;
        }
    }
    println!("canary: latest published CPUI is {latest}");
    println!("canary: newest tracked version is {newest_tracked}");
    if compare_versions(&latest, &newest_tracked) == std::cmp::Ordering::Greater {
        println!("canary: {latest} is not covered by the regular matrix yet");
    } else {
        println!("canary: {latest} is already covered by the regular matrix");
    }
    ExitCode::SUCCESS
}

fn latest_published_cpui_version() -> Result<String, String> {
    let output = Command::new("cargo")
        .args(["search", "cpui", "--limit", "1"])
        .output()
        .map_err(|e| format!("running cargo search: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "cargo search failed: {}",
            String::from_utf8_lossy(&output.stderr).trim()
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let version = parse_search_version(&text).ok_or_else(|| {
        format!("could not parse the cpui version from cargo search output: {text:?}")
    })?;
    if !is_release_version(&version) {
        return Err(format!(
            "cargo search returned an invalid cpui version: {version}"
        ));
    }
    Ok(version)
}

fn parse_search_version(text: &str) -> Option<String> {
    let line = text.lines().find(|line| {
        let mut parts = line.split_whitespace();
        parts.next().map(|name| name.trim_matches('"')) == Some("cpui")
            && parts.next().is_some_and(|v| v.starts_with(['=', '"']))
    })?;
    let version = line
        .split('=')
        .nth(1)?
        .trim()
        .trim_matches('"')
        .split_whitespace()
        .next()?;
    let version = version.trim_end_matches(|c: char| !(c.is_ascii_digit() || c == '.'));
    is_release_version(version).then(|| version.to_string())
}

fn tracked_cpui_versions(root: &Path) -> Result<Vec<String>, String> {
    let path = root.join("compat/versions.toml");
    let text = fs::read_to_string(&path).map_err(|e| format!("reading {}: {e}", path.display()))?;
    let mut versions = Vec::new();
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(value) = trimmed.strip_prefix("cpui") {
            let value = value.trim_start().strip_prefix('=').unwrap_or(value).trim();
            let value = value.trim_matches('"');
            if is_release_version(value) {
                versions.push(value.to_string());
            }
        }
    }
    versions.sort_by(|a, b| compare_versions(a, b));
    versions.dedup();
    Ok(versions)
}

fn is_release_version(version: &str) -> bool {
    let parts: Vec<&str> = version.split('.').collect();
    parts.len() == 3
        && parts.iter().all(|part| {
            !part.is_empty()
                && part.chars().all(|c| c.is_ascii_digit())
                && (part.len() == 1 || !part.starts_with('0'))
        })
}

fn compare_versions(left: &str, right: &str) -> std::cmp::Ordering {
    let parse = |value: &str| {
        value
            .split('.')
            .map(|part| part.parse::<u64>().unwrap_or(0))
            .collect::<Vec<_>>()
    };
    parse(left).cmp(&parse(right))
}

/// Renders documentation screenshots from the hello example.
///
/// The example binary accepts `--screenshot-raw <path> [--route <path>]`
/// and renders offscreen, writing raw RGBA pixels; this task compresses
/// them into PNG files, so the pictures always show the current example.
fn screenshots() -> ExitCode {
    let root = workspace_root();
    let out_dir = root.join("sites/docs/src/assets/generated");
    let work_dir = root.join("compat/.work/screenshots");
    if let Err(e) = fs::create_dir_all(&out_dir).and_then(|()| fs::create_dir_all(&work_dir)) {
        eprintln!("screenshots: create output directory: {e}");
        return ExitCode::FAILURE;
    }
    let shots: [(&str, &str, &str); 2] = [
        ("hello-home.png", "/", "home page"),
        ("hello-about.png", "/about", "about page"),
    ];
    let mut ok = true;
    for (file, route, label) in shots {
        let raw_path = work_dir.join(format!("{file}.rgba"));
        let out = out_dir.join(file);
        print!("screenshots: {label} ... ");
        use std::io::Write;
        let _ = std::io::stdout().flush();
        let status = Command::new("cargo")
            .args([
                "run",
                "-q",
                "-p",
                "leaf-example-hello",
                "--",
                "--screenshot-raw",
                &raw_path.to_string_lossy(),
                "--route",
                route,
            ])
            .current_dir(&root)
            .status();
        let rendered = matches!(status, Ok(s) if s.success()) && raw_path.exists();
        let encoded = rendered && encode_screenshot_png(&raw_path, &out).is_ok();
        if encoded {
            println!("done ({})", out.display());
        } else {
            println!("FAIL");
            ok = false;
        }
    }
    if ok {
        println!("screenshots: PASS");
        ExitCode::SUCCESS
    } else {
        eprintln!("screenshots: FAIL");
        ExitCode::FAILURE
    }
}

/// Compresses a raw screenshot file (width, height, then RGBA bytes) as PNG.
fn encode_screenshot_png(raw_path: &Path, out: &Path) -> Result<(), String> {
    let raw = fs::read(raw_path).map_err(|e| format!("read {}: {e}", raw_path.display()))?;
    let header: [u8; 8] = raw
        .get(..8)
        .and_then(|s| s.try_into().ok())
        .ok_or_else(|| "raw screenshot is truncated".to_string())?;
    let width = u32::from_le_bytes(header[..4].try_into().expect("fixed-size slice"));
    let height = u32::from_le_bytes(header[4..].try_into().expect("fixed-size slice"));
    let data = &raw[8..];
    let expected = (width as usize)
        .checked_mul(height as usize)
        .and_then(|n| n.checked_mul(4))
        .ok_or_else(|| "raw screenshot dimensions overflow".to_string())?;
    if data.len() != expected {
        return Err(format!(
            "raw screenshot has {} pixel bytes, expected {expected}",
            data.len()
        ));
    }
    let file = fs::File::create(out).map_err(|e| format!("create {}: {e}", out.display()))?;
    let mut encoder = png::Encoder::new(std::io::BufWriter::new(file), width, height);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder
        .write_header()
        .map_err(|e| format!("write PNG header: {e}"))?;
    writer
        .write_image_data(data)
        .map_err(|e| format!("write PNG data: {e}"))?;
    Ok(())
}

/// Unique `cpui` versions in a project's resolved dependency graph.
///
/// Read from `Cargo.lock` rather than parsing `cargo tree` text: the tree
/// renderer's package format changes between Cargo releases, which once
/// made this return an empty set and failed every compatibility leg.
fn cpui_versions(dir: &Path) -> std::collections::BTreeSet<String> {
    let mut found = std::collections::BTreeSet::new();
    let lock = match fs::read_to_string(dir.join("Cargo.lock")) {
        Ok(text) => text,
        Err(_) => return found,
    };
    // Lock entries are `[[package]]` blocks; find the one named "cpui".
    let mut in_package = false;
    let mut is_cpui = false;
    for line in lock.lines() {
        let line = line.trim();
        match line {
            "[[package]]" => {
                in_package = true;
                is_cpui = false;
            }
            _ if line.starts_with('[') => {
                in_package = false;
                is_cpui = false;
            }
            _ if in_package && line == "name = \"cpui\"" => is_cpui = true,
            _ if in_package && is_cpui && line.starts_with("version = \"") => {
                let v = line
                    .trim_start_matches("version = \"")
                    .trim_end_matches('"')
                    .to_string();
                found.insert(v);
                is_cpui = false;
            }
            _ => {}
        }
    }
    found
}

/// Measured size of the CPUI hello example with the recommended release
/// profile (`lto = "fat"`, `codegen-units = 1`, `strip = true`,
/// `panic = "abort"`): cpui 0.2.1, Linux x86_64, rustc 1.98.1.
/// See `compat/README.md`.
const HELLO_BASELINE_BYTES: u64 = 8_499_840;

/// Maximum permitted growth over the baseline, in basis points
/// (10_000 basis points = 100%).
const SIZE_BUDGET_BASIS_POINTS: i128 = 1_000;

/// Ensure the reference project exists under `compat/.work/`, seeding it
/// from the tracked sources in `compat/size-hello/` when missing (fresh
/// checkouts have no `compat/.work/`). Returns the project directory.
fn ensure_size_project(root: &Path) -> Result<PathBuf, String> {
    let project = root.join("compat/.work/size-hello-0.2.1");
    if project.join("Cargo.toml").exists() {
        return Ok(project);
    }
    let source = root.join("compat/size-hello");
    let src_dir = project.join("src");
    fs::create_dir_all(&src_dir).map_err(|e| format!("create {}: {e}", src_dir.display()))?;
    fs::copy(source.join("Cargo.toml"), project.join("Cargo.toml"))
        .map_err(|e| format!("copy size reference manifest: {e}"))?;
    fs::copy(source.join("src/main.rs"), src_dir.join("main.rs"))
        .map_err(|e| format!("copy size reference source: {e}"))?;
    Ok(project)
}

/// Report the size of a release binary against the hello-example
/// baseline. Usage: `cargo xtask size [path-to-binary]`. Without an
/// argument, the reference project (tracked sources in
/// `compat/size-hello/`, built under `compat/.work/size-hello-0.2.1`) is
/// built if its binary is missing.
fn size_check(args: &[String]) -> ExitCode {
    let root = workspace_root();
    let project = match ensure_size_project(&root) {
        Ok(project) => project,
        Err(e) => {
            eprintln!("size: FAIL {e}");
            return ExitCode::FAILURE;
        }
    };
    let binary = match args.first() {
        Some(path) => PathBuf::from(path),
        None => project.join("target/release/size-hello"),
    };
    if args.is_empty() && !binary.exists() {
        println!("size: building reference hello example ...");
        let build = Command::new("cargo")
            .args(["build", "--release"])
            .current_dir(&project)
            .status();
        if !matches!(build, Ok(s) if s.success()) {
            eprintln!("size: FAIL could not build the reference hello example");
            return ExitCode::FAILURE;
        }
    }
    let size = match fs::metadata(&binary) {
        Ok(meta) => meta.len(),
        Err(e) => {
            eprintln!(
                "size: FAIL {}: {e} (build the reference example under \
                 compat/.work/size-hello-0.2.1 first, or pass a binary path)",
                binary.display()
            );
            return ExitCode::FAILURE;
        }
    };
    let baseline = HELLO_BASELINE_BYTES as i128;
    let delta_bp = (size as i128 - baseline) * 10_000 / baseline;
    let sign = if delta_bp >= 0 { "+" } else { "-" };
    let abs = delta_bp.abs();
    println!(
        "size: {} = {size} bytes (baseline {HELLO_BASELINE_BYTES} bytes, \
         delta {sign}{}.{:02}%)",
        binary.display(),
        abs / 100,
        abs % 100
    );
    if delta_bp <= SIZE_BUDGET_BASIS_POINTS {
        println!("size: PASS");
        ExitCode::SUCCESS
    } else {
        eprintln!(
            "size: FAIL exceeds {}% budget over baseline",
            SIZE_BUDGET_BASIS_POINTS / 100
        );
        ExitCode::FAILURE
    }
}

/// Run the checks required before a release: formatting, clippy, tests,
/// documentation references, the compatibility matrix, and the size
/// budget. Usage: `cargo xtask release-check [--skip-compat] [--skip-size]`.
fn release_check(args: &[String]) -> ExitCode {
    let root = workspace_root();
    let mut all_ok = true;

    let mut step = |name: &str, cmd: &mut Command| {
        print!("release-check: {name} ... ");
        use std::io::Write;
        let _ = std::io::stdout().flush();
        let ok = matches!(cmd.status(), Ok(s) if s.success());
        println!("{}", if ok { "PASS" } else { "FAIL" });
        all_ok &= ok;
    };

    step(
        "formatting",
        Command::new("cargo")
            .args(["fmt", "--all", "--check"])
            .current_dir(&root),
    );
    step(
        "clippy",
        Command::new("cargo")
            .args([
                "clippy",
                "--workspace",
                "--all-targets",
                "--",
                "-D",
                "warnings",
            ])
            .current_dir(&root),
    );
    step(
        "tests",
        Command::new("cargo")
            .args(["test", "--workspace"])
            .current_dir(&root),
    );

    print!("release-check: documentation references ... ");
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let docs_ok = docs_check() == ExitCode::SUCCESS;
    println!("{}", if docs_ok { "PASS" } else { "FAIL" });
    all_ok &= docs_ok;

    if args.iter().any(|a| a == "--skip-compat") {
        println!("release-check: compatibility matrix skipped (--skip-compat)");
    } else {
        let ok = compat_harness(&[]) == ExitCode::SUCCESS;
        println!(
            "release-check: compatibility matrix {}",
            if ok { "PASS" } else { "FAIL" }
        );
        all_ok &= ok;
    }

    if args.iter().any(|a| a == "--skip-size") {
        println!("release-check: size budget skipped (--skip-size)");
    } else {
        let ok = size_check(&[]) == ExitCode::SUCCESS;
        println!(
            "release-check: size budget {}",
            if ok { "PASS" } else { "FAIL" }
        );
        all_ok &= ok;
    }

    if all_ok {
        println!("release-check: PASS");
        ExitCode::SUCCESS
    } else {
        eprintln!("release-check: FAIL");
        ExitCode::FAILURE
    }
}

/// Extract documentation snippets from marked regions in Rust sources.
///
/// Regions are delimited by `// docs:start <name>` and `// docs:end <name>`
/// comments in the `crates/` and `examples/` trees. Each region is written
/// to `sites/docs/src/content/snippets/<name>.rs`, so every code sample in
/// the documentation is compiled example code. With `--check`, nothing is
/// written and the task fails if a committed snippet is missing or stale.
fn docs_snippets(args: &[String]) -> ExitCode {
    let check_only = args.iter().any(|a| a == "--check");
    let root = workspace_root();
    let snippets = match collect_snippets(&root) {
        Ok(snippets) => snippets,
        Err(e) => {
            eprintln!("docs-snippets: {e}");
            return ExitCode::FAILURE;
        }
    };
    let out_dir = root.join("sites/docs/src/content/snippets");
    if check_only {
        let mut ok = true;
        for (name, content) in &snippets {
            let path = out_dir.join(format!("{name}.rs"));
            match fs::read_to_string(&path) {
                Ok(existing) if existing == *content => {}
                Ok(_) => {
                    eprintln!("docs-snippets: FAIL {} is stale", path.display());
                    ok = false;
                }
                Err(_) => {
                    eprintln!("docs-snippets: FAIL {} is missing", path.display());
                    ok = false;
                }
            }
        }
        for stale in snippet_files(&out_dir) {
            if !snippets.contains_key(&stale) {
                eprintln!(
                    "docs-snippets: FAIL {} has no marked region",
                    out_dir.join(format!("{stale}.rs")).display()
                );
                ok = false;
            }
        }
        if ok {
            println!(
                "docs-snippets: PASS ({} snippets up to date)",
                snippets.len()
            );
            ExitCode::SUCCESS
        } else {
            ExitCode::FAILURE
        }
    } else {
        if let Err(e) = fs::create_dir_all(&out_dir) {
            eprintln!("docs-snippets: create {}: {e}", out_dir.display());
            return ExitCode::FAILURE;
        }
        for (name, content) in &snippets {
            let path = out_dir.join(format!("{name}.rs"));
            if let Err(e) = fs::write(&path, content) {
                eprintln!("docs-snippets: write {}: {e}", path.display());
                return ExitCode::FAILURE;
            }
            println!("  wrote {}", path.display());
        }
        for stale in snippet_files(&out_dir) {
            if !snippets.contains_key(&stale) {
                let path = out_dir.join(format!("{stale}.rs"));
                let _ = fs::remove_file(&path);
                println!("  removed stale {}", path.display());
            }
        }
        println!("docs-snippets: {} snippets generated", snippets.len());
        ExitCode::SUCCESS
    }
}

/// Names (without `.rs`) of snippet files currently in `dir`.
fn snippet_files(dir: &Path) -> Vec<String> {
    let mut names = Vec::new();
    if let Ok(entries) = fs::read_dir(dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().into_owned();
            if let Some(stem) = name.strip_suffix(".rs") {
                names.push(stem.to_string());
            }
        }
    }
    names
}

/// Collect every marked region from the `crates/` and `examples/` trees,
/// keyed by snippet name.
fn collect_snippets(root: &Path) -> Result<std::collections::BTreeMap<String, String>, String> {
    let mut files = Vec::new();
    for base in ["crates", "examples"] {
        collect_rs_files(&root.join(base), &mut files);
    }
    files.sort();
    let mut snippets = std::collections::BTreeMap::new();
    for file in files {
        let text =
            fs::read_to_string(&file).map_err(|e| format!("read {}: {e}", file.display()))?;
        for (name, content) in parse_regions(&text, &file)? {
            if snippets.insert(name.clone(), content).is_some() {
                return Err(format!("duplicate snippet region `{name}`"));
            }
        }
    }
    Ok(snippets)
}

/// Recursively collect `.rs` files under `dir`, skipping build output.
fn collect_rs_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if entry.file_name() != "target" {
                collect_rs_files(&path, out);
            }
        } else if path.extension().is_some_and(|ext| ext == "rs") {
            out.push(path);
        }
    }
}

/// Extract marked regions from one source text. The common leading
/// indentation of the region lines is removed so snippets read cleanly.
fn parse_regions(text: &str, source: &Path) -> Result<Vec<(String, String)>, String> {
    let mut regions = Vec::new();
    let mut current: Option<(String, Vec<String>)> = None;
    for line in text.lines() {
        let trimmed = line.trim();
        if let Some(name) = trimmed.strip_prefix("// docs:start ") {
            if current.is_some() {
                return Err(format!("{}: nested snippet start", source.display()));
            }
            current = Some((name.trim().to_string(), Vec::new()));
        } else if let Some(name) = trimmed.strip_prefix("// docs:end ") {
            let Some((open, lines)) = current.take() else {
                return Err(format!(
                    "{}: snippet end `{}` without a start",
                    source.display(),
                    name.trim()
                ));
            };
            if open != name.trim() {
                return Err(format!(
                    "{}: snippet end `{}` does not match start `{open}`",
                    source.display(),
                    name.trim()
                ));
            }
            regions.push((open, dedent(&lines)));
        } else if let Some((_, lines)) = &mut current {
            lines.push(line.to_string());
        }
    }
    if let Some((open, _)) = current {
        return Err(format!(
            "{}: snippet `{open}` is never closed",
            source.display()
        ));
    }
    Ok(regions)
}

/// Remove the common leading indentation and trailing blank lines.
fn dedent(lines: &[String]) -> String {
    let indent = lines
        .iter()
        .filter(|line| !line.trim().is_empty())
        .map(|line| line.len() - line.trim_start_matches(' ').len())
        .min()
        .unwrap_or(0);
    let mut kept: Vec<&str> = lines
        .iter()
        .map(|line| {
            line.get(indent..)
                .unwrap_or_else(|| line.trim_start_matches(' '))
        })
        .collect();
    while kept.last().is_some_and(|line| line.is_empty()) {
        kept.pop();
    }
    while kept.first().is_some_and(|line| line.is_empty()) {
        kept.remove(0);
    }
    if kept.is_empty() {
        String::new()
    } else {
        format!("{}\n", kept.join("\n"))
    }
}

/// Checks the documentation site sources against the style rules:
/// US spelling, no filler words, one H1 per page, sentence-case
/// headings, image alt text, and no leftover TODO markers.
/// Run with `cargo xtask docs-lint`.
fn docs_lint() -> ExitCode {
    let root = workspace_root();
    let content = root.join("sites/docs/src/content/docs");
    let mut pages = Vec::new();
    if let Err(e) = collect_markdown(&content, &mut pages) {
        eprintln!("docs-lint: {e}");
        return ExitCode::FAILURE;
    }
    pages.sort();
    let mut problems = 0usize;
    for page in &pages {
        let rel = page
            .strip_prefix(&root)
            .unwrap_or(page)
            .display()
            .to_string();
        match fs::read_to_string(page) {
            Ok(text) => problems += lint_page(&rel, &text),
            Err(e) => {
                eprintln!("docs-lint: {rel}: {e}");
                problems += 1;
            }
        }
    }
    if problems == 0 {
        println!("docs-lint: PASS ({} pages)", pages.len());
        ExitCode::SUCCESS
    } else {
        eprintln!("docs-lint: FAIL ({problems} problem(s))");
        ExitCode::FAILURE
    }
}

fn collect_markdown(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            collect_markdown(&path, out)?;
        } else if matches!(
            path.extension().and_then(|e| e.to_str()),
            Some("md" | "mdx")
        ) {
            out.push(path);
        }
    }
    Ok(())
}

/// Words that must not appear in published pages, with the US form to use.
const SPELLING: &[(&str, &str)] = &[
    ("licence", "license"),
    ("behaviour", "behavior"),
    ("colour", "color"),
    ("organise", "organize"),
    ("normalise", "normalize"),
    ("serialise", "serialize"),
    ("initialise", "initialize"),
    ("optimise", "optimize"),
    ("recognise", "recognize"),
    ("prioritise", "prioritize"),
    ("cancelled", "canceled"),
    ("labelled", "labeled"),
    ("modelled", "modeled"),
    ("centre", "center"),
    ("analyse", "analyze"),
    ("artefact", "artifact"),
    ("catalogue", "catalog"),
    ("programme", "program"),
    ("favourite", "favorite"),
];

/// Filler words the style guide bans from prose.
const FILLER: &[&str] = &["simply", "easily", "obviously", "of course", "blazing fast"];

/// Capitalized words allowed in sentence-case headings (proper nouns,
/// product names, and identifiers are written in code spans anyway).
const HEADING_ALLOW: &[&str] = &[
    "CPUI",
    "Leaf",
    "Router",
    "Starlight",
    "GitHub",
    "Rust",
    "Cargo",
    "Vercel",
    "Astro",
    "Next.js",
    "API",
    "APIs",
    "CLI",
    "JSON",
    "MIT",
    "Offscreen",
    "SearchParams",
    "Nav",
    "Link",
    "Router",
    "Route",
    "RouteError",
    "Builder",
    "State",
    "History",
    "Location",
    "ParamMap",
    "ParamValue",
    "GuardDecision",
    "AppState",
    "TITLE",
    "WindowRouters",
    "Pagefind",
    "Lighthouse",
    "Mermaid",
    "macOS",
    "Windows",
    "Linux",
    "iOS",
    "Android",
    "WASM",
    "WebAssembly",
    "SVG",
    "PNG",
    "URL",
    "HTTP",
    "HTTPS",
    "HTML",
    "CSS",
    "MDX",
    "XML",
    "FAQ",
    "ADR",
    "RFC",
    "PR",
    "CI",
    "OS",
    "GUI",
    "LSP",
    "README",
    "CHANGELOG",
    "docs.rs",
    "crates.io",
    "US",
    "I",
    "D",
];

fn words(line: &str) -> impl Iterator<Item = String> + '_ {
    line.split(|c: char| !(c.is_alphanumeric() || c == '.' || c == '-'))
        .filter(|w| !w.is_empty())
        .map(str::to_lowercase)
}

fn lint_page(rel: &str, text: &str) -> usize {
    let mut problems = 0usize;
    let mut in_fence = false;
    let mut in_frontmatter = false;
    let mut has_title = false;
    let mut h1_count = 0usize;
    let report = |line_no: usize, message: &str| {
        eprintln!("docs-lint: {rel}:{line_no}: {message}");
    };
    for (index, line) in text.lines().enumerate() {
        let line_no = index + 1;
        let trimmed = line.trim_start();
        if trimmed.starts_with("```") {
            in_fence = !in_fence;
            continue;
        }
        if in_fence {
            continue;
        }
        if trimmed == "---" && index < 10 {
            in_frontmatter = !in_frontmatter;
            continue;
        }
        if in_frontmatter {
            if trimmed.starts_with("title:") {
                has_title = true;
            }
            continue;
        }
        if trimmed.starts_with('#') {
            let level = trimmed.chars().take_while(|c| *c == '#').count();
            let heading = trimmed[level..].trim();
            if level == 1 {
                h1_count += 1;
            } else if level >= 2 {
                for word in heading
                    .split_whitespace()
                    .skip(1)
                    .filter(|w| !w.starts_with('`'))
                {
                    let clean: String = word
                        .trim_matches(|c: char| !c.is_alphanumeric() && c != '.' && c != '-')
                        .to_string();
                    let mut chars = clean.chars();
                    let first_upper = chars.next().is_some_and(char::is_uppercase);
                    // Single letters (glossary ranges like "M to R") are not words.
                    if clean.chars().count() == 1 {
                        continue;
                    }
                    if first_upper && !HEADING_ALLOW.contains(&clean.as_str()) {
                        report(line_no, &format!("heading not sentence case: `{heading}`"));
                        problems += 1;
                        break;
                    }
                }
            }
        }
        for word in words(line) {
            if let Some((_, us)) = SPELLING.iter().find(|(uk, _)| *uk == word) {
                report(line_no, &format!("US spelling: use `{us}`, not `{word}`"));
                problems += 1;
            }
        }
        let lower = line.to_lowercase();
        for filler in FILLER {
            if lower.contains(filler) {
                report(line_no, &format!("filler word: `{filler}`"));
                problems += 1;
            }
        }
        if lower.contains("todo") || lower.contains("fixme") || lower.contains("tbd") {
            report(line_no, "leftover TODO/FIXME/TBD marker");
            problems += 1;
        }
        if line.contains("![](") || line.contains("<img") && !line.contains("alt=") {
            report(line_no, "image without alt text");
            problems += 1;
        }
    }
    // Starlight renders the frontmatter title as the page H1, so pages with
    // a title must not repeat it in the body.
    let expected = usize::from(!has_title);
    if h1_count != expected {
        report(
            1,
            &format!("expected {expected} H1 heading(s) in the body, found {h1_count}"),
        );
        problems += 1;
    }
    problems
}

/// Reports which public items are missing from the reference pages.
///
/// A pragmatic baseline: it scans `pub` items in the four crates and
/// checks each name appears somewhere under `sites/docs/.../reference/`.
/// Without `--check` it is report-only; `--check` fails while items are
/// missing (wire it into CI once the reference is complete).
fn docs_api(args: &[String]) -> ExitCode {
    let root = workspace_root();
    let check = args.iter().any(|a| a == "--check");
    let mut items: std::collections::BTreeMap<String, std::collections::BTreeSet<String>> =
        std::collections::BTreeMap::new();
    let crates_dir = root.join("crates");
    let mut crate_names: Vec<String> = match fs::read_dir(&crates_dir) {
        Ok(entries) => entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| p.join("Cargo.toml").is_file())
            .filter_map(|p| p.file_name().map(|n| n.to_string_lossy().to_string()))
            .collect(),
        Err(e) => {
            eprintln!("docs-api: read {}: {e}", crates_dir.display());
            return ExitCode::FAILURE;
        }
    };
    crate_names.sort();
    for krate in &crate_names {
        let mut names = std::collections::BTreeSet::new();
        let src = crates_dir.join(krate).join("src");
        if let Err(e) = collect_public_items(&src, &mut names) {
            eprintln!("docs-api: {krate}: {e}");
            return ExitCode::FAILURE;
        }
        items.insert(krate.clone(), names);
    }
    let reference_dir = root.join("sites/docs/src/content/docs/reference");
    let mut reference = String::new();
    if let Ok(entries) = fs::read_dir(&reference_dir) {
        let mut files: Vec<_> = entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| matches!(p.extension().and_then(|e| e.to_str()), Some("md" | "mdx")))
            .collect();
        files.sort();
        for file in files {
            if let Ok(text) = fs::read_to_string(&file) {
                reference.push_str(&text);
                reference.push('\n');
            }
        }
    }
    let mut missing_total = 0usize;
    for (krate, names) in &items {
        let missing: Vec<&String> = names
            .iter()
            .filter(|name| !contains_word(&reference, name))
            .collect();
        println!(
            "{krate}: {} public item(s), {} missing from the reference",
            names.len(),
            missing.len()
        );
        for name in &missing {
            println!("  - {name}");
        }
        missing_total += missing.len();
    }
    println!("docs-api: baseline missing-items count = {missing_total}");
    if check && missing_total > 0 {
        ExitCode::FAILURE
    } else {
        ExitCode::SUCCESS
    }
}

fn collect_public_items(
    dir: &Path,
    out: &mut std::collections::BTreeSet<String>,
) -> Result<(), String> {
    for entry in fs::read_dir(dir).map_err(|e| format!("read {}: {e}", dir.display()))? {
        let entry = entry.map_err(|e| e.to_string())?;
        let path = entry.path();
        if path.is_dir() {
            collect_public_items(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let text = fs::read_to_string(&path).map_err(|e| format!("{}: {e}", path.display()))?;
            for line in text.lines() {
                let line = line.trim_start();
                let Some(rest) = line.strip_prefix("pub ") else {
                    continue;
                };
                if rest.starts_with('(') || rest.starts_with("use ") {
                    continue;
                }
                for kind in [
                    "fn ", "struct ", "enum ", "trait ", "const ", "type ", "mod ",
                ] {
                    if let Some(after) = rest.strip_prefix(kind) {
                        let name: String = after
                            .chars()
                            .take_while(|c| c.is_alphanumeric() || *c == '_')
                            .collect();
                        if !name.is_empty() {
                            out.insert(name);
                        }
                        break;
                    }
                }
            }
        }
    }
    Ok(())
}

fn contains_word(haystack: &str, needle: &str) -> bool {
    let mut start = 0;
    while let Some(pos) = haystack[start..].find(needle) {
        let begin = start + pos;
        let end = begin + needle.len();
        let before_ok = haystack[..begin]
            .chars()
            .next_back()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        let after_ok = haystack[end..]
            .chars()
            .next()
            .is_none_or(|c| !(c.is_alphanumeric() || c == '_'));
        if before_ok && after_ok {
            return true;
        }
        start = end;
    }
    false
}

fn is_ignored(root: &Path, path: &str) -> bool {
    // `git check-ignore` only matches directories once they exist for
    // trailing patterns; test with a path under an existing-or-not docs dir
    // is unreliable, so also accept a positive match on any probe.
    let out = Command::new("git")
        .args(["check-ignore", "-q", path])
        .current_dir(root)
        .status();
    out.map(|s| s.success()).unwrap_or(false)
}

/// Crate names and derived identifiers for a project name.
///
/// The four published names are derived from one base name so a rename is
/// a single, mechanical substitution: `<name>`, `<name>-cpui`,
/// `<name>-build`, and `cargo-<short>`, where `<short>` drops a trailing
/// `-router` when present (`leaf-router` gives `cargo-leaf`).
#[derive(Debug, PartialEq, Eq)]
struct ProjectNames {
    core: String,
    adapter: String,
    build: String,
    cli: String,
    core_ident: String,
    adapter_ident: String,
    build_ident: String,
    title: String,
}

fn derive_names(base: &str) -> Result<ProjectNames, String> {
    let valid = !base.is_empty()
        && base.chars().next().is_some_and(|c| c.is_ascii_lowercase())
        && base
            .chars()
            .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == '-')
        && !base.ends_with('-')
        && !base.contains("--");
    if !valid {
        return Err(format!(
            "invalid project name \"{base}\" (expected kebab-case, e.g. fern-router)"
        ));
    }
    let short = base.strip_suffix("-router").unwrap_or(base);
    let ident = |name: &str| name.replace('-', "_");
    let title = base
        .split('-')
        .map(|part| {
            let mut chars = part.chars();
            match chars.next() {
                Some(first) => first.to_uppercase().collect::<String>() + chars.as_str(),
                None => String::new(),
            }
        })
        .collect::<Vec<String>>()
        .join(" ");
    let core_ident = ident(base);
    Ok(ProjectNames {
        adapter: format!("{base}-cpui"),
        build: format!("{base}-build"),
        cli: format!("cargo-{short}"),
        adapter_ident: format!("{core_ident}_cpui"),
        build_ident: format!("{core_ident}_build"),
        title,
        core: base.to_string(),
        core_ident,
    })
}

/// Ordered substitutions from the current names to the new ones.
///
/// Longer names come first so `leaf-router-cpui` is replaced before the
/// `leaf-router` prefix inside it.
fn rename_substitutions(names: &ProjectNames) -> Vec<(&'static str, String)> {
    vec![
        ("Leaf Router", names.title.clone()),
        ("leaf-router-cpui", names.adapter.clone()),
        ("leaf-router-build", names.build.clone()),
        ("cargo-leaf", names.cli.clone()),
        ("leaf-router", names.core.clone()),
        ("leaf_router_cpui", names.adapter_ident.clone()),
        ("leaf_router_build", names.build_ident.clone()),
        ("leaf_router", names.core_ident.clone()),
    ]
}

/// Rename the project under `root` to `base`, updating the workspace
/// manifest, crate manifests and sources, the example, the documentation
/// site configuration, and the README, then renaming the crate
/// directories. Returns the paths that were changed or renamed.
fn rename_in(root: &Path, base: &str) -> Result<Vec<String>, String> {
    let names = derive_names(base)?;
    let substitutions = rename_substitutions(&names);
    let mut changed = Vec::new();

    let mut files: Vec<PathBuf> = vec![
        root.join("Cargo.toml"),
        root.join("README.md"),
        root.join("sites/docs/src/site.config.ts"),
    ];
    collect_source_files(&root.join("crates"), &mut files);
    collect_source_files(&root.join("examples"), &mut files);

    for file in &files {
        if !file.is_file() {
            continue;
        }
        let text = fs::read_to_string(file).map_err(|e| format!("read {}: {e}", file.display()))?;
        let mut updated = text.clone();
        for (from, to) in &substitutions {
            updated = updated.replace(from, to);
        }
        if updated != text {
            fs::write(file, updated).map_err(|e| format!("write {}: {e}", file.display()))?;
            changed.push(file.display().to_string());
        }
    }

    // Rename crate directories last, after their contents are updated.
    for (old, new) in [
        ("leaf-router-cpui", &names.adapter),
        ("leaf-router-build", &names.build),
        ("leaf-router", &names.core),
        ("cargo-leaf", &names.cli),
    ] {
        if old == new.as_str() {
            continue;
        }
        let from = root.join("crates").join(old);
        let to = root.join("crates").join(new);
        if from.is_dir() {
            fs::rename(&from, &to)
                .map_err(|e| format!("rename {} -> {}: {e}", from.display(), to.display()))?;
            changed.push(format!("{} -> {}", from.display(), to.display()));
        }
    }
    Ok(changed)
}

/// Collect `.rs` and `Cargo.toml` files below `dir` (skipping build
/// output) for renaming.
fn collect_source_files(dir: &Path, out: &mut Vec<PathBuf>) {
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if path.file_name().is_some_and(|n| n == "target") {
                continue;
            }
            collect_source_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs")
            || path.file_name().is_some_and(|n| n == "Cargo.toml")
        {
            out.push(path);
        }
    }
}

fn rename_project(args: &[String]) -> ExitCode {
    let Some(base) = args.first() else {
        eprintln!("usage: cargo xtask rename <new-name>");
        return ExitCode::from(2);
    };
    match rename_in(&workspace_root(), base) {
        Ok(changed) => {
            for entry in &changed {
                println!("renamed: {entry}");
            }
            println!(
                "rename: project is now \"{base}\" ({} change(s))",
                changed.len()
            );
            ExitCode::SUCCESS
        }
        Err(message) => {
            eprintln!("rename: {message}");
            ExitCode::FAILURE
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(root: &Path, relative: &str, body: &str) {
        let path = root.join(relative);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(&path, body).unwrap();
    }

    #[test]
    fn rename_updates_names_imports_and_directories() {
        let root =
            std::env::temp_dir().join(format!("leaf-router-rename-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        write(
            &root,
            "Cargo.toml",
            "[workspace.metadata.leaf-router]\ncore = \"leaf-router\"\nadapter = \"leaf-router-cpui\"\nbuild = \"leaf-router-build\"\ncli = \"cargo-leaf\"\n\n[workspace.dependencies]\nleaf-router = { path = \"crates/leaf-router\" }\nleaf-router-cpui = { path = \"crates/leaf-router-cpui\" }\n",
        );
        write(
            &root,
            "crates/leaf-router-cpui/Cargo.toml",
            "[package]\nname = \"leaf-router-cpui\"\n\n[dependencies]\nleaf-router.workspace = true\n",
        );
        write(
            &root,
            "crates/leaf-router-cpui/src/lib.rs",
            "pub use leaf_router::Route;\n",
        );
        write(
            &root,
            "crates/cargo-leaf/Cargo.toml",
            "[package]\nname = \"cargo-leaf\"\n",
        );
        write(
            &root,
            "README.md",
            "# Leaf Router\n\nThe `leaf-router` crate.\n",
        );
        write(
            &root,
            "sites/docs/src/site.config.ts",
            "export const siteConfig = { name: 'Leaf Router', crates: { core: 'leaf-router', adapter: 'leaf-router-cpui' } };\n",
        );

        rename_in(&root, "fern-router").unwrap();

        let manifest = fs::read_to_string(root.join("Cargo.toml")).unwrap();
        assert!(manifest.contains("core = \"fern-router\""), "{manifest}");
        assert!(
            manifest.contains("fern-router-cpui = { path = \"crates/fern-router-cpui\" }"),
            "{manifest}"
        );
        assert!(
            root.join("crates/fern-router-cpui/Cargo.toml").exists(),
            "adapter directory must be renamed"
        );
        assert!(
            root.join("crates/cargo-fern/Cargo.toml").exists(),
            "CLI directory must be renamed"
        );
        let lib_rs = fs::read_to_string(root.join("crates/fern-router-cpui/src/lib.rs")).unwrap();
        assert_eq!(lib_rs, "pub use fern_router::Route;\n");
        let readme = fs::read_to_string(root.join("README.md")).unwrap();
        assert!(readme.starts_with("# Fern Router"), "{readme}");
        let site_config = fs::read_to_string(root.join("sites/docs/src/site.config.ts")).unwrap();
        assert!(site_config.contains("name: 'Fern Router'"), "{site_config}");
        assert!(site_config.contains("core: 'fern-router'"), "{site_config}");
        assert!(
            site_config.contains("adapter: 'fern-router-cpui'"),
            "{site_config}"
        );
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rename_rejects_invalid_names() {
        for bad in ["", "Fern", "-fern", "fern-", "fern--router", "fern_router"] {
            assert!(derive_names(bad).is_err(), "\"{bad}\" must be rejected");
        }
        let names = derive_names("fern").unwrap();
        assert_eq!(names.cli, "cargo-fern");
        assert_eq!(names.title, "Fern");
    }

    #[test]
    fn snippet_regions_extract_and_dedent() {
        let source = Path::new("fixture.rs");
        let text = "before\n    // docs:start sample\n        let x = 1;\n\n        let y = 2;\n    // docs:end sample\nafter\n";
        let regions = parse_regions(text, source).unwrap();
        assert_eq!(regions.len(), 1);
        assert_eq!(regions[0].0, "sample");
        assert_eq!(regions[0].1, "let x = 1;\n\nlet y = 2;\n");
    }

    #[test]
    fn snippet_regions_reject_malformed_markers() {
        let source = Path::new("fixture.rs");
        // Mismatched end marker.
        assert!(parse_regions("// docs:start a\nx\n// docs:end b\n", source).is_err());
        // End marker without a start.
        assert!(parse_regions("// docs:end a\n", source).is_err());
        // Unterminated region.
        assert!(parse_regions("// docs:start a\nx\n", source).is_err());
        // Nested start.
        assert!(
            parse_regions(
                "// docs:start a\n// docs:start b\n// docs:end b\n// docs:end a\n",
                source
            )
            .is_err()
        );
    }

    #[test]
    fn canary_version_parsing_and_ordering() {
        assert_eq!(
            parse_search_version("cpui = \"0.4.0\" # A cross-platform UI library\n"),
            Some("0.4.0".to_string())
        );
        assert_eq!(parse_search_version("other = \"9.9.9\"\n"), None);
        assert!(is_release_version("0.10.12"));
        assert!(!is_release_version("0.10"));
        assert!(!is_release_version("0.10.0-beta.1"));
        assert_eq!(
            compare_versions("0.10.0", "0.9.9"),
            std::cmp::Ordering::Greater
        );

        let root =
            std::env::temp_dir().join(format!("leaf-router-canary-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        write(
            &root,
            "compat/versions.toml",
            "cpui = \"0.9.9\"\ncpui = \"0.10.0\"\ncpui = \"git:dev\"\n",
        );
        let versions = tracked_cpui_versions(&root).unwrap();
        assert_eq!(versions, ["0.9.9", "0.10.0"]);
        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn ensure_size_project_seeds_from_tracked_sources() {
        let root = env::temp_dir().join(format!("leaf-xtask-size-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let source = root.join("compat/size-hello/src");
        fs::create_dir_all(&source).unwrap();
        fs::write(root.join("compat/size-hello/Cargo.toml"), "[package]\n").unwrap();
        fs::write(source.join("main.rs"), "fn main() {}\n").unwrap();

        let project = ensure_size_project(&root).unwrap();
        assert!(project.join("Cargo.toml").exists());
        assert!(project.join("src/main.rs").exists());
        // A second call reuses the seeded project instead of failing.
        let again = ensure_size_project(&root).unwrap();
        assert_eq!(project, again);
        let _ = fs::remove_dir_all(&root);
    }
}
