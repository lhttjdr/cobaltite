---
id: T0522
title: "Statements after COMMIT/ROLLBACK RELEASE run instead of failing"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0522-after-release
branch: t0522-after-release
depends: T0508
claims: crates/cobaltite-description/src/sql (statement dispatch), Java CobolSql dispatch
---

## Brief

After RELEASE (Pro*COBOL guide 3-11 COMMIT RELEASE, 3-12 ROLLBACK RELEASE) the program is logged off; 3-1 says a program must log on before it queries or changes data. Today later statements still run. Refuse (or give the Oracle error, if the guide names it) every statement after RELEASE until the next CONNECT. Build a page-backed list of statements that need no session (e.g. declarations, WHENEVER, VAR, TYPE, CONTEXT ALLOCATE?). Search the guide for the error a program gets (ORA-01012 not logged on?) before choosing refuse vs Oracle error; a gap no page settles becomes a point. Rust and Java.

Source: tasks/T0508-lob-readonly-unlocked-points.md (Result, follow-ups). Done: code checklist of the ledger README (refusals tested at their place at default and non-default level; Java same or refused before running; docs en/zh/ja; compatibility table; measured behaviour only from Oracle Free on the task slot).

## Time
- 2026-12-25 15:49 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0508 report.
- 2026-12-25 15:49 procobol-engineer: started; reading dispatch code and guide pages.

## Result

## Notes for others
- 2026-12-25 15:48 pm: dispatched (user asked to speed up high tasks).
