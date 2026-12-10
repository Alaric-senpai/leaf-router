---
title: Capability fallbacks
description: "What degrades on older CPUI versions."
---
Most capabilities the router needs have been available since CPUI 0.1.3, including widgets, keyed scopes, windows, titles, actions and keymaps, link-styled buttons, and offscreen rendering.

Three capabilities arrived in CPUI 0.1.4 and degrade gracefully on 0.1.3:

| Capability | On CPUI 0.1.3 |
|---|---|
| Back/forward input | No-op; bind navigation actions to keys instead |
| Middle-click | Command-modifier clicks are used where relevant |
| Scroll offsets | Restoration unavailable; pages open at the top |

See [Version matrix](/compatibility/version-matrix/) for the tested releases.
