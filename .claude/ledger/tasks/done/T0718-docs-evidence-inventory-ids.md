---
id: T0718
title: Docs - evidence records and unspecified inventory: shorten to question, places, result; no task ids; a test that keeps ids out
short: 证据记录精简
state: dropped
priority: high
owner: docs-writer
size: M
estimate_h: 2
actual_min: 0
progress: 0
depends: [T0663, T0676, T0677, T0685, T0686, T0689]
updated: 2026-12-30 04:28
---

## Brief

The rest of T0717: `docs/evidence/*` (about 370 lines with ids in English) and `docs/unspecified-inventory.tsv` (298). Same rule. The inventory is read by tests of cobaltite-rules (`unspecified_sql.rs` and others): keep columns and the words they check. Also `reference/README.md` and `crates/cobaltite-parser/tests/diagrams/README.md`.

Add a test (cobaltite-rules, beside `manual_pages`) which fails when a file under `docs/` holds a T with four digits as a word. It goes in last, after T0717.

The status column is out of date: every UCI row says "refused" though its code is registered in `crates/cobaltite-rules/unspecified/`, and so do rows of UOO, USQ and others. Set it from the registry, and let a test compare the two.

## Time

## Log

- 2026-12-26 18:40 pm: created.

## Result
- 2026-12-30 04:28 pm: goes on inside T0874: docs/evidence 416 ids, inventory 309, reference/README.md 182; no test for ids in rules/tests
