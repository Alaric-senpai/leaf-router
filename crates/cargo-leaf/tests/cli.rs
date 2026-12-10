//! Command-line interface tests: route listing, project checks,
//! and scaffolding of pages, layouts, and projects.

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, Output};

fn run(args: &[&str], cwd: &Path) -> Output {
    Command::new(env!("CARGO_BIN_EXE_cargo-leaf"))
        .args(args)
        .current_dir(cwd)
        .output()
        .expect("run cargo-leaf")
}

fn temp_project(label: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "leaf-router-cli-test-{label}-{}",
        std::process::id()
    ));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(dir.join("src/routes/about")).expect("create routes");
    fs::write(dir.join("src/routes/page.rs"), "pub fn page() {}\n").unwrap();
    fs::write(dir.join("src/routes/about/page.rs"), "pub fn page() {}\n").unwrap();
    fs::write(
        dir.join("src/routes/not_found.rs"),
        "pub fn not_found() {}\n",
    )
    .unwrap();
    dir
}

#[test]
fn routes_lists_pages_and_json() {
    let dir = temp_project("routes");
    let out = run(&["routes", "--routes-dir", "src/routes"], &dir);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("/about"), "output:\n{text}");
    assert!(text.contains("page.rs"), "output:\n{text}");

    let out = run(&["routes", "--routes-dir", "src/routes", "--json"], &dir);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("\"pattern\": \"/about\""), "json:\n{text}");
    assert!(text.contains("\"variant\": \"About\""), "json:\n{text}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_reports_missing_not_found() {
    let dir = temp_project("check");
    fs::remove_file(dir.join("src/routes/not_found.rs")).unwrap();
    let out = run(&["check", "--routes-dir", "src/routes"], &dir);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let text = String::from_utf8_lossy(&out.stdout);
    assert!(text.contains("not_found"), "output:\n{text}");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn check_fails_on_conflicting_routes() {
    let dir = temp_project("conflict");
    fs::create_dir_all(dir.join("src/routes/(a)/about")).unwrap();
    fs::write(
        dir.join("src/routes/(a)/about/page.rs"),
        "pub fn page() {}\n",
    )
    .unwrap();
    let out = run(&["check", "--routes-dir", "src/routes"], &dir);
    assert!(
        !out.status.success(),
        "expected failure, stdout: {}",
        String::from_utf8_lossy(&out.stdout)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn add_page_writes_stub_without_overwriting() {
    let dir = temp_project("add");
    let out = run(&["add", "page", "users/[id]"], &dir);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let page = dir.join("src/routes/users/[id]/page.rs");
    let body = fs::read_to_string(&page).expect("page stub written");
    assert!(body.contains("pub fn page("), "stub:\n{body}");
    assert!(
        body.contains("params.id"),
        "stub should use the route parameter:\n{body}"
    );

    fs::write(&page, "// custom content\n").unwrap();
    let out = run(&["add", "page", "users/[id]"], &dir);
    assert!(!out.status.success(), "second add must refuse to overwrite");
    assert_eq!(fs::read_to_string(&page).unwrap(), "// custom content\n");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn new_scaffolds_a_project() {
    let parent =
        std::env::temp_dir().join(format!("leaf-router-cli-test-new-{}", std::process::id()));
    let _ = fs::remove_dir_all(&parent);
    fs::create_dir_all(&parent).unwrap();
    let out = run(&["new", "demo-app"], &parent);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let project = parent.join("demo-app");
    for expected in [
        "Cargo.toml",
        "build.rs",
        "src/main.rs",
        "src/routes/page.rs",
        "src/routes/layout.rs",
        "src/routes/not_found.rs",
    ] {
        assert!(project.join(expected).exists(), "missing {expected}");
    }
    let manifest = fs::read_to_string(project.join("Cargo.toml")).unwrap();
    assert!(manifest.contains("leaf-router"), "manifest:\n{manifest}");
    assert!(manifest.contains("cpui"), "manifest:\n{manifest}");

    let out = run(&["new", "demo-app"], &parent);
    assert!(
        !out.status.success(),
        "second new must refuse an existing directory"
    );
    let _ = fs::remove_dir_all(&parent);
}

#[test]
fn cargo_invocation_prefix_is_accepted() {
    let dir = temp_project("prefix");
    let out = run(&["leaf", "routes", "--routes-dir", "src/routes"], &dir);
    assert!(
        out.status.success(),
        "stderr: {}",
        String::from_utf8_lossy(&out.stderr)
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn dev_reports_missing_cargo_watch() {
    // The development loop delegates to cargo-watch. When it is not
    // installed, the command must fail with install guidance instead of
    // starting anything. When it is installed, the command would start a
    // long-running watcher, so there is nothing safe to assert here.
    let watch_probe = std::process::Command::new("cargo")
        .args(["watch", "--version"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status();
    if matches!(watch_probe, Ok(status) if status.success()) {
        return;
    }
    let dir = temp_project("dev");
    let out = run(&["dev"], &dir);
    assert!(!out.status.success(), "dev must fail without cargo-watch");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        stderr.contains("cargo-watch"),
        "guidance must name cargo-watch, got: {stderr}"
    );
    let _ = fs::remove_dir_all(&dir);
}
