---
id: T0447
title: "COBSQL CSTOP (kzt1742952534548): allow once a test shows every path rolls back at an abnormal end"
owner: procobol-engineer
priority: medium
size: M
estimate_h: 1.5
actual_min: 51
progress: 100
started: 2026-12-25 09:38
finished: 2026-12-25 10:35
commits: [e95581250, 8c65c0ee6, 8e5333f46]
updated: 2026-12-25 10:35
state: merged
worktree: ../koopa-rs-t0447-cobsql-cstop
branch: t0447-cobsql-cstop
depends: [T0380]
claims: [crates/cobaltite-runtime/src/sql*, COBSQL directive handling]
---

## Brief

From docs/todo.md (section Pro*COBOL, COBSQL). Today refused. Needs tests for every abnormal-end path (run, compiled, Java) before it is accepted.

## Time
- 2026-12-25 09:38 → 10:15 procobol-engineer (37 min)
- 2026-12-25 10:20 → 10:29 procobol-engineer (9 min)
- 2026-12-25 10:30 → 10:35 procobol-engineer (5 min)

## Log

- 2026-12-25 pm: created from todo items without a task (user: 必须做).
- 2026-12-25 09:49 procobol-engineer: pages read (kzt1742952534548 VC 11/12, ED 11/12; Pro*COBOL 26 3.5, 3.6, 3.9: Oracle rolls back what a program ending unusually did not commit). Paths: run (ODPI-C, connection dropped or socket closed), compiled (process::exit, server ends session), Java (System.exit, no close so no JDBC commit-on-close). Decision: accept CSTOP as no-op, pinned by Oracle test per path. Code+tests+docs written; progress 60 (code/docs done, tests not run).
- 2026-12-25 10:15 procobol-engineer: (stamped at the end; time was not taken then) EC2: rules --test cobsql 18/18; interp --test sql cobsql 2/2 (new cobsql_cstop_kzt1742952534548); java --test sql cobsql 2/2; check -p cobaltite-cli --features oracle --tests and --workspace --tests: 0 warnings. Oracle run (cstop filter, task slot) started.
- 2026-12-25 10:15 procobol-engineer: (stamped at the end; time was not taken then) Oracle run 1 (needs COBALTITE_ORACLE_KEEP=1 to reuse the kept container, else port 1521 clash): every rollback and lock check passed (run, compiled, Java; COMMIT case kept 1 row); failures only my expectations: MF note on stderr, file needs [files] in the description, SQL line cut at column 73. Fixed; rerun.
- 2026-12-25 10:15 procobol-engineer: Oracle run 2: run and compiled pass; Java refuses [files] in a description, so Java gets one without it. Run 3 (task slot, COBALTITE_ORACLE_KEEP=1, filter cstop): cli --test oracle 1/1 passed. check -p cobaltite-cli --features oracle --tests 0 warnings; rules --test manual_pages 3/3. Committed e95581250. progress 100 (code, tests on every path, docs done).
- 2026-12-25 10:29 procobol-engineer: review fix (must-fix: kzt Comments "not available on UNIX"): CSTOP/CSP in each form taken only with platform Windows; UNIX refused citing the page; no platform refused with Platform::HOW_TO_SET (cobsql::take gets the platform from Settings). Tests: rules cobsql 18/18 (cobsql_cstop: Windows/UNIX/none), interp cobsql 18/18 (new cobsql_cstop_by_platform), interp sql cobsql 2/2 and java sql cobsql 2/2 (case with platform Windows), manual_pages 3/3, Oracle cstop 1/1 (Windows rule file); check workspace and cli --features oracle 0 warnings. Java comment in oracle.rs made neutral (T0479). Docs en/zh/ja. Commit 8c65c0ee6.
- 2026-12-25 10:35 procobol-engineer: CSTART fix (PM): CSTART/CST in each form only on Windows, refused on UNIX (ozg1742952534466 Comments) and without platform (HOW_TO_SET); shared arm with CSTOP. Scanned all COBSQL option pages (vso + each option, VC 11/12, ED 11/12): only CSTART and CSTOP mention UNIX. Tests: rules cobsql 19/19 (new cobsql_cstart; helper only_on_windows), interp cobsql 18/18 (cobsql_cstart_cstop_by_platform), interp sql cobsql 2/2, java sql cobsql 2/2, manual_pages 3/3 after removing zir1742952510930 from manual_pages_exempt.tsv (now named by code); check workspace and cli --features oracle 0 warnings. Oracle not rerun (CSTART not in it; CSTOP path unchanged in behaviour, rules test covers it). Commit 8e5333f46.

