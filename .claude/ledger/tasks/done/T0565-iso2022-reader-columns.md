---
id: T0565
title: "Does the main source reader count byte columns right for ISO-2022-JP (escape sequences)?"
owner: grammar-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: merged
worktree:
branch:
depends: T0478
claims: reader / fixed-format column handling for ISO-2022-JP (cobaltite-core reader), tests
updated: 2026-12-30 04:28
---

## Brief

From T0478 (tasks/T0478-iso2022-column-split.md, Open): the COBSQL pre-scan now treats ESC sequences as zero-width units, but nobody checked whether the main reader counts columns 7/8/72/73 of fixed format right for ISO-2022-JP sources (escape sequences take bytes). Find what the dialects' manuals say a column is for such encodings, test sources with kanji near columns 7, 8, 72, 73, and fix at the source or refuse with the search recorded.
Done: tests, COBALTITE_GOLDEN=full golden, 0 warnings, docs en/zh/ja if behaviour changes, committed green (git show --stat).

## Time

## Log

- 2026-12-25 pm: created from T0478 report.

## Result

## Notes for others
- 2026-12-30 04:28 pm: done already (studies/backlog-2.tsv): tests in core/src/util.rs:358-390 count an escape as no width; tried (main binary of 29 Dec 23:43): an ISO-2022-JP source with a kanji over column 72 is refused as "counted in bytes of ISO-2022-JP, across the end of column 72" (HRLHLHDBCS01S015)
