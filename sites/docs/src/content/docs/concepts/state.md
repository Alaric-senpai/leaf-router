---
title: State
description: "Route state vs layout state vs your app state."
---
The router distinguishes three kinds of state. Your application state lives in your own state type and is never touched by the router. Navigation state — history, the current route, and the location — is owned by the router. Component state requested through router state helpers is keyed by route or by layout and follows the lifetimes described here.

Route-scoped state is identified by the full route value, including its parameters, so navigating from one user profile to another resets it. Layout-scoped state persists while the layout remains mounted, which makes it suitable for sidebar selections, scroll positions, and expanded sections. A refresh intent remounts the current route's state.

The complete reference for this topic is in preparation. The concepts and conventions described in the surrounding documentation apply in the meantime.
