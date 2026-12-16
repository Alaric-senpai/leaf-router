# Documentation guidelines: Leaf Router

How to build and maintain the official documentation at `sites/docs/` (Astro Starlight, deployed at <https://leaf-router.vercel.app>). Written for AI coding agents and human contributors. It extends `AGENTS.md` (§13 there) and never contradicts it; where they differ, `AGENTS.md` wins and this file must be fixed.

> **Location and tracking.** This file is **tracked**, at `sites/docs/GUIDELINES.md`. It sits outside `src/content/`, so Starlight does not publish it. Agent working notes (audits, plans, decisions, progress logs) go in the **untracked** root `docs/` notebook defined in `AGENTS.md`. Never put them here, and never reference `docs/` from any tracked file.

---

## 0. Read this first

1. **Current state.** The site exists and is structurally sound: a Starlight site with a landing page, Introduction, Quick start, Installation, 11 concept pages, 8 guides, 8 reference pages, 3 compatibility pages and 5 project pages. The audit that produced this file found that:
   - The **API reference is the weakest area**: the Core API page is a set of method tables with no per-item examples, no "since" versions, no panic or error notes per method, no complexity or allocation notes, and no links to source or docs.rs.
   - **Guides are fragmentary**: for example the sidebar guide shows code excerpts without file paths and without a complete runnable project.
   - **Whole pages are missing**: examples gallery, cookbook, glossary, roadmap, performance, security, comparison with alternatives, per-release migration guides, getting help.
   - **Spelling is mixed** (US "organized" next to UK "licence"). The decision is **US English** (see §3.3).
   - Only 3 pages were sampled in the audit. Phase A below starts with a full audit of every page.
2. **Priority order** (decided by the maintainer): **(1) API reference depth**, (2) guides and examples, (3) missing pages, (4) site mechanics and polish.
3. **Versioning decision:** docs track the **latest release only** for now. Do not add a version switcher. Revisit when the first breaking minor ships (see §12.4).
4. Work in the phases in §15. Do not start a later phase's exit criteria before the earlier phase is done, except for the small fixes listed under "Always allowed".

---

## 1. Non-negotiable rules

1. **Every code block is verified.** Runnable snippets are extracted from compiled example crates (§9). Blocks that cannot compile carry an explicit marker and a reason. No hand-typed Rust in published pages unless marked.
2. **Every public item is documented** on the site with its own anchor, signature, behavior, errors, an example, and "since" version (§7). Nothing public may be missing; CI enforces this (§11).
3. **No invented behavior.** State only what the code and tests do. When unsure, read the source and the tests, or run the example. Do not describe planned features as available; label them **Planned** with a milestone (§13.6).
4. **US English everywhere** (§3.3), including code comments in examples, error text, and frontmatter.
5. **One source of truth per fact.** Error messages, version numbers, constants, capability tables and CLI help text are generated or imported, never retyped (§10).
6. **Nothing published, deployed, tagged, or pushed** without the maintainer asking. Local builds and preview deployments requested by the maintainer are fine.
7. **No tracked file may reference the untracked `docs/` notebook.** If knowledge from the notebook matters to readers, rewrite it here (as a Design note, FAQ entry, or Concept).
8. **Never ignore `sites/docs/`.** The root `.gitignore` must contain `/docs/` (anchored). Verify with `git check-ignore -v sites/docs/astro.config.mjs` (must **not** match).
9. **Accessibility is a requirement**, not polish (§11.5).
10. **Do not copy text from CPUI's documentation or other projects.** Link to it. Paraphrase only when needed, in your own words.
11. **Unofficial notice stays** on the landing page, in the footer, and on its own page. CPUI is named descriptively only.
12. **Honest limits.** If a feature has a sharp edge (a version-gated capability, an allocation on navigation, a panic in debug), the page says so plainly, near the top.

### Always allowed (any time)
Typo fixes, broken-link fixes, adding a missing alt text, tightening a sentence, fixing a stale version number, adding a missing `See also`.

---

## 2. Audience and goals

| Reader | Needs | Primary pages |
|---|---|---|
| **Evaluator** (is this for me?) | What it is and is not, what it costs, how it compares, who uses it, maturity | Landing, Introduction, Comparison, Roadmap, Compatibility |
| **New adopter** | A working app in minutes, copy-paste that compiles | Quick start, Installation, Examples |
| **Daily user** | Exact behavior, signatures, gotchas, recipes | Reference, Cookbook, Concepts |
| **Upgrader** | What changed, how to migrate, what breaks | Changelog, Upgrade guides, Version matrix |
| **Debugger** | Why it failed and how to fix it | Errors and diagnostics, Troubleshooting, FAQ |
| **Contributor / maintainer** | How the pieces fit, how to test, how to release | Design notes, Contributing, Architecture |
| **AI assistant reading the site** | Clean, complete, machine-friendly text | `llms.txt`, reference pages, consistent terminology |

**Success looks like:** a Rust developer who has never used the router can finish the quick start in under 10 minutes without asking anyone; an experienced user can find any public item and its exact contract in two clicks or one search; every error message a user can hit is searchable and explained.

**Assumed knowledge:** basic Rust and Cargo, and basic CPUI use (a window and an `App`). Do not assume Next.js knowledge; mention it as an analogy only (the landing page already does this well).

---

## 3. Voice, style and terminology

### 3.1 Voice
- Second person ("you"), present tense, active voice, short sentences. One idea per paragraph.
- Direct and calm. No hype, no filler ("simply", "just", "easily", "obviously", "of course", "blazing fast"). No emojis in prose.
- Explain the **why** in Concepts, the **how** in Guides, the **exactly what** in Reference. Do not mix modes on one page; link between them.
- Be honest about trade-offs and limits. Prefer "does not" to euphemism.

### 3.2 Formatting
- Headings in **sentence case** ("Navigation intents", not "Navigation Intents"). One H1 per page (the title); H2/H3 only, H4 sparingly.
- Identifiers, paths, flags, and file names in `code font`. Folder names in `code font` with a trailing slash (`src/routes/`).
- Lists: parallel structure, no more than about 7 items before grouping. Tables for comparisons and parameter lists; prose for reasoning.
- Admonitions (Starlight asides): `note` for context, `tip` for shortcuts, `caution` for sharp edges, `danger` for data loss or security. Use sparingly: at most two per screen.
- Every page opens with a **one-sentence summary** (also used as the frontmatter `description`, 50 to 160 characters), then the minimal example or key fact, then details, then **See also**.
- Link on first mention in a section, using descriptive link text ("see Guards and redirects"), never "click here".
- Dates: ISO (`2026-12-10`). Numbers: write units ("2 KB", "8 redirect hops"). Use the Oxford comma.

### 3.3 US English
Use US spelling and punctuation everywhere. Fix existing occurrences during Phase A.

| Use | Avoid |
|---|---|
| license (noun and verb) | licence |
| behavior | behaviour |
| color, colorize | colour |
| organize, normalize, serialize, initialize | organise, normalise, etc. |
| canceled, labeled, modeled | cancelled, labelled, modelled |
| center | centre |
| analyze | analyse |
| gray | grey |
| artifact | artefact |
| catalog | catalogue |
| program (software) | programme |

Run `cargo xtask docs-lint` (or the configured spell check with a US dictionary and a project word list in `sites/docs/.cspell/words.txt`) in CI. The word list holds identifiers and project terms (CPUI, Starlight, `leaf_router`, etc.).

### 3.4 Terminology (use these words consistently)
Decide each term once, record it in the **Glossary** (§13.3), and do not vary it.

| Term | Definition | Do not say |
|---|---|---|
| **route** | a URL pattern plus the page that renders it | "screen" in reference text (the landing page may say "screens" as a friendly synonym, once) |
| **page** | the `page.rs` function that draws a route's content | "view", "component" |
| **layout** | the `layout.rs` function that wraps pages below it | "shell", "wrapper" (except in a guide title) |
| **segment** | one path component between slashes | "part", "chunk" |
| **params** | values extracted from dynamic segments | "variables" |
| **search params** | the query string pairs (`?a=1`) | "query params" (acceptable only once as a synonym) |
| **navigation intent** | a queued request (`push`, `replace`, `back`, ...) in `Nav` | "event", "action" (CPUI actions are a different thing) |
| **mounted** | rendered in the current route tree | "active" (used for Link styling only) |
| **route state / layout state** | handles from `use_route_state` / `use_layout_state` | "component state" |
| **app state** | your `AppState`, owned by you | "global state" |
| **generation** | the counter bumped on every applied change | "version" |
| **capability** | one CPUI API the adapter depends on | "feature" (Cargo features are different) |
| **adapter** | `leaf-router-cpui` | "plugin", "integration" |

When CPUI's own terms apply (frame, `Ui`, `App`, widget, response), use them exactly and link to the CPUI guide.

---

## 4. Page types and templates

Every page is exactly one type. Copy the template from `sites/docs/templates/` (create them in Phase A) and fill every section. Delete a section only if it genuinely does not apply, and then say why in a source comment.

### 4.1 Concept page (explanation)
Frontmatter: `title`, `description`, `sidebar.order`. Sections:
1. **Summary** (1 to 2 sentences).
2. **Minimal example** (compiled snippet with file path title) and what it does.
3. **How it works** (the model, with a diagram when it helps).
4. **Rules and edge cases** (table or list: input, result).
5. **Common mistakes** (what goes wrong and the fix).
6. **Performance and allocation notes** if relevant.
7. **See also** (Reference entries, Guides, Design notes).

### 4.2 Guide / how-to page (task)
1. **Goal and outcome** ("By the end you will have X"; include a screenshot or output).
2. **Prerequisites** (versions, earlier guides).
3. **Steps** (numbered; every step has code or a command and the expected result).
4. **Complete source** (collapsible or link to the example crate; must compile).
5. **Verify** (how to check it works, including a test using `Offscreen` when relevant).
6. **Troubleshooting** (3 to 5 likely problems).
7. **Next steps / See also**.

### 4.3 Reference item (see §7 for the full contract)
Signature, description, parameters, returns, errors, panics, allocation, complexity, example, edge cases, since, stability, capability needed, related.

### 4.4 Error entry (see §8)
Exact message, when it happens, cause, fix, example that triggers it, since.

### 4.5 Recipe (cookbook)
Problem, solution (complete code), how it works (3 to 5 sentences), variations, caveats, links. Under 150 lines of code each.

### 4.6 Example page (gallery)
Screenshot, what it demonstrates, features used, how to run it, file tree, link to source, key snippets with explanation.

### 4.7 Design note (explanation, project level)
Context, decision, alternatives considered, consequences, status. Mirrors the public part of a decision record from the notebook; never links to it.

### 4.8 Release / upgrade note
Version, date, summary, **Breaking** items with before/after code, deprecations with replacement, new features with links, minimum CPUI and Rust versions, known issues.

---

## 5. Target information architecture

Keep the existing sections and order. Items marked **NEW** are missing today. Page slugs are lowercase kebab-case and **stable**; renaming a slug requires a redirect (§12.3).

```
Start here
  introduction · quick-start · installation
  examples (NEW)                         gallery, one page per example
  comparison (NEW)                       vs hand-written enum router, vs other Rust routers, when not to use
Concepts
  file-based-routing · dynamic-and-catch-all · layouts · navigation
  search-params · hooks · state · guards-and-redirects
  scroll-restoration · multiple-windows · immediate-mode
  how-it-works (NEW)                     build script → generated code → render loop, with diagram
  performance (NEW)                      allocation rules, benchmarks, size cost
  security (NEW)                         untrusted paths, limits, fuzzing, reporting
  accessibility (NEW)                    Link semantics, keyboard navigation
Guides
  migrating-enum-router · sidebar-app · tabs-sub-navigation · initial-path
  persisting-history · titles-i18n-theming · testing-offscreen · packaging
  authentication-flow (NEW)              guard + redirect after login
  breadcrumbs (NEW)                      layout segments and hooks
  pagination-with-search-params (NEW)
  not-found-pages (NEW)
  multi-window-apps (NEW)
  upgrading (NEW)                        index of per-release upgrade notes
Cookbook (NEW)                           index + recipes (§13.2)
Reference
  route-file-conventions · generated-code · core-api · cpui-adapter
  build-crate · cli · configuration · errors-and-diagnostics
  hooks-reference (NEW)                  every hook, one section each
  link-widget (NEW)                      every builder method
  cargo-features (NEW)                   every feature flag, default, effect
  environment-variables (NEW)
  limits-and-constants (NEW)             MAX_* values and where enforced
  glossary (NEW)
Compatibility
  version-matrix · how-maintained · capability-fallbacks
  tested-platforms (NEW)                 OS and target matrix
Project
  roadmap (NEW) · design-notes · changelog · faq · troubleshooting (NEW, split from FAQ)
  getting-help (NEW) · contributing · unofficial-notice · license (NEW)
```

Sidebar rules: sections as above; collapse **Cookbook** and **Examples** groups by default; keep each group under about 12 entries (split otherwise); `sidebar.order` is explicit on every page; use `badge` for **New**, **Planned**, **Deprecated**.

---

## 6. Reference philosophy

The reference answers one question: **"What exactly happens if I call this?"** It is exhaustive, precise, boring on purpose, and fully linkable.

- **Every public item** in `leaf-router`, `leaf-router-cpui`, `leaf-router-build`, and `cargo-leaf` has its own heading (so it gets an anchor, appears in the on-this-page TOC, and is found by search). Tables are welcome as **indexes at the top** of a page, but a table row is never the only documentation of a non-trivial item.
- **Reference is not a tutorial.** Keep prose short; link to the Concept for the why.
- **Prefer facts that can be checked:** limits, defaults, complexity, allocation behavior, which CPUI capability is required, which tests cover it.
- **Link outward:** each page links to docs.rs (`https://docs.rs/<crate>/<version>/<crate_path>/...`) and to the source line on GitHub. Generated by `cargo xtask docs-api` so links cannot rot (§10.3).
- **Link inward:** every mention of another public item is a link to its section.

---

## 7. Per-item contract (the depth standard)

Every public **type, trait, function, method, macro, constant, enum variant, feature flag, CLI command, configuration option, environment variable, and generated item** uses the template below. This is the main deliverable of Phase B.

### 7.1 Template for a function or method

````markdown
### `Nav::push_path`

`pub fn push_path(&self, path: &str) -> Result<(), RouteError>`

Queues a navigation to `path`. The path is parsed and normalized immediately;
nothing changes until the router applies the queue after the frame.

**Parameters**

| Name | Type | Description |
|---|---|---|
| `path` | `&str` | Path with optional `?search` and `#hash`. Untrusted input is fine. |

**Returns** `Ok(())` when the intent was queued. On `Err`, nothing was queued.

**Errors**

| Variant | When |
|---|---|
| `RouteError::PathTooLong` | encoded path longer than `MAX_PATH_BYTES` (2048) |
| `RouteError::InvalidSegment` | a segment is `.` or `..` or contains a forbidden byte |

**Panics** Never.

**Behavior**
- Last intent wins within a frame; an earlier queued intent is replaced.
- Pushing the current location is ignored when applied.
- Allocation: allocates the parsed `Location` (once per call, not per frame).

**Example**

```rust title="src/routes/page.rs" {4}
// docs:include nav-push-path
```

**Edge cases** Trailing slash is stripped; `//a///b` becomes `/a/b`; percent-encoded
slashes (`%2F`) stay inside the segment.

**Since** 0.1.0 · **Stability** stable · **Needs** core only (no CPUI capability)

**See also** [`Nav::push`](#navpush), [Navigation](/concepts/navigation/), [RouteError](#routeerror)
````

### 7.2 Required fields, by item kind

| Item kind | Required fields |
|---|---|
| **Type (struct/enum)** | purpose, fields or variants (each with meaning), derives and trait impls (`Clone`, `Eq`, `Default`, `Debug`, `non_exhaustive`), invariants, construction methods, example, since, stability |
| **Enum variant** | when produced, payload meaning, how to handle it |
| **Trait** | contract in prose, required vs provided methods, invariants implementers must keep (for `Route`: `parse` and `path` round-trip), a minimal hand-written implementation, who implements it (generated code vs you), since |
| **Function / method** | signature, params, returns, errors, panics, behavior, allocation, example, edge cases, since, stability, needs |
| **Macro** | invocation forms, where it must appear (crate scope), what it expands to, example, failure modes |
| **Constant** | value, unit, where enforced, what happens at the limit, can it be changed |
| **Cargo feature** | default or not, what it enables, which CPUI capability it relies on, cost (binary size, dependencies), since |
| **CLI command** | synopsis, every flag and argument (type, default, effect), exit codes, files created or changed, example session with real output, errors |
| **Config option** (`Builder`) | name, type, default, effect on generated code, example, validation errors |
| **Env variable** | name, values, default, precedence versus other settings, when read (build time or run time) |
| **Generated item** | what generates it, shape (a short excerpt), where it lives, how to read it, stability promise (usually "do not depend on its exact text") |
| **Hook** | signature, when it may be called, what it returns when called outside a render scope, borrow rules, allocation, state lifetime, example |

### 7.3 Per-claim rules
- **Behavior statements must be traceable.** Each non-obvious claim links (in a source comment, not visible) to the test that proves it, using `<!-- test: crate::module::test_name -->`. CI checks the test exists.
- **Examples compile.** Use `docs:include <name>` markers resolved by `cargo xtask docs-snippets` (§9).
- **Show the output** when it is small and deterministic (a returned string, a printed route tree).
- **Complexity and allocation** are stated for every function on the hot path: O(segments) for parsing, "no allocation" for hooks that return borrows, "allocates once per navigation" where true. Numbers come from the benchmarks and the allocator test; do not guess.
- **Since versions** come from `compat/since.toml` (generated from git tags and the changelog). Never write a version by hand.
- **Stability labels:** `stable`, `unstable` (may change in a minor), `deprecated` (with replacement and removal target), `internal` (not documented; it should not be public).

---

## 8. Reference inventory (what must exist)

The audit saw the Core API page; the other crate pages were not sampled and must be audited in Phase A. This inventory is the **minimum**; the generated check in §10.3 is the authority.

### 8.1 `leaf-router` (core)
Constants (`MAX_PATH_BYTES`, `MAX_SEGMENTS`, `MAX_SEARCH_BYTES`, `MAX_GUARD_REDIRECTS`) · `include_routes!` · `Location` (`parse`, `from_parts`, `path`, `search`, `hash`, `search_params`, `segments`, `to_url_string`, `Default`, equality rules) · `SearchParams` (`parse`, `get`, `get_all`, `has`, `iter`, `len`, `is_empty`, `set`, `remove`, `to_query_string`, encoding and decoding rules) · `ParamValue` (`One`, `Many`, `first`, `all`) · `ParamMap` (`from_pairs`, `get`, `get_str`, `get_all`, `iter`, `len`, `is_empty`) · `Route` trait (`parse`, `path`, `not_found`, `href`, `param_map`, round-trip law) · `History` (every method, capacity rules, scroll offsets, persistence pair) · `Nav` (every queueing method, last-intent-wins, `take_new_window_location`, `has_pending`, `clear`) · `GuardDecision` · `Router<R>` (every method) · `State<T>` and `StateStore` · `RouteError` (every variant).

### 8.2 `leaf-router-cpui` (adapter)
`Link` (constructor, every builder method such as `replace`, `keep_state`, `exact`, active styling) · `with_scope` and the render glue · every hook (`use_router`, `use_pathname`, `use_params`, `use_search_params`, `use_selected_layout_segment`, `use_selected_layout_segments`, `use_is_navigating`, `use_route_state`, `use_layout_state`) · scroll restoration helpers · multi-window helpers · title handling (`TITLE`) · the `compat` behavior per capability · every Cargo feature · re-exports.

### 8.3 `leaf-router-build`
`Builder` (every option: routes dir, state type, trailing slash policy, etc.) · `build()` result and error types · scanner rules (file recognition, `_private`, groups, symlink policy) · conflict detection rules · diagnostics emitted (`cargo:warning=` text) · what files are written to `OUT_DIR`.

### 8.4 `cargo-leaf` (CLI)
`new`, `add` (each kind), `routes` (`--json` schema), `check`, `dev` (if shipped) with synopsis, flags, exit codes and sample output captured by `cargo xtask docs-cli` from the real binary (so help text cannot drift).

### 8.5 Cross-cutting reference pages
- **Route file conventions:** the exact grammar (folder syntax, file names, signatures per file kind), priority rules and conflict examples with the exact build error text.
- **Generated code:** an annotated excerpt of a real generated file (regenerated from a fixture by `docs-snippets`), the `Route` enum shape, `parse`/`path`/`href`, `render`, module naming rules for brackets and groups.
- **Configuration:** a single table of every setting across crates, with precedence (env override, builder, default).
- **Limits and constants:** one page listing every limit with the error it triggers.
- **Cargo features:** one table, each linked to its section.
- **Environment variables:** one table.

### 8.6 Errors and diagnostics (the error index)
Every build error, runtime `RouteError`, and CLI error has a section titled with its **exact message** (or a stable code if codes are introduced). Each entry has:

````markdown
### Conflicting routes: `/pricing`

> `error: routes "src/routes/(a)/pricing/page.rs" and "src/routes/(b)/pricing/page.rs" both resolve to "/pricing"`

**When it happens** Two `page.rs` files map to the same URL, usually through different groups.
**Cause** Group folders `(a)` and `(b)` do not add URL segments.
**Fix** Rename one folder, or move one page under a real segment.
**Reproduce** `tests/fixtures/conflict-groups/` (linked).
**Since** 0.1.0
````

The message text in the docs is **generated from the same constants as the code** or checked by a test (§10.2). If a message changes, the docs build fails until the entry is updated.


---

## 9. Examples, snippets and screenshots

### 9.1 Example crates (source of every snippet)
Examples live in the repo's `examples/` workspace members, each a runnable CPUI app. Required set (create or complete in Phase C):

| Example | Demonstrates | Used by |
|---|---|---|
| `hello` | the smallest possible app: index, about, one link | Quick start, landing page |
| `dynamic-params` | `[id]`, catch-all, optional catch-all, typed `Params` | Dynamic and catch-all |
| `nested-layouts` | root, group, and nested layouts, layout state | Layouts, Sidebar guide |
| `search-params` | read, set, remove, round trip, pagination | Search params, Pagination guide |
| `guard-redirect` | guard, login redirect, redirect loop limit | Guards, Authentication guide |
| `scroll-restore` | per-entry scroll offsets, Back returns to position | Scroll restoration |
| `multi-window` | per-window routers, open in new window, single-window fallback | Multiple windows |
| `sidebar-app` | the full shell with active links and collapsible sidebar | Sidebar guide |
| `persist-history` | `to_paths` and `from_paths` saved between runs | Persisting history |
| `testing` | `Offscreen` navigation tests | Testing guide |
| `not-found` | custom not-found page and `nav.not_found()` | Not-found guide |

Each example has a `README.md` (what it shows, how to run, file tree), builds in CI against **0.1.3 and latest CPUI** through the compat harness, and has a screenshot generated by `cargo xtask screenshots`.

### 9.2 Snippet extraction
- In example sources, mark regions: `// docs:start <name>` and `// docs:end <name>`. Names are unique and kebab-case (`nav-push-path`).
- `cargo xtask docs-snippets` extracts every region into `sites/docs/src/content/snippets/<name>.rs` (decision D-012: commit these so the site builds without Rust; CI fails if committed copies are stale).
- Pages embed snippets (Expressive Code / `?raw` imports or a small `<Snippet name="..." />` component) so there is exactly one copy.
- **Hidden lines:** lines marked `// docs:hide` compile but are not shown (imports needed to compile, test scaffolding). Show imports that teach something.
- Blocks that cannot compile (pseudo-code, partial excerpts, error output) use the marker `ignore` plus a `reason`; CI lists all of them and the count must not grow without review.

### 9.3 Code block formatting
- **Always add a file path title:** ` ```rust title="src/routes/users/[id]/page.rs" `. Shell commands use ` ```bash ` with no prompt characters unless output follows, in which case prefix commands with `$ `.
- Highlight the lines being discussed: ` {3,7-9} `. Use `ins`/`del` for diffs when showing a change to an existing file.
- Show **Cargo.toml** and **build.rs** whenever setup matters, in tabs: `Cargo.toml` | `build.rs` | `src/main.rs`.
- Use tabs for real alternatives only (for example "CPUI 0.1.x" versus "0.2.x" when code differs; OS-specific commands).
- Max about 40 lines per block; split or link to the full file otherwise.
- Every block that produces output shows the output in a second block labeled "Output".
- No `...` inside runnable code. Elide with a comment such as `// other routes omitted` only in `ignore` blocks.
- Use realistic names (`UserProfile`, `settings`), not `foo`/`bar`.

### 9.4 Rewrite standard for guides
Every guide (all 8 existing plus the new ones) must:
1. State the outcome with a screenshot.
2. Start from a **complete, minimal project** (file tree first), not from fragments.
3. Add code in the order the reader would type it, each step compiling.
4. End with the **complete source** (link and collapsible block) and a **Verify** step, preferably a headless `Offscreen` test.
5. Include **Troubleshooting** for the three most likely failures.
6. Link to the matching reference entries for every API used.

The sidebar guide, for example, must gain: the full file tree, the `AppState`, `main.rs`, `build.rs`, `layout.rs`, two `page.rs` files, the expected window screenshot, and how to run it.

### 9.5 Screenshots and diagrams
- `cargo xtask screenshots` renders each example with CPUI's `Offscreen`, writes PNGs from `target.snapshot()` to `sites/docs/src/assets/generated/`, and the pages reference them. Never paste screenshots by hand. Provide light and dark variants if the example supports both.
- Alt text describes what the reader should notice, not just "screenshot".
- Diagrams are **Mermaid** (rendered at build time) or hand-made SVG, committed as source, with a text description under them. Required diagrams: build script to generated code to render loop (How it works); navigation intent lifecycle within one frame (Navigation, Immediate-mode); layout nesting and mount lifetimes (Layouts, State); history stack with cursor (Navigation); route priority order (File-based routing).
- Keep images under 200 KB each, use width and height attributes, lazy-load below the fold.

---

## 10. Automation that keeps the reference honest

### 10.1 Principle
Humans write the explanation; tools supply facts (names, signatures, versions, message text, CLI help, compat tables) and **fail the build** when docs and code disagree.

### 10.2 Generated and checked inputs

| Fact | Source | Mechanism |
|---|---|---|
| Public item list and signatures | rustdoc JSON | `cargo xtask docs-api` |
| Error message text | constants in code / fixtures | snapshot test plus docs check |
| CLI help and sample output | the real `cargo-leaf` binary | `cargo xtask docs-cli` |
| Since versions | git tags and `CHANGELOG.md` | `compat/since.toml` generation |
| Version matrix | `compat/capabilities.toml`, `compat/versions.toml` | generated page |
| Constants and limits | source constants | `docs-api` extracts values |
| Screenshots | example apps via `Offscreen` snapshots | `cargo xtask screenshots` |
| Snippets | example crates | `cargo xtask docs-snippets` |

### 10.3 `cargo xtask docs-api` (completeness gate)
1. Build rustdoc JSON for each publishable crate (`cargo +nightly rustdoc -- -Z unstable-options --output-format json`; pin the nightly in `rust-toolchain` for xtask only; document the pin).
2. Extract the set of **public items** (types, functions, methods, constants, macros, variants, features).
3. Parse `sites/docs/src/content/docs/reference/**` for item headings and an `<!-- item: crate::path::Name -->` marker per section.
4. **Fail** if a public item has no section, a section names an item that no longer exists, a section lacks a required field for its kind (§7.2), or an example marker does not resolve.
5. Write `sites/docs/src/generated/api-index.json` (used for the reference landing table, docs.rs links, source links, and "since" badges) and a **missing-items report** to stdout.
6. Optional later: generate the signature line and parameter tables into the page from rustdoc JSON so prose stays hand-written and signatures stay exact (decision to record when Phase B ends).

### 10.4 Source docs versus site docs
Rust doc comments (`///`) are the **short** contract and must stay accurate: the first sentence of each item doc comment equals the site's one-line summary where practical. The site is the long form. Keep `#![deny(missing_docs)]` on all library crates. If the comment and the site disagree, fix the code comment first, then the site.


---

## 11. Quality gates

### 11.1 Commands (all run locally and in CI)

| Command | Checks |
|---|---|
| `cd sites/docs && npm ci && npm run build` | the site builds with no warnings |
| `npm run check` | `astro check` (types, frontmatter schema) |
| `cargo xtask docs-snippets --check` | committed snippets match the examples |
| `cargo xtask docs-api --check` | every public item documented; no orphan sections; required fields present |
| `cargo xtask docs-cli --check` | CLI pages match real `--help` output |
| `cargo xtask docs-errors --check` | every error message has an entry with matching text |
| `cargo xtask docs-lint` | US spelling, banned words, heading case, one H1, description length, alt text present, no `TODO` |
| link validation (`starlight-links-validator`) | no broken internal links or anchors; external links checked in a nightly job |
| `cargo xtask docs-check` | `.gitignore` anchoring, no tracked reference to `docs/`, `sites/docs` not ignored |
| a11y (pa11y or axe on built HTML) | zero serious or critical violations |
| Lighthouse CI on 5 key pages | budgets in §12.9 |

### 11.2 Pull request rules for docs
- Any PR that changes public API, errors, CLI output, a default, a limit, or a Cargo feature **must** update the matching docs pages in the same PR (`cargo xtask docs-api --check` makes this enforceable).
- Docs-only PRs use the label `docs`. Preview deployments (Vercel) must be linked in the PR and checked on a phone-width viewport.
- Review checklist (in the PR template): voice and US spelling, example compiles, since version present, errors listed, links work, screenshot updated, alt text, no hype words.

### 11.3 Reader-testing
Before declaring a phase done, run a **cold-read test**: an agent or person with no project context follows only the Quick start and one guide and reports every stumble. Record fixes in the PR. Repeat after major changes.

### 11.4 Metrics (track, do not obsess)
- Quick start completion time (target under 10 minutes).
- Search queries with no result (if analytics enabled) become new pages or synonyms.
- Issues labeled `docs-gap`, and time to close them.
- Broken-link count (target zero), stale-snippet count (target zero).

### 11.5 Accessibility
- Semantic headings in order; one H1.
- Color contrast meets WCAG AA in light and dark themes; do not convey meaning by color alone.
- All images have meaningful alt text; decorative images have empty alt.
- Keyboard: skip link, visible focus, search reachable (Starlight defaults; do not break them with custom CSS).
- Code blocks are scrollable regions with accessible names; tables have header cells and fit small screens (wrap in a scroll container).
- Document the router's own accessibility (Link semantics, keyboard activation) on the Accessibility page, matching what the adapter really does.

---

## 12. Site mechanics

### 12.1 Starlight configuration
Configure in `sites/docs/astro.config.mjs` and `src/site.config.ts` (project constants: name, URLs, version, repo):
- `title`, `description`, `logo` (light and dark), favicon, social links (GitHub, crates.io), `editLink` (GitHub edit URL), `lastUpdated: true`, `pagination: true`, `tableOfContents: { minHeadingLevel: 2, maxHeadingLevel: 3 }`, `customCss` (accent color matching the router brand, readable table styles, code font sizing for phones), Expressive Code themes (light and dark), `sidebar` with explicit groups matching §5, `head` meta (theme color, OG defaults), `components` overrides only when needed (a footer carrying the unofficial notice and license).
- `site` and `base` come from environment variables so the same build serves Vercel previews, production, and a custom domain.
- Plugins: `starlight-links-validator` (required), `starlight-llms-txt` (recommended; evaluate and record a decision), optionally an OG image generator. Do **not** add `starlight-versions` yet (latest-only policy). Each plugin needs a recorded justification in the notebook and a line in Design notes if user-visible.

### 12.2 SEO, sharing and machine readability
- Unique `title` and `description` per page; titles under 60 characters; descriptions 50 to 160.
- Canonical URLs, sitemap (`@astrojs/sitemap`), `robots.txt`, OG and Twitter images (a default plus per-section images), `lang="en-US"`.
- `llms.txt` and `llms-full.txt` generated at build, listing pages in reading order, so AI tools can ingest the docs. Keep terminology consistent (§3.4) because machines depend on it.
- Structured data is optional; skip unless it clearly helps.
- Search: Starlight's built-in Pagefind. Add `keywords`/aliases in frontmatter for synonyms people will type ("router", "navigation", "routes", "history", "back button", "deep link", "page transition", "Next.js"). Ensure error message text is in headings so it is searchable verbatim.

### 12.3 Hosting on Vercel
- Project root directory: `sites/docs`. Install: `npm ci`. Build: `npm run build`. Output: `dist`. Pin the Node LTS version in `package.json` `engines` and in the Vercel project.
- Environment variables: `SITE_URL` (production URL), and the preview URL is derived from Vercel's system variables so canonical links stay correct.
- Preview deployment per PR. Production deploys only from `main` and only when the maintainer enables it.
- **Redirects:** whenever a slug changes, add the old path to `sites/docs/redirects.json` (consumed by Astro `redirects` and mirrored in `vercel.json`). Never break an inbound link; a link checker job also tests every old slug.
- Security headers via `vercel.json` (CSP suited to Starlight, `X-Content-Type-Options`, `Referrer-Policy`). Verify the site still works after adding them.
- Custom 404 with search box and links to the top pages.
- If the host changes later, nothing else changes: the site is static.

### 12.4 Versioning policy
- **Now:** docs describe the **latest release** only. The landing page and footer show the current version (from `site.config.ts`, updated by the release workflow). Pages never say "in the next version" for shipped behavior.
- Each reference entry has **Since** (and **Deprecated in** when applicable), so older users can read the latest docs safely.
- **Switch trigger:** when a release ships a breaking change that makes the latest docs wrong for the previous minor, evaluate `starlight-versions` or a `/v0.x/` archive build, record the decision, and update this section.
- Keep an **Upgrade** section per release (§4.8) so versioned docs are not needed to migrate.

### 12.5 Feedback and community links
- "Was this page helpful?" is optional; a simpler "Edit this page" and "Report a docs problem" link (prefilled GitHub issue with the page URL) on every page is required.
- Getting help page: where to ask (GitHub Discussions or issues), what to include in a bug report (versions of router and CPUI, OS, minimal repro, `cargo leaf routes` output).

### 12.6 Analytics
Default to none. If enabled, use a privacy-friendly option, disclose it in the footer and on a Privacy note, and never track individual users.

### 12.7 Internationalization
English (US) only for now. Do not add `locales`; keep text free of idioms and keep strings out of images so translation stays possible later.

### 12.8 Theming and branding
Light and dark both first-class. Accent color, logo, and favicon from the brand constants; verify contrast. Landing page uses the Starlight splash template with hero, one code sample, three feature cards, and the install snippet.

### 12.9 Performance budgets (Lighthouse CI, mobile profile)
Performance 95+, Accessibility 100, Best Practices 95+, SEO 100. Largest page under 300 KB transferred excluding images; no layout shift from images; fonts system or self-hosted with `font-display: swap`.

---

## 13. Pages to add and what each must contain

### 13.1 Examples gallery (`/examples/`)
Grid of the examples in §9.1 with screenshot, one-line description, and tags (layouts, params, guard, multi-window). Each links to its own page (§4.6). Every example page states the CPUI versions it was tested on.

### 13.2 Cookbook (`/cookbook/`)
Short recipes (§4.5). Minimum set:
1. Highlight the active section in a sidebar.
2. Build breadcrumbs from layout segments.
3. Redirect to login and return after sign-in.
4. Protect a route group with a guard.
5. Paginate a list with `?page=` and keep it in history.
6. Keep tab selection in the URL.
7. Open a link in a new window (and handle single-window platforms).
8. Restore scroll position on Back.
9. Persist and restore history between runs.
10. Start at a path from a command-line argument.
11. Show a custom 404 page.
12. Reset a form when the route changes; keep it when only the search changes.
13. Test that clicking a link lands on the right page (`Offscreen`).
14. Add a back button that disables at the start of history.
15. Show a loading indicator while a navigation guard decides (if supported).
16. Debug: print the current route tree and history.

### 13.3 Glossary (`/reference/glossary/`)
Every term in §3.4 plus CPUI terms used here (frame, immediate mode, widget, response, `Ui`, `App`, window, capability). Alphabetical, each with a one-sentence definition and a link to the best page.

### 13.4 Roadmap (`/project/roadmap/`)
Now / Next / Later, with **Planned** badges, honest about uncertainty, linked to issues. Includes "Not planned" (non-goals from `AGENTS.md` §1) with reasons, so people stop asking.

### 13.5 Performance, Security, Comparison, Accessibility, How it works
- **Performance:** the allocation rules, steady-frame claim and how it is tested, matching complexity, binary size cost with the method and numbers, benchmark results table, how to reproduce.
- **Security:** treat paths and search strings as untrusted; the limits and why; no panics on arbitrary input (fuzz/property tests); scanner symlink policy; how to report a vulnerability (links to `SECURITY.md`).
- **Comparison:** hand-written `enum` router versus Leaf Router (a table of effort, safety, flexibility), other Rust file-based routers (name them factually, link to them, state what is different without disparagement), and **when not to use Leaf Router**.
- **Accessibility:** what `Link` exposes, keyboard behavior, limits.
- **How it works:** the architecture diagram and the frame loop, aimed at curious users and contributors.

### 13.6 Planned features and badges
Anything not shipped is labeled with a `Planned` badge and a milestone link, never described in present tense. `Deprecated` pages show the replacement at the top. `New` badges expire after one minor release.

### 13.7 FAQ, Troubleshooting, Getting help
- **FAQ** (short answers): relationship to CPUI, "is this official?", supported platforms, mobile support, why compile-time routing, why no loaders, how it differs from Next.js, license, how to contribute.
- **Troubleshooting** (symptom, cause, fix table, grouped: build errors, wrong route rendered, links do nothing, state resets unexpectedly, scroll not restored, nothing happens on Back, version conflicts with CPUI, multiple `cpui` copies in the graph).
- **Getting help:** see §12.5.

---

## 14. Assumptions to confirm with the maintainer

Proceed with the default, record it in the notebook's `OPEN_QUESTIONS.md`, and revisit when answered.

| # | Question | Default assumed |
|---|---|---|
| 1 | Is the shipped version `0.1.0` or `0.10.0`? The site and changelog must agree. | Read it from `Cargo.toml` and the changelog; fix the site to match; ask only if they disagree |
| 2 | Docs hosting stays on Vercel at `leaf-router.vercel.app`; custom domain later? | Vercel, no custom domain yet |
| 3 | Commit generated snippets (`docs-snippets` output)? | Yes (decision D-012) |
| 4 | Generate signatures and parameter tables from rustdoc JSON, or keep them hand-written and only check them? | Hand-written prose with a **checked** signature line; revisit after Phase B |
| 5 | Pin a nightly toolchain for rustdoc JSON in xtask? | Yes, xtask only, documented |
| 6 | Analytics? | None |
| 7 | Search feedback widget ("Was this helpful?") | Skip; use "Report a docs problem" link |
| 8 | Docs for CPUI versions older than latest | Describe latest; mark version-gated behavior with the capability table |
| 9 | Do we publish `llms.txt`? | Yes |
| 10 | License notice and trademark wording | Keep the current unofficial notice; confirm the CPUI `TRADEMARKS.md` position before the next publish |
| 11 | Are the guides allowed to depend on `cargo-leaf`, or must every step also work by hand? | Both: CLI path first, manual path in a collapsible block |
| 12 | Who reviews and merges docs PRs? | Maintainer |

---

## 15. Phases and exit criteria

Phases run in order. Each phase ends only when **every** exit criterion is met and logged in `docs/PROGRESS.md` (untracked notebook).

### Phase A: Audit and foundations
**Work**
- Read **every** page on the live site and in `sites/docs/src/content/docs/`; record in `docs/AUDIT.md` (untracked): page, type (§4), problems (thin, wrong, stale, fragmentary), missing sections, spelling issues, broken or missing links.
- Create the templates in `sites/docs/templates/`, the glossary skeleton, and `site.config.ts` constants.
- Apply US spelling across all pages and `lint` rules (`docs-lint`).
- Build the xtask skeletons: `docs-snippets`, `docs-api`, `docs-cli`, `docs-errors`, `docs-lint`, `docs-check`, `screenshots` (they may start in report-only mode).
- Verify `.gitignore` anchoring and `git check-ignore` results.
- Set up the PR template, issue forms, and labels (§17).

**Exit criteria**
- Audit covers 100% of pages.
- `docs-lint` passes; no UK spellings remain.
- `docs-api` prints a baseline **missing-items report**; its count is recorded.
- `docs-check` passes in CI (ignore rules, no notebook references).
- Templates exist and one existing page per type has been converted as a pilot.

### Phase B: API reference depth (highest priority)
**Work (in this order):** core crate (§8.1) → adapter (§8.2) → build crate (§8.3) → CLI (§8.4) → cross-cutting pages (§8.5) → error index (§8.6) → reference landing page (index table with links, since badges, docs.rs links) → new reference pages (hooks, link widget, features, env vars, limits, glossary).

For each item: write the section (§7.1), add `docs:include` snippets from compiled examples, link the proving test, fill since/stability/needs, add cross-links.

**Exit criteria**
- `cargo xtask docs-api --check` passes with **zero** missing public items and zero orphan sections.
- Every function and method section has parameters, returns, errors, panics, behavior, allocation note, example, since.
- Error index covers every message; `docs-errors --check` passes.
- A new reader can reach any item via search in one query.
- Reference pages pass link validation and a11y checks.

### Phase C: Guides and examples
**Work:** build the example crates (§9.1); wire `docs-snippets` and `screenshots`; rewrite all 8 existing guides to the standard in §9.4; fix Quick start and Installation against the cold-read test.

**Exit criteria**
- Every guide has file tree, complete source, screenshot, verify step, troubleshooting.
- All examples build on CPUI **0.1.3 and latest** via the compat harness.
- Cold-read test passes (§11.3): Quick start and two guides completed with no unanswered question.
- Zero stale snippets.

### Phase D: Missing pages
**Work:** gallery, cookbook (all 16 recipes), glossary, roadmap, performance, security, comparison, accessibility, how-it-works, upgrade notes index, getting help, troubleshooting, license page (§13).

**Exit criteria:** every page in §5 exists, is in the sidebar, has a template-complete body (no stubs, no `TODO`), and is linked from at least two other pages.

### Phase E: Site mechanics and polish
**Work:** §12 items: config, SEO, OG images, `llms.txt`, redirects file, security headers, 404, search synonyms, a11y fixes, Lighthouse CI, footer notice.

**Exit criteria:** Lighthouse and a11y budgets met on the 5 key pages; sitemap and `llms.txt` generated; redirect tests pass; 404 works; social card preview verified.

### Phase F: QA and handoff
**Work:** full proofread (voice, US English, terminology), external link check, cold-read test again, maintainer review of the Quick start and API reference, final `docs-check`.

**Exit criteria:** all gates in §11.1 green; maintainer approval recorded; the completeness checklist (§21) fully ticked. Deployment and announcement are done **by the maintainer**.

### Continuous: keep docs true
Every code change follows §11.2. Every release follows §18.

---

## 16. Progress tracking (agent notebook and GitHub)

**Untracked notebook (`docs/`, per `AGENTS.md`):**

| File | Docs-specific use |
|---|---|
| `PLAN.md` | the phases in §15 with status (`todo`/`doing`/`done`/`blocked`) and next actions |
| `AUDIT.md` | Phase A page-by-page audit |
| `DECISIONS.md` | ADRs (plugin choices, generated vs hand-written signatures, snippet commit policy) |
| `PROGRESS.md` | dated log: pages touched, checks run, results, next step |
| `OPEN_QUESTIONS.md` | the table in §14 as questions with defaults |
| `RESEARCH/` | notes on how other well-regarded docs sites handle a pattern; never copy text |

Update `PROGRESS.md` after every working session. If the notebook is missing, run `cargo xtask ai-docs-init`.

**GitHub tracking:** one **Project board** "Docs" with columns Backlog, Doing, Review, Done; one issue per reference crate (Phase B), per guide (Phase C), per new page (Phase D), per mechanics area (Phase E). Link PRs to issues. Milestones match the phases.

---

## 17. GitHub setup for docs

### 17.1 Labels
`docs`, `docs-gap` (missing content), `docs-bug` (wrong or stale), `docs-api`, `docs-guide`, `docs-example`, `docs-site`, `good-first-docs`, `needs-cold-read`, `blocked`.

### 17.2 Issue forms (`.github/ISSUE_TEMPLATE/`)
- **`docs-problem.yml`**: fields: page URL (required), what is wrong or missing (required), what you expected, versions of the router and CPUI, how you found it. Auto-labels `docs-bug`.
- **`docs-request.yml`**: fields: what you were trying to do, which page you looked at first, what was missing. Auto-labels `docs-gap`.
- Link config (`config.yml`) disables blank issues and points questions to Discussions.

### 17.3 Pull request template (docs section)
```markdown
## What changed
## Pages touched
## Checklist
- [ ] Example compiles (snippets regenerated, no stale files)
- [ ] `cargo xtask docs-api --check` passes (new/changed public items documented)
- [ ] Error text matches code (`docs-errors --check`)
- [ ] US English, terminology per GUIDELINES §3
- [ ] Since / stability / needs filled for every new or changed item
- [ ] Alt text on images, no broken links, a11y OK on the preview
- [ ] Changelog and upgrade note updated if user-visible
- [ ] No reference to the untracked `docs/` notebook
```

### 17.4 Workflows (`.github/workflows/`)
- **`docs.yml`** (PRs touching `sites/docs/**`, `crates/**`, `examples/**`): install Node, `npm ci`, build, `docs-snippets --check`, `docs-api --check`, `docs-cli --check`, `docs-errors --check`, `docs-lint`, link validation, a11y, Lighthouse CI; upload the built site as an artifact.
- **`docs-links-nightly.yml`**: external link check; opens an issue on failures.
- **`docs-deploy`** is the host's Git integration (Vercel), not a workflow that an agent edits without the maintainer asking.
- CODEOWNERS: `sites/docs/** @maintainer`.
- Branch protection: `docs` checks required on `main`.

---

## 18. Release workflow for docs and post-release

### 18.1 Per-release checklist (run before the maintainer publishes)
1. `cargo xtask release-check` (crate checks) and `cargo xtask docs-check` pass.
2. **Version:** update `site.config.ts` version; confirm the landing page, Installation page (`Cargo.toml` snippets) and Quick start show the new version.
3. **Changelog page** renders the new `CHANGELOG.md` entry; **Breaking** items link to an **upgrade note** (§4.8) with before/after code.
4. **Since** values regenerate (`compat/since.toml`); new items show **New** badges; removed or deprecated items show **Deprecated** with replacement.
5. **Compatibility:** update `compat/versions.toml` and capabilities; the version matrix page regenerates; mention any newly supported CPUI release.
6. **Examples and screenshots** regenerate; gallery updated.
7. **Roadmap** updated: shipped items move to the changelog; planned items re-ordered.
8. Run the full gate list (§11.1) on the release commit; preview deployment checked on desktop and phone width.
9. Add redirects for any renamed slug (§12.3).

### 18.2 Post-release (within 7 days)
- Confirm production shows the new version, links to crates.io and docs.rs work, and the install snippet works from a clean project.
- Re-run the cold-read test on the Quick start with the **published** crates.
- Triage `docs-gap` and `docs-bug` issues; fix or schedule.
- If CPUI released a new version meanwhile, check the canary results and update the compatibility pages.
- Remove expired **New** badges from the previous release.

### 18.3 Going public checklist (docs side, maintainer-led)
Unofficial notice present; license page and `LICENSE-*` linked; security policy link; contributing guide current; issue forms live; no internal notes or notebook references anywhere; analytics disclosure (if any); repository description and topics match the site description.

### 18.4 Signing and provenance
Docs do not need signing, but the **Installation** and **Security** pages must state how users can verify releases (crates.io checksums, signed tags if used, provenance if published with trusted publishing) and link to the release notes.

---

## 19. Troubleshooting the docs workflow

| Symptom | Likely cause | Fix |
|---|---|---|
| `npm run build` fails on a broken link | renamed slug or typo | fix the link, or add a redirect (§12.3) |
| `docs-snippets --check` says stale | example source changed | run `cargo xtask docs-snippets` and commit the result |
| `docs-api --check` lists a missing item | new public item without a section | add the section from the §7.1 template with the `<!-- item: -->` marker |
| `docs-api` cannot build rustdoc JSON | wrong or missing nightly | install the pinned nightly named in `xtask/rust-toolchain.toml` |
| `docs-errors --check` mismatch | error text changed in code | update the entry; message text must match exactly |
| Screenshot looks different from the app | stale PNG | run `cargo xtask screenshots`; commit generated assets |
| `sites/docs` appears untracked or ignored | unanchored `docs/` rule in `.gitignore` | change to `/docs/`; run `git check-ignore -v sites/docs/astro.config.mjs` |
| Vercel preview works, production links wrong | `SITE_URL` or `base` misconfigured | set the env variable; rebuild |
| Search misses a term | no synonym or heading | add keywords in frontmatter; use the term in a heading |
| Pagefind index empty locally | built with `astro dev` | run `npm run build && npm run preview` |
| Lighthouse score drops | large images or fonts | compress images, set sizes, defer scripts |
| `docs-lint` flags a word that is valid | missing from the word list | add to `.cspell/words.txt` |
| Code block does not highlight Rust | wrong language tag | use `rust`, `toml`, `bash`; check Expressive Code config |
| Guide example fails on 0.1.3 | uses a newer CPUI capability | gate it behind the capability, add a version tab, record in the capability table |

---

## 20. Definition of done

**A page is done when:**
- it follows its template (§4), has a one-sentence summary and a 50 to 160 character description, and links to related pages;
- every code block compiles or carries an `ignore` reason, has a file path title, and output where relevant;
- it uses US English and the terminology in §3.4;
- every public item it covers has since, stability, errors, panics, allocation notes as required (§7);
- it passes link, lint, a11y, and snippet checks;
- it renders well on a phone-width viewport.

**A phase is done when** its exit criteria in §15 are met and logged in the notebook.

**The docs are done (version 1)** when the completeness checklist in §21 is fully ticked and the maintainer has approved.

---

## 21. Completeness checklist

Tick every line before declaring the documentation complete. Each item should be verifiable by a command or a quick look.

**Foundations**
- [ ] `sites/docs/GUIDELINES.md` (this file) is tracked; root `docs/` is untracked; `git check-ignore` results are correct
- [ ] US English everywhere; `docs-lint` clean; glossary matches §3.4
- [ ] Templates exist for every page type in §4

**Start here**
- [ ] Landing page: pitch, code sample, install, screenshot, version, links, unofficial notice
- [ ] Introduction, Quick start (cold-read tested), Installation (every crate, features, MSRV, CPUI range, verify step)
- [ ] Examples gallery with every example page, screenshot, and tested CPUI versions
- [ ] Comparison page including "when not to use"

**Concepts**
- [ ] All 11 existing concept pages meet §4.1
- [ ] How it works, Performance, Security, Accessibility pages exist
- [ ] All required diagrams exist with text descriptions (§9.5)

**Guides and cookbook**
- [ ] All 8 existing guides meet §9.4 (file tree, complete source, screenshot, verify, troubleshooting)
- [ ] New guides: authentication flow, breadcrumbs, pagination, not-found pages, multi-window apps, upgrading
- [ ] Cookbook index and all 16 recipes

**Reference**
- [ ] `docs-api --check` passes: zero missing public items, zero orphans
- [ ] Core, adapter, build crate, CLI sections complete per §8.1 to §8.4
- [ ] Route file conventions, generated code, configuration, limits, features, environment variables pages
- [ ] Hooks reference and Link widget reference
- [ ] Error index covers every message with exact text, cause, fix, repro
- [ ] Every item has since, stability, needs; docs.rs and source links generated
- [ ] Glossary complete

**Compatibility and project**
- [ ] Version matrix generated from the capability table; tested platforms page
- [ ] Changelog rendered; upgrade notes for every breaking change
- [ ] Roadmap with Planned badges and Not planned list
- [ ] FAQ, Troubleshooting, Getting help, Contributing, Unofficial notice, License pages

**Quality and mechanics**
- [ ] Snippets: zero stale, all runnable ones compile on CPUI 0.1.3 and latest
- [ ] Screenshots generated, alt text present
- [ ] Link validator green; external link nightly job configured
- [ ] a11y zero serious or critical violations; Lighthouse budgets met
- [ ] Sitemap, robots, OG images, `llms.txt`, 404, redirects file, security headers
- [ ] Search finds error messages and common synonyms
- [ ] Edit link and "Report a docs problem" on every page

**Process**
- [ ] PR template, issue forms, labels, CODEOWNERS, docs workflows in place
- [ ] Release checklist (§18.1) and post-release checklist (§18.2) documented and followed once
- [ ] Cold-read test passed on the published crates
- [ ] Maintainer approval recorded in the notebook

When in doubt: verify against the code, show a working example, say what can go wrong, and link to the next page.
