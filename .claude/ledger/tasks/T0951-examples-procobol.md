---
id: T0951
title: Unsettled points read again in the vendor's examples - Pro*COBOL and SQL
short: Pro*COBOL 未定点对照示例
state: ready-to-merge
priority: high
owner: manual-researcher
depends: []
claims: []
size: M
estimate_h: 3
actual_min: 39
started: 2026-12-29 04:35
finished: 2026-12-29 05:15
updated: 2026-12-29 05:27
progress: 100
---

## Brief

The user asked (2026-12-29) whether examples and program fragments were read where the text of the manuals is unclear. They were not read as a rule: few records in docs/evidence name any. Read the unsettled points again in the examples.

Points: the rows USQ… of docs/unspecified-inventory.tsv (batch tree ../koopa-rs-batch292), and those of UDT and UDI which are about embedded SQL

How: skill evidence-search, "Examples and programs". For each point: the examples found (page, version), what they show (result given, or only the form), and whether the point is settled, narrowed or unchanged. Points that stop valid code or give a wrong result first; group points which one example answers.

Read-only for the repository. Result: `~/.cobaltite/patches/examples/procobol.tsv`, one row for a point, with the page and the quoted code. No code, no docs: the PM makes the tasks. A settled point is told with the expected result, so that a test can be written from it.

## Log
- 2026-12-29 04:47 manual-researcher: round 1 handed back, 121 rows.
- 2026-12-29 05:15 manual-researcher: round 2 handed back, 134 rows; progress 100 by the three parts of the round, all read.

## Time
- 2026-12-29 04:35 → 2026-12-29 04:47 manual-researcher (12 min)
- 2026-12-29 04:48 → 2026-12-29 05:15 manual-researcher (27 min)

## Result

- Table: `~/.cobaltite/patches/examples/procobol.tsv`, 134 rows: 15 settled, 7 narrowed, 112 unchanged. 14 of them are `NEW-` rows, forms which the examples use and we refuse or treat otherwise.
- Read: Pro*COBOL 10.2 by chapter, the distinct statements of the other guides (English and Japanese), and the 231 distinct of the 373 Micro Focus blocks with EXEC SQL.
- Tasks from it: T0954, T0955 (round 1); T0970 (SQL TYPE of OpenESQL), T0971 (forms of Pro*COBOL), T0972 (forms of OpenESQL). `NEW-USING-MIXED` becomes a registered point, refused by default.
- Limits: checked with `cobaltite check` and by reading the code; nothing was run against a database. `NEW-DESCRIBE-REST` and `NEW-DYN4INS` rest on reading the code alone.
- Not followed to the end: SQLWARN after PREPARE of an UPDATE or DELETE without WHERE (10.2, 9-5; touches USQ115).
