---
id: T0243
title: "MF 3.2 file-name mapping: MappingVersion::of(\"3.2\") falls back to Object COBOL 4.1's mapping"
owner: manual-researcher
priority: high (MF 3.2J on Solaris downstream)
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0243-mf-3-2-file-names
branch: t0243-mf-3-2-file-names
depends: [T0240]
claims: [crates/cobaltite-runtime/src/files.rs (MappingVersion), docs/evidence.md (3.2 file names), docs file-handling section for 3.2]
evidence: [tasks/T0240-mf-3-2-version.md Needs; 3.2 manuals in reference/micro-focus/cobol-for-unix-hp-mpeix-5.0 (User Guide), cobol-3.2-sun, cobol-3.2.20-dgux]
commits: []
updated: 2026-12-23
---

## Brief

From T0240: `MappingVersion::of("3.2")` (cobaltite-runtime/src/files.rs) falls back to level 10 = Object COBOL 4.1's file-name mapping, which no 3.2 page documents. Research the 3.2 User Guide / release notes for file-name mapping (dd_ and other environment variables, COBDIR, ASSIGN handling, extensions); then either implement 3.2's mapping, confirm it equals 4.1's with the page, or refuse what is unsettled with a message naming what was searched. Record the search in evidence.md; tests naming the pages; docs en/zh/ja. Research may hand the code part to runtime-engineer.

## Time

## Log

- 2026-12-23 pm: created from T0240 Needs.

## Result

## Notes for others
- 2026-12-23 pm: dispatched (box down; write uncommitted). T0242 and T0243 may both touch crates/cobaltite-runtime/src/files.rs: T0242 only line endings / COBOPT, T0243 only MappingVersion.
