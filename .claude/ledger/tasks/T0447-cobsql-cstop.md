---
id: T0447
title: "COBSQL CSTOP (kzt1742952534548): allow once a test shows every path rolls back at an abnormal end"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 37
progress: 100
started: 2026-12-25 09:38
finished: 2026-12-25 10:15
commits: [e95581250]
updated: 2026-12-25 10:15
state: running
worktree: ../koopa-rs-t0447-cobsql-cstop
branch: t0447-cobsql-cstop
depends: [T0380]
claims: [crates/cobaltite-runtime/src/sql*, COBSQL directive handling]
---

## Brief

From docs/todo.md (section Pro*COBOL, COBSQL). Today refused. Needs tests for every abnormal-end path (run, compiled, Java) before it is accepted.

## Time
- 2026-12-25 09:38 → 10:15 procobol-engineer (37 min)

## Log

- 2026-12-25 pm: created from todo items without a task (user: 必须做).
- 2026-12-25 09:49 procobol-engineer: pages read (kzt1742952534548 VC 11/12, ED 11/12; Pro*COBOL 26 3.5, 3.6, 3.9: Oracle rolls back what a program ending unusually did not commit). Paths: run (ODPI-C, connection dropped or socket closed), compiled (process::exit, server ends session), Java (System.exit, no close so no JDBC commit-on-close). Decision: accept CSTOP as no-op, pinned by Oracle test per path. Code+tests+docs written; progress 60 (code/docs done, tests not run).
- 2026-12-25 10:15 procobol-engineer: (stamped at the end; time was not taken then) EC2: rules --test cobsql 18/18; interp --test sql cobsql 2/2 (new cobsql_cstop_kzt1742952534548); java --test sql cobsql 2/2; check -p cobaltite-cli --features oracle --tests and --workspace --tests: 0 warnings. Oracle run (cstop filter, task slot) started.
- 2026-12-25 10:15 procobol-engineer: (stamped at the end; time was not taken then) Oracle run 1 (needs COBALTITE_ORACLE_KEEP=1 to reuse the kept container, else port 1521 clash): every rollback and lock check passed (run, compiled, Java; COMMIT case kept 1 row); failures only my expectations: MF note on stderr, file needs [files] in the description, SQL line cut at column 73. Fixed; rerun.
- 2026-12-25 10:15 procobol-engineer: Oracle run 2: run and compiled pass; Java refuses [files] in a description, so Java gets one without it. Run 3 (task slot, COBALTITE_ORACLE_KEEP=1, filter cstop): cli --test oracle 1/1 passed. check -p cobaltite-cli --features oracle --tests 0 warnings; rules --test manual_pages 3/3. Committed e95581250. progress 100 (code, tests on every path, docs done).

## Result

Commit e95581250 on t0447-cobsql-cstop (based on t0380-ub-sql-measure). CSTOP/CSP are taken and change nothing: the stop run module rolls back at an abnormal end (kzt1742952534548, same text VC 11.0/12.0, ED 11.0/12.0), and every path already ends with uncommitted work rolled back, as Oracle does (Pro*COBOL Developer's Guide 26, 3.5, 3.6, 3.9). No runtime code change; refusal removed in crates/cobaltite-rules/src/cobsql.rs.
- Tests: apps/cobaltite-cli/tests/oracle.rs cstop_abnormal_end_rolls_back_kzt1742952534548 (run, compiled, Java x run-time error status 35, refusal AL32UTF8 bytes, STOP RUN without COMMIT: no row, table lockable at once; COMMIT then error: row kept) 1/1 with Oracle task slot; interp --test sql cobsql 2/2 (new cobsql_cstop_kzt1742952534548); java --test sql cobsql 2/2; rules --test cobsql 18/18; manual_pages 3/3; check --workspace --tests and -p cobaltite-cli --features oracle --tests 0 warnings.
- Docs en/zh/ja: dialects/compatibility/README.md (COBSQL paragraph; version-table row unchanged, it does not name CSTOP), evidence/sql.md; docs/todo.md item removed.
- Not run: the full Oracle suites (only the cstop filter), full workspace tests.

## Notes for others
- 2026-12-25 10:15 procobol-engineer: found while testing, not fixed (outside T0447): a program translated to Java opens the file of the ASSIGN name when the description has no [files], while `run` and compiled refuse it ("the description of the input does not tell where the file ... is"); and Java refuses a description with [files] ("files is not taken by a program translated to Java"). Java should refuse where run refuses. Worth a task (Java file location).
- 2026-12-25 09:38 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 10:16 pm: e95581250 verified; review dispatched. Java file-location divergence -> T0479.
- 2026-12-25 10:20 pm: review (a5b64c9bc792818fa) handed back 1 must-fix: kzt1742952534548 Comments says CSTOP not available on UNIX; refuse on unix / no platform (HOW_TO_SET), accept on windows, tests + docs. Sent back to author.
