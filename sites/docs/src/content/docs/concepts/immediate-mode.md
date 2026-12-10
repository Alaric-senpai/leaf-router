---
title: The immediate-mode model
description: "Why ui can run twice and why intents are queued."
---
CPUI renders in immediate mode: your `ui` function describes the entire interface on every frame, and it may run more than once for a single presented frame when input or layout changes. Nothing runs while the application is idle.

Leaf Router is designed around those rules. Navigation requests are queued as intents and applied exactly once after rendering. Reading router state during a frame is a pure snapshot operation. A stable frame performs no router allocations, and the router never requests repaints or polls on its own — frames happen only when CPUI has input, a resize, or an application-requested repaint.

Each route renders inside a keyed scope, so focus, caret, and scroll state do not leak between pages when the route changes.
