---
id: T0169
title: "Source columns: refuse a character across 6-8 / 72-73 outside EXEC SQL and characters of unknown byte count (MF/IBM/GC); tests for variable format, copybook, SQL INCLUDE"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: [T0157]
claims: [crates/cobaltite-cobol/src/{util,program_area}.rs, related tests]
evidence: [tasks/T0157-euc-kana-count-bytes.md Log 04:42 review findings 1-3, 5]
commits: []
updated: 2026-12-22
---

## Brief

From the T0157 review: (1) a multi-byte character across column 72/73 or 6-8 outside EXEC SQL is silently put in the earlier area (util.rs:172, program_area.rs extract) — refuse it (or find what the manuals say) with a test; (2) characters with unknown byte count (EUC-JP JIS X 0212, U+FFFD) fall back to display width for MF/IBM/GC (util.rs:156-163) — refuse; (3) tests for variable format, byte columns in a copybook and in SQL INCLUDE, a display-width dialect end to end; (5) UTF-16 --encoding: byte_encoding returns Some but counts neither bytes nor docs (util.rs:147) — decide and test. Also list in docs which GC -std values were measured (reviewer measured cobol85, cobol2002, cobol2014, rm, mvs, bs2000, xopen, ibm-strict, mf-strict, rm-strict: all bytes). Golden full at merge.

## Time

## Log

- 2026-12-22 pm: created from the T0157 review

## Result

## Notes for others
