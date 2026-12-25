---
id: T0552
title: "Pro*COBOL: one consistent rule for statements on a closed cursor (made-up ORA-01001, CLOSE gives 0)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree:
branch:
depends: T0538
claims: crates/cobaltite-description/src/sql/to_database.rs (~967 closed-cursor FETCH), crates/cobaltite-description/src/sql.rs (~3047 FETCH answer, not_freed comment), Java CobolSql equivalents, crates/cobaltite-cli/tests/oracle.rs (T0538 comment)
---

## Brief

From the T0538 review (Log 17:47 of tasks/T0538-cursors-survive-release.md). The same state, a statement on a closed cursor, is handled three ways:
- FETCH of a cursor closed by CLOSE or COMMIT gets an ORA-01001 that Cobaltite makes up itself when a database is used (to_database.rs:967-971). A made-up SQLCODE is a misleading result.
- With answers, an explicit FETCH answer is accepted (sql.rs:3047-3051).
- CLOSE of a closed cursor gives 0 with the database, because db.close does nothing. G 14-22 forbids it only under MODE=ANSI.
- After RELEASE (T0538) all of these are refused, even with an answer.

What the guide says:
- Fetching from a closed cursor is not allowed (G 5-11, E-10), but no error code is given.
- G 14-22 covers CLOSE under MODE=ANSI.
- No allowed source runs SQLLIB, so measured is impossible.

Make one rule:
- A registered point "statement on a closed cursor", covering every cause. Refuse at the default; unguaranteed gives what the old code gave, with a warning.
- Or a plain refusal, if the manual settles it.
- Ask the PM for a USQ code; the next free one is USQ077.

Also:
- Fix two wrong comments: the not_freed comment in sql.rs claims a cursor-variable FETCH is refused; the oracle.rs test comment says EXECUTE but the test uses OPEN C2.
- Add a positive AT test: a cursor at REMOTE is freed by AT REMOTE … RELEASE.

Done means:
- Each refusal is tested at its place, at the default and a non-default level, in run and Java.
- Docs in en/zh/ja.
- 0 warnings; commit only green.

## Time
- 2026-12-25 18:40 → (open) procobol-engineer

## Log

## Result

## Notes for others
- 2026-12-25 17:47 pm: created from the T0538 review (made-up ORA-01001: misleading result, so high).
- 2026-12-25 18:39 pm: dispatched after batch 267 (main 1b7641b8d), branch t0552-closed-cursor. USQ077 free for it.