## Result

Commits e95581250, 8c65c0ee6 (review fix) and 8e5333f46 (CSTART) on t0447-cobsql-cstop (based on t0380-ub-sql-measure). CSTOP/CSP are taken on Windows and change nothing there (refused on UNIX, as the Comments of kzt1742952534548 say "This directive is not available on UNIX", and without a platform, with Platform::HOW_TO_SET): the stop run module rolls back at an abnormal end (kzt1742952534548, same text VC 11.0/12.0, ED 11.0/12.0), and every path already ends with uncommitted work rolled back, as Oracle does (Pro*COBOL Developer's Guide 26, 3.5, 3.6, 3.9). No runtime code change; refusal removed in crates/cobaltite-rules/src/cobsql.rs.
- Tests: apps/cobaltite-cli/tests/oracle.rs cstop_abnormal_end_rolls_back_kzt1742952534548 (run, compiled, Java x run-time error status 35, refusal AL32UTF8 bytes, STOP RUN without COMMIT: no row, table lockable at once; COMMIT then error: row kept) 1/1 with Oracle task slot; interp --test sql cobsql 2/2 (new cobsql_cstop_kzt1742952534548); java --test sql cobsql 2/2; rules --test cobsql 18/18; manual_pages 3/3; check --workspace --tests and -p cobaltite-cli --features oracle --tests 0 warnings.
- Docs en/zh/ja: dialects/compatibility/README.md (COBSQL paragraph; version-table row unchanged, it does not name CSTOP), evidence/sql.md; docs/todo.md item removed.
- Pages with "This directive is not available on UNIX" among the COBSQL option pages: only CSTART (ozg1742952534466) and CSTOP (kzt1742952534548); both are now taken only on Windows. None of the other option pages (vso1742952352784, pbg, vcn, jpd, tql, lyg, vue, fcx, oxs, wqe, tjc, ury, onn, rsu, ysj) mentions UNIX.
- Not run: the full Oracle suites (only the cstop filter), full workspace tests.

## Notes for others
- 2026-12-25 10:29 procobol-engineer: CSTART (ozg1742952534466) has the same Comments ("not available on UNIX") and is still taken on every platform (cobsql.rs, options which do nothing). Not changed here (outside the must-fix); same fix would apply. (Done 10:35 in 8e5333f46.)
- 2026-12-25 10:15 procobol-engineer: found while testing, not fixed (outside T0447): a program translated to Java opens the file of the ASSIGN name when the description has no [files], while `run` and compiled refuse it ("the description of the input does not tell where the file ... is"); and Java refuses a description with [files] ("files is not taken by a program translated to Java"). Java should refuse where run refuses. Worth a task (Java file location).
- 2026-12-25 09:38 pm: dispatched code-first (box down; user 09:36 "派").
- 2026-12-25 10:16 pm: e95581250 verified; review dispatched. Java file-location divergence -> T0479.
- 2026-12-25 10:20 pm: review (a5b64c9bc792818fa) handed back 1 must-fix: kzt1742952534548 Comments says CSTOP not available on UNIX; refuse on unix / no platform (HOW_TO_SET), accept on windows, tests + docs. Sent back to author.
- 2026-12-25 10:30 pm: fix 8c65c0ee6 verified (clean). CSTART (ozg1742952534466) has the same UNIX Comments: author asked to fix it in this task, and to scan other accepted COBSQL directives.
- 2026-12-25 10:35 pm: 8e5333f46 (CSTART) verified, clean; re-review sent to a5b64c9bc792818fa.
- 2026-12-25 10:36 pm: re-review passed (8e5333f46); ready-to-merge; offered to batch 254.
- 2026-12-25 10:44 pm: merged in batch 254 (main 70ef8562f).
