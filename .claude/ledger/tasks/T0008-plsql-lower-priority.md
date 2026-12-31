---
id: T0008
title: "PL/SQL interpreter: remaining lower-priority gaps (item 40)"
owner: procobol-engineer
state: todo
priority: low
size:
estimate_h:
actual_min: 0
progress: 58
started: 2026-12-21
finished:
worktree:
branch:
depends: [T0007]
claims:
  - crates/cobaltite-plsql/**
evidence: []
commits: [61fea224f, b61c0d00a, 5d7e2a00f, e46ba0b78, ec58ad512]
updated: 2026-12-22 00:14
kind: code
phases: [study, design, code, unit]
---

## Brief

todo.md Pro*COBOL item 40, "Later, of lower priority":
- static SQL: more than one record target; BLOB columns; UROWID variables (refused now);
- BULK COLLECT into collections of records, other cursor expression forms;
- SQL functions/packages: NLSSORT BINARY_AI and linguistic sorts, USER, UID, SYS_CONTEXT, time zone functions, NANVL…; a Pro*COBOL LOB locator bound in a block.
Each against Oracle Free 23 with a case in tests/cases and its evidence. The ORA-01405 host-table question is a user decision (board).

## Time

- not recorded: done outside the ledger by earlier sessions (before the ledger was in use); excluded from calibration

## Log

- 2026-12-21 pm: entered from docs/todo.md
- 2026-12-21 22:30 pm: backfilled from batch 186 (main 2bd51970e), done outside the ledger: BULK COLLECT into collections of records (61fea224f); RETURNING INTO in FORALL and with more than one record target (b61c0d00a); USER, UID, SYS_CONTEXT, SYS_GUID with [database.session] (5d7e2a00f); time zones (e46ba0b78); BINARY_FLOAT, BINARY_DOUBLE and NANVL (ec58ad512).
- 2026-12-21 22:30 pm: progress 58% = 7 of 12 items of the brief. Left: BLOB columns; UROWID variables; other cursor expression forms; NLSSORT BINARY_AI and linguistic sorts; a Pro*COBOL LOB locator bound in a block. Newly found (todo.md): static MERGE with RETURNING INTO (parser refuses; Oracle runs it); time zone regions such as Europe/Paris (need the time zone file, refused).

- 2026-12-22 00:14 pm: user decision (2026-12-22, relayed): the interpreter gives ORA-01405 too, as the database path does, for a CHAR host-table element after the first that is padded to 2000 characters while the first is not; pin it with apps/cobaltite-cli/tests/oracle/hosttab so the two paths behave the same (evidence.md "PL/SQL: host tables in a block"). Still low priority.

## Result

## Notes for others
- 2026-12-25 23:35 pm: user decision (Q40): keep the present scope; remaining gaps low priority, done only when there is room.
- 2026-12-30 04:24 pm: takes over T0475 (tasks/done/T0475-plsql-q-quote.md): Not done, against the ground in scores.tsv: the lexer reads it, the parser refuses; in EXEC SQL it is refused on purpose (cases.rs:1759).
