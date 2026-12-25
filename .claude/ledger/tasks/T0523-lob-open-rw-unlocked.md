---
id: T0523
title: "OPEN READ WRITE of a LOB whose row is not locked succeeds with the answers (Oracle: ORA-22292)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0523-lob-open-copy
branch: t0523-lob-open-copy
depends: T0508
claims: crates/cobaltite-description/src/sql/lob (answers path), Java LOB answers
---

## Brief

Wrong result: outside a transaction, OPEN READ WRITE of a table LOB whose row is not locked succeeds with the answers (description file), while Oracle gives ORA-22292 at the OPEN (measured by T0508). Find the page (LOB guide / Pro*COBOL 13) for ORA-22292 at OPEN; if settled, implement; else extend the T0508 point design (USQ061 or a new USQ code from the registry). Reuse lob::cannot_lock / Session::locks_maybe.

Source: tasks/T0508-lob-readonly-unlocked-points.md (Result, follow-ups). Done: code checklist of the ledger README (refusals tested at their place at default and non-default level; Java same or refused before running; docs en/zh/ja; compatibility table; measured behaviour only from Oracle Free on the task slot).

## Time
- 2026-12-25 15:49 → (open) procobol-engineer

## Log

- 2026-12-25 pm: created from T0508 report.
- 2026-12-25 15:50 procobol-engineer: started in worktree at 78e1c7f0c.

## Result

## Notes for others
- 2026-12-25 15:48 pm: dispatched (user asked to speed up high tasks).
