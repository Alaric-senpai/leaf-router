---
title: Introduction
description: "What Leaf Router is, what it is not, and who it is for."
---
Leaf Router is a file-based router for CPUI applications, modeled on the Next.js App Router. The folder tree under your routes directory becomes the route table: each `page.rs` makes its folder a reachable URL, each `layout.rs` wraps the pages beneath it, and the generated `Route` type gives you typed navigation with owned parameters.

The router is a routing layer, not an application framework. It manages history, the current location, search parameters, and navigation intents. Your application state remains yours: page and layout functions receive your state type by mutable reference and render into the CPUI `Ui`.

Routes are resolved at compile time. A build script scans the routes directory and generates a `Route` enum with parsing, path building, and rendering. At runtime the router reads no files, which keeps single-executable packaging intact.

See [Quick start](/quick-start/) for a complete minimal application, or [File-based routing](/concepts/file-based-routing/) for the folder conventions.
