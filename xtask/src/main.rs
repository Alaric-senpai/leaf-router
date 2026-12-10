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
        Some("rename") => {
            eprintln!("xtask rename: not implemented yet");
            ExitCode::from(2)
        }
        Some("compat") => compat_harness(&args[1..]),
        Some("size") => size_check(&args[1..]),
        Some("release-check") => release_check(&args[1..]),
        Some("docs-snippets") => {
            eprintln!("xtask docs-snippets: not implemented yet");
            ExitCode::from(2)
        }
        Some("screenshots") => {
            eprintln!("xtask screenshots: not implemented yet");
            ExitCode::from(2)
        }
        _ => {
            eprintln!(
                "usage: cargo xtask <ai-docs-init|docs-check|rename|compat|size|release-check|docs-snippets|screenshots>"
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
    let expected_ignored = ["docs", "docs/PROGRESS.md"];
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
    // creates and checks the notebook) is exempt by definition.
    let tracked = Command::new("git")
        .args(["ls-files"])
        .current_dir(&root)
        .output();
    if let Ok(out) = tracked {
        if out.status.success() {
            let files = String::from_utf8_lossy(&out.stdout);
            for file in files.lines() {
                if file == "AGENTS.md" || file.starts_with("xtask/") {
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

/// Compatibility harness: for each CPUI version, generate a throwaway
/// project under `compat/.work/hello-<v>` that depends on the local
/// `leaf-router-cpui` and pins `cpui` precisely, then `cargo check` it
/// and assert exactly one `cpui` version is in the tree.
/// Usage: `cargo xtask compat [0.1.3 ...]` (`--canary` is accepted;
/// `git:dev` is exercised by the canary workflow, not here).
fn compat_harness(args: &[String]) -> ExitCode {
    let root = workspace_root();
    let explicit: Vec<&str> = args
        .iter()
        .map(String::as_str)
        .filter(|a| *a != "--canary")
        .collect();
    let versions: Vec<String> = if explicit.is_empty() {
        ["0.1.3", "0.1.4", "0.2.0", "0.2.1"]
            .iter()
            .map(|s| s.to_string())
            .collect()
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

/// Unique `cpui` versions in a project's `cargo tree` output.
fn cpui_versions(dir: &Path) -> std::collections::BTreeSet<String> {
    let mut found = std::collections::BTreeSet::new();
    let tree = Command::new("cargo")
        .args(["tree", "--format", "{p}"])
        .current_dir(dir)
        .output();
    if let Ok(out) = tree {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let line = line.trim().trim_start_matches(['├', '└', '─', ' ']);
            if let Some(rest) = line.strip_prefix("cpui v") {
                let v: String = rest
                    .chars()
                    .take_while(|c| c.is_ascii_digit() || *c == '.')
                    .collect();
                found.insert(v);
            }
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

/// Report the size of a release binary against the hello-example
/// baseline. Usage: `cargo xtask size [path-to-binary]`. Without an
/// argument, the reference project under `compat/.work/size-hello-0.2.1`
/// is built if its binary is missing.
fn size_check(args: &[String]) -> ExitCode {
    let root = workspace_root();
    let project = root.join("compat/.work/size-hello-0.2.1");
    let binary = match args.first() {
        Some(path) => PathBuf::from(path),
        None => project.join("target/release/size-hello"),
    };
    if args.is_empty() && !binary.exists() && project.join("Cargo.toml").exists() {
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
