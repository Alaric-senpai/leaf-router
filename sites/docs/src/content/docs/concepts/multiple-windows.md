---
title: Multiple windows
description: "One router per window, with single-window fallback."
---
One router belongs to one CPUI window. Opening a route in a new window uses CPUI's window APIs where the platform supports multiple windows; on single-window platforms the request gracefully degrades to ordinary in-window navigation.

Keeping a separate router per window keeps history and parameters independent, matching how CPUI shares a single application across windows.

The complete reference for this topic is in preparation. The concepts and conventions described in the surrounding documentation apply in the meantime.
