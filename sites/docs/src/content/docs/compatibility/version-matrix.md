---
title: CPUI version matrix
description: "Supported CPUI versions, generated from the capability table."
---
Leaf Router works with every published CPUI release from 0.1.3 upward. The adapter declares `cpui = ">=0.1.3"` with no upper bound, so an application benefits from new CPUI releases immediately while the compatibility layer absorbs API differences where they arise.

Tested CPUI versions are 0.1.3 (the supported floor), 0.1.4, 0.2.0, and 0.2.1. The example application is built against both the floor and the newest release. A daily canary additionally exercises the newest published CPUI and the CPUI development branch, and opens an issue when compatibility needs attention.
