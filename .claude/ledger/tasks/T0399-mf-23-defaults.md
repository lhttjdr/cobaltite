---
id: T0399
title: "MF 2.3: directive defaults by version (PRESERVECASE, FASTINIT, SOURCE-ENCODING)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 2.0
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: T0398 (same file)
claims: crates/cobaltite-rules/src/options.rs and its tests
---

## Brief

Area B: NOPRESERVECASE in 2.3 (C9); NOFASTINIT in 2.3-2.3U2, FASTINIT from 3.0 (GUID-4ADDAE29); SOURCE-ENCODING OEM up to 2.3U1, ANSI from 2.3U2 (GUID-8D8BB85B); and the other default rows of the tsv.
Source: T0395 Result (tasks/T0395-mf-directives-23-text.md, test names per area) and tools/mf-manuals/ja-23-directive-changes.tsv (branch t0395-mf-directives-23, merged in batch 240). Needs MF:2.3U1/2.3U2 from T0389. Tests name the page IDs; docs text in the new docs layout (en/zh/ja) and the compatibility rows.

## Time

## Log

- 2026-12-25 pm: created from T0395's proposed areas.

## Result

## Notes for others
