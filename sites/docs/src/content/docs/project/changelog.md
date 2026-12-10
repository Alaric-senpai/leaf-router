---
title: Changelog
description: "How release notes are formatted and where to read them."
---

Release notes follow the [Keep a Changelog](https://keepachangelog.com)
format, grouped into **Added**, **Changed**, **Deprecated**, **Removed**,
and **Fixed**. The authoritative, complete record lives in the repository's
`CHANGELOG.md`; this page explains how to read it.

## Reading the entries

- **Breaking changes** are marked explicitly at the start of the entry
  (`**Breaking**`) and describe the old and new usage, so upgrading is a
  search-and-replace rather than an archaeology exercise.
- **Compatibility fixes** for a new CPUI release ship as patch releases of
  `leaf-router-cpui`; the core, build, and CLI crates only change when
  their own behavior changes.
- Entries describe user-visible behavior only. Internal refactors that do
  not change the API are not listed.

## Versioning

Leaf Router is pre-1.0: versions are `0.minor.patch`. A minor bump may
contain breaking changes; a patch is always compatible. The same policy
applies to the supported CPUI range — it only ever grows, never shrinks
silently. See [Version matrix](/compatibility/version-matrix/).

## Current status

The project is in active development and has not yet had a numbered
release; everything described in these docs is tracked under the
`Unreleased` section of `CHANGELOG.md` in the repository.
