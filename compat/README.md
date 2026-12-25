# Compat harness

Compatibility testing cannot live in the main workspace: Cargo resolves one
`cpui` version per lockfile. The harness therefore works with **generated
throwaway projects**.

## Layout

- `capabilities.toml` — every CPUI API the adapter touches, its first version
  (`since`), the fallback on older versions, and the strategy used to absorb
  the difference. Single source of truth; the docs-site Compatibility page is
  generated from it. Every entry must record a verified first version.
- `versions.toml` — the CPUI versions under test.
- `.work/<version>/` — generated throwaway projects (git-ignored).

## How it runs (`cargo xtask compat`)

For every version in `versions.toml` (except `git:dev`, which is
allowed-to-fail), the harness:

1. Generates a throwaway project under `.work/<version>/` that depends on the
   local router crates by path and pins `cpui` precisely
   (`cargo generate-lockfile`, then `cargo update -p cpui@<other> --precise <v>`
   when the adapter's open-ended requirement initially resolves a second copy).
2. Runs `cargo check` against that exact CPUI version.
3. Reads the resolved `cpui` versions from `Cargo.lock` and asserts exactly one.

Also run with `-Z minimal-versions` on nightly as a separate job.

The daily canary workflow (`canary.yml`) detects the newest published CPUI
version through `cargo xtask canary latest`, runs that exact version through
the same harness, and creates or updates a `Canary: CPUI <version>`
compatibility-failure issue when it does not pass.

Support policy: `leaf-router-cpui` declares `cpui = ">=0.1.3"` with no upper
bound (D-001). All CPUI calls go through
`crates/leaf-router-cpui/src/compat.rs` (D-005); inherent-method shadowing is
preferred over version sniffing, and `cargo metadata` from a build script is
never used to detect the consumer's version.

## Binary-size baseline

CPUI 0.2.1 `examples/hello.rs` built with the recommended release profile
(`lto = "fat"`, `codegen-units = 1`, `strip = true`, `panic = "abort"`,
`opt-level = 3`) on Linux x86_64 with rustc 1.98.1 measures **8,499,840
bytes**. The reference project's sources are tracked in `size-hello/`;
`cargo xtask size` copies them into the git-ignored `.work/` directory and
builds there when needed. The router's size budget is a
single-digit-percent delta against the equivalent baseline app built the
same way on the same platform.
