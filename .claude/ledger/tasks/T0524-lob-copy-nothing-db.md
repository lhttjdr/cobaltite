---
id: T0524
title: "LOB COPY/LOAD of nothing: database path skips, answers pad; databases.md wording"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0523-lob-open-copy
branch: t0523-lob-open-copy
depends: T0508
claims: crates/cobaltite-description/src/sql (database LOB path), lob answers, docs/using/input/databases.md
---

## Brief

(b) With a database, run skips COPY or LOAD when nothing is left in the source and gives no error, even into READ ONLY or unlocked; DBMS_LOB gives the error there. (c) The answers pad with fillers for a COPY of nothing at an offset past the end; the database path writes nothing. Make run (database), answers and Java agree with the guide (13-10, 13-14) or with the T0508 decision for 'nothing left to copy'. (d) databases.md en/zh/ja: 'a locator got without FOR UPDATE can be written' (loberr.cbl) holds only because FOR UPDATE already locked that row in the same transaction; reword.

Source: tasks/T0508-lob-readonly-unlocked-points.md (Result, follow-ups). Done: code checklist of the ledger README (refusals tested at their place at default and non-default level; Java same or refused before running; docs en/zh/ja; compatibility table; measured behaviour only from Oracle Free on the task slot).

## Time
- 2026-12-25 15:49 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0508 report.

## Result

## Notes for others
- 2026-12-25 15:48 pm: dispatched together with T0523 (same lob answers files), same agent and branch, after T0523.
