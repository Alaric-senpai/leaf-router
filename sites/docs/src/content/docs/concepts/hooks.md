---
title: Hooks
description: "Every hook with its signature and gotchas."
---
Hooks give pages and layouts read access to router state during rendering: the current pathname, route parameters, search parameters, navigation capabilities, and whether a navigation intent is currently queued.

Hook values are snapshots taken for the current frame, so they can be called any number of times while rendering. When no router scope is active, hooks return no value rather than panicking, which keeps shared components safe to reuse outside routed content.

The complete reference for this topic is in preparation. The concepts and conventions described in the surrounding documentation apply in the meantime.
