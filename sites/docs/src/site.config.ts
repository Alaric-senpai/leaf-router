/** Centralized names for the documentation site. `cargo xtask rename` updates this file and the workspace metadata together. */
export const siteConfig = {
  name: "Leaf Router",
  tagline: "A file-based router for CPUI",
  crates: {
    core: "leaf-router",
    adapter: "leaf-router-cpui",
    build: "leaf-router-build",
    cli: "cargo-leaf",
  },
  licence: "MIT",
  unofficialNotice:
    "Unofficial project. Not affiliated with or endorsed by the CPUI project. CPUI is a trademark of its respective owners; descriptive use only.",
} as const;
