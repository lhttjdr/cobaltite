---
id: T0508
title: "LOB COPY/LOAD >0 into a READ ONLY LOB or an unlocked row: measured points (ORA-22294, ORA-22920)"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 1
actual_min: 0
started: 2026-12-25 13:16
updated: 2026-12-25 13:45
progress: 50
state: running
worktree: ../koopa-rs-t0508-lob-readonly-points
branch: t0508-lob-readonly-points
depends: T0481
claims: LOB answers mock (Rust/Java), unspecified/sql.toml, tests, docs
---

## Brief

From T0481 Result: COPY or LOAD of more than 0 into a LOB opened READ ONLY, or into a row not locked, is refused today; Oracle Free gives ORA-22294 and ORA-22920, codes DBMS_LOB does not document. Register them as points (refuse default; measured = the Oracle code with a warning), tested at the default and measured level in run and Java; docs en/zh/ja. Next free USQ code after T0473 (USQ057) - check the registry at start.

## Time
- 2026-12-25 13:16 → (open) procobol-engineer

## Log
- 2026-12-25 13:17 procobol-engineer: started in worktree at fef5e85fd.
- 2026-12-25 13:45 procobol-engineer: codes USQ058 (READ ONLY) and USQ059 (row not locked) taken: main has up to USQ055, T0455 holds USQ056, T0473 USQ057, T0509 none. Measured on Oracle Free 23.26.4 (task container, sqlplus DBMS_LOB, scratch probe): COPY/LOADFROMFILE >0 RO -> ORA-22294 (LOB stays open, unchanged), unlocked -> ORA-22920, RO+unlocked -> 22294 (mode first), CLOB and BLOB alike; also with nothing left of the source (empty source, src offset past end) -> same errors; temporary RO -> ORA-24823 (also before 22289 of an unopened BFILE); table LOB RO or unlocked with unopened/nonexistent BFILE -> 22289 first; LOADFROMFILE past file end -> ORA-22993/22994 (DB path caps, guide 13-14 says no error: consistent); OPEN READ WRITE of an unlocked row -> ORA-22292 at OPEN (not checked by the mock: follow-up). Code written: lob.rs copied_into/not_temporary_read_only, Java copiedInto, sql.toml USQ058/USQ059, tests cases.rs lob_read_only_and_unlocked, oracle.rs lob_points_measured_usq058_usq059, unspecified_sql.rs; 3-11 -> 3-11, 3-12 (guide 10.2 pdf p. 3-11 COMMIT RELEASE, 3-12 ROLLBACK RELEASE) in lob.rs, CobolSql.java, cases.rs. progress 50 (code+tests written, not compiled; docs left).

- 2026-12-25 pm: created from T0481 Result.

## Result

## Notes for others
- 2026-12-25 13:03 pm: from T0481 review: fix the citation "10.2 guide 3-11" to "3-11, 3-12" (ROLLBACK RELEASE is on 3-12) at lob.rs SessionChange::Ended doc + refusal ~708, CobolSql.java ~11079, docs en/zh/ja. Also: after RELEASE only FILE CLOSE ALL is refused; other statements still run with answers as if logged on -> check the guide and refuse them (not yet / per page) in this task if small, else report.
- 2026-12-25 13:16 pm: dispatched (main fef5e85fd).
