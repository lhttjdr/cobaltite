---
id: T0508
title: "LOB COPY/LOAD >0 into a READ ONLY LOB or an unlocked row: measured points (ORA-22294, ORA-22920)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0508-lob-readonly-points
branch: t0508-lob-readonly-points
depends: T0481
claims: LOB answers mock (Rust/Java), unspecified/sql.toml, tests, docs
---

## Brief

From T0481 Result: COPY or LOAD of more than 0 into a LOB opened READ ONLY, or into a row not locked, is refused today; Oracle Free gives ORA-22294 and ORA-22920, codes DBMS_LOB does not document. Register them as points (refuse default; measured = the Oracle code with a warning), tested at the default and measured level in run and Java; docs en/zh/ja. Next free USQ code after T0473 (USQ057) - check the registry at start.

## Time

## Log

- 2026-12-25 pm: created from T0481 Result.

## Result

## Notes for others
- 2026-12-25 13:03 pm: from T0481 review: fix the citation "10.2 guide 3-11" to "3-11, 3-12" (ROLLBACK RELEASE is on 3-12) at lob.rs SessionChange::Ended doc + refusal ~708, CobolSql.java ~11079, docs en/zh/ja. Also: after RELEASE only FILE CLOSE ALL is refused; other statements still run with answers as if logged on -> check the guide and refuse them (not yet / per page) in this task if small, else report.
- 2026-12-25 13:16 pm: dispatched (main fef5e85fd).
