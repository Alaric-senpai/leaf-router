---
title: Scroll restoration
description: "Restoring scroll offsets per history entry (feature-gated)."
---
Scroll offsets can be recorded per history entry and restored when returning to that entry with the back or forward controls. Restoration depends on CPUI scroll-offset APIs that arrived after the baseline release, so it is available only where the underlying capability exists; where it does not, navigation simply starts at the top of the new page.

Because layout is computed after widgets are declared, restoration is applied across the frames that follow a history navigation rather than by requesting extra repaints.

The complete reference for this topic is in preparation. The concepts and conventions described in the surrounding documentation apply in the meantime.
