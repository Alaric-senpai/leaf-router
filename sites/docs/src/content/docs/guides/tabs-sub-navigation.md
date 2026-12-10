---
title: Tabs and sub-navigation inside a page
description: "Local sub-navigation that stays inside one page."
---
Tabs inside a page are ordinary application state: keep the selected tab in your state type, render the tab bar, and switch content based on the selection. When tabs should also be addressable — visible in the path, back-button friendly, or shareable — model each tab as a nested route instead, with the parent page acting as the tab shell and nested pages rendering into its layout region.

Search parameters offer a middle ground for lightweight sub-navigation such as a selected filter, since they round-trip through the location without adding routes.

The complete reference for this topic is in preparation. The concepts and conventions described in the surrounding documentation apply in the meantime.
