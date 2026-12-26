---
id: T0779
title: Micro Focus - with COBDATA set, an ASSIGN item that was never set ends OPEN with 37 instead of the refusal "its name is only spaces"
state: planned
priority: medium
owner: runtime-engineer
size: S
estimate_h: 0.4
progress: 0
depends: [T0759]
claims: [with_cobdata in crates/cobaltite-runtime/src/files.rs and its Java counterpart]
commits: []
---

## Brief

`with_cobdata` (crates/cobaltite-runtime/src/files.rs) puts the folder before the name of spaces, so the check for an empty name no longer sees it. The same message with and without COBDATA; Java checked too; a test each.

## Time

## Log

- 2026-12-27 01:20 pm: created from the report of T0759.

## Result

## Notes for others
