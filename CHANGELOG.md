# Changelog

All notable changes to this project are documented here.
Format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/);
entries that break compatibility start with `**Breaking**`.

## [Unreleased]

### Added

- Automated CPUI canary: the daily workflow detects the newest published
  CPUI release, tests that exact version, and creates or updates a
  version-specific issue when the check fails.
- CPUI 0.4.1, 0.4.2, and 0.4.3 added to the compatibility matrix; the
  adapter type-checks against 0.4.3 unchanged.
- Documentation machine-readability: the site build now generates
  `llms.txt` (page index) and `llms-full.txt` (full text) at the site
  root.
- A redesigned `README.md` with the tutorial-app screenshot, route-tree
  diagram, and a five-minute quick start.

- CPUI 0.4.0 added to the compatibility matrix; the adapter type-checks
  against it unchanged.

### Changed

- Releases are now triggered by pushing a `v<version>` tag for a commit
  on `main` instead of by merging into `main`, so documentation-only
  changes merge without starting a release.

### Added

- A redesigned `README.md` with the tutorial-app screenshot, route-tree
  diagram, and a five-minute quick start.

## [0.1.0] - 2026-12-12

### Added

- Repository foundation: a workspace with four crates (`leaf-router`,`leaf-router-cpui`, `leaf-router-build`, `cargo-leaf`), `cargo xtask`
  helpers, verified CPUI capability and version tables under `compat/`,
  CI workflows, and the documentation site under `sites/docs/`.
- Branch-based release workflow: development lands on `dev`, and
  merging `dev` into `main` publishes all four crates to crates.io
  and creates a GitHub release.
- Core crate (`leaf-router`): `Location` with strict path
  normalization and percent-decoding, `SearchParams`, `History`, queued
  `Nav` intents, `Router` with guard application (max 8 redirect hops),
  the `Route` trait, and the `include_routes!{}` macro. Zero
  dependencies, no unsafe code.
- Scanner and code generation (`leaf-router-build`): a file-based
  route scanner (static, `[dynamic]`, `[...catch-all]`,
  `[[...optional catch-all]]`, `(groups)`, `_private` folders, nested
  `layout.rs` chains) with typed conflict detection, and code
  generation for the `Route` enum, `parse`/`path`/`param_map`, and a
  `render` dispatcher with per-route `ui.key` scoping.
- Route and layout state: scoped `State<T>` handles. Route state
  resets when navigating to a different route or parameters, is
  remounted by refresh, and can be carried across a navigation with
  keep-state intents; layout state persists while its scope is
  retained.
- Navigation hooks (`leaf-router-cpui`): scoped access to the current
  pathname, route parameters, search parameters, selected layout
  segment, navigation state, and route and layout state during
  rendering. Hooks return `None` outside a rendering scope.
- Link widget and back/forward input (`leaf-router-cpui`): a `Link<R>` widget
  with push, replace, keep-state, exact-active, and new-window options that queues navigation
  through the hook scope and highlights the active route; `poll_back_forward` queues back and
  forward intents from platform input where available.
- Multiple windows: `WindowRouters` keeps an independent router per
  CPUI window, `open_in_new_window` opens a route in a new window
  without navigating the current one, and a `Link` with
  `.new_window()` opens its target on a modified click. Single-window
  platforms ignore the request and keep the current window.
- Route guards and page titles: a root `guard.rs` can allow or redirect
  navigations through the generated `guard` function, and a
  `pub const TITLE` in a page sets the window title when the page renders.
- Scroll restoration: a scroll offset is stored for every history entry
  (`Router::current_scroll_offset` / `set_current_scroll_offset`), survives
  back and forward navigation, and can be read back and reapplied through
  `leaf_router_cpui::scroll_offset` and `restore_scroll` where the CPUI
  version supports it.
- Command-line tool (`cargo leaf`): `new` scaffolds an application,
  `add page|layout|not-found` writes route file stubs without overwriting
  existing files, `routes` prints the route tree (optionally as JSON), and
  `check` validates a routes directory and reports missing or unrecognized
  files.
- Example application (`examples/hello`): the tutorial app. A topbar,
  collapsible sidebar, and a live router inspector frame every screen,
  and the routes exercise the full surface: layouts, dynamic segments,
  catch-all and optional catch-all routes, route and layout state,
  search parameters, guards with sign-in, scroll restoration, links
  that open new windows, and a not-found page.
- Workspace automation: `cargo xtask size` reports a release binary's
  size against the measured CPUI hello-example baseline and enforces a
  10% growth budget, and `cargo xtask release-check` runs formatting,
  clippy, tests, documentation-link checks, the CPUI compatibility
  matrix, and the size budget as a single release gate.
- Property tests for the core crate: arbitrary input never panics the
  parsers, locations and search parameters round-trip through their
  serialized forms, and history respects its capacity.
- Development loop and benchmarks: `cargo leaf dev` rebuilds and reruns
  the application on file changes through the optional `cargo-watch`
  tool, `cargo xtask rename <name>` renames the crates, imports,
  documentation constants, and README in one pass, and criterion
  benchmarks cover location parsing, URL rendering, search-parameter
  parsing, and navigation application in the core crate.
- Multiple windows example (`examples/multi-window`): a runnable app with
  one independent router per window. Each window shows its own router
  inspector, links open their target in a new window on a modified click,
  and per-window route state proves the windows do not share navigation
  state.
- Documentation snippets: code samples on the documentation site are
  generated from marked regions in the crate and example sources by
  `cargo xtask docs-snippets`, committed to the repository, and verified
  against the sources in CI.
- Documentation screenshots: `cargo xtask screenshots` renders the hello
  example offscreen and writes PNG images of its home and about pages,
  so the pictures on the documentation site are generated rather than
  captured by hand.

### Fixed

- **Breaking**: clicking a `Link` while the examples' frame wiring was
  used panicked because the navigation queue was already borrowed for the
  duration of rendering. The queue is now interior-mutable and shared by
  reference (`Rc<Nav>`), so pages, links, and hooks queue intents during
  the same render without conflicting borrows. Page and layout signatures
  take `nav: &Nav` instead of `&mut Nav`, `Router::apply` takes `&Nav`,
  and application wiring simplifies to `Rc::new(Nav::new())` passed
  directly to `render` and `apply`.
- The `cargo xtask compat` harness now reads resolved CPUI versions
  from `Cargo.lock` instead of parsing `cargo tree` text output, whose
  package format varies between Cargo releases (a failed parse had
  failed every compatibility leg). CPUI 0.3.0 is now part of the
  tested matrix; the adapter type-checks against it unchanged.

### Changed

- Both example applications were reworked into a consistent, readable
  application shell: a toolbar, a full-height grouped sidebar with active
  route highlighting, a lightly tinted content area, and a scrollable
  inspector that reports live router state without clipping. The home
  hero no longer wraps into fragments, section labels are quiet, and
  accent color is reserved for active navigation and status.
- **Breaking**: `leaf-router-cpui` no longer re-exports CPUI types.
  Applications name `cpui::Ui` (and related types from their own `cpui`
  dependency) in page, layout, and not-found signatures, and generated
  `render` signatures follow suit. Keeping a single, direct dependency
  on the application's chosen CPUI version preserves full editor
  navigation (definitions, references, hover) into CPUI sources.
