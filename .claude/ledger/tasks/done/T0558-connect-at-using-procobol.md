---
id: T0558
title: "Pro*COBOL CONNECT ... AT db USING :s refused as OpenESQL syntax"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1
actual_min: 14
progress: 100
state: merged
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0558-connect-at-using
branch: t0558-connect-at-using
depends: T0552
commits: 13cc112af 59fddb800
claims: crates/cobaltite-ir/src/sql.rs (of_open_esql), Pro*COBOL CONNECT lowering
---

## Brief

Valid Pro*COBOL `CONNECT :u IDENTIFIED BY :p AT db USING :s` (Pro*COBOL Programmer's Guide G E-12, check the 19c page) is refused in Pro*COBOL mode as OpenESQL syntax by of_open_esql in cobaltite-ir sql.rs. Fix the classification so Pro*COBOL CONNECT ... AT ... USING lowers and runs (against Oracle, task slot), and keep OpenESQL CONNECT unchanged. Test at the default dialect with the manual page.

Done: tests naming the page, run and Java equal or Java refuses before running, docs en/zh/ja, compatibility table if support changes, 0 warnings, committed, never red.

## Time

- 2026-12-25 20:41 → 20:44 (3 min) reviewer (re-review)
- 2026-12-25 20:37 → 20:40 (3 min) procobol-engineer (review fix)

- 2026-12-25 20:33 → 20:37 (4 min) reviewer
- 2026-12-25 20:22 → 20:33 (11 min) procobol-engineer

## Log

- 2026-12-25 pm: created from T0552 "Notes for others" (tasks/T0552-closed-cursor-statements.md).

- 2026-12-25 20:27 procobol-engineer: cause found: of_open_esql (cobaltite-ir sql.rs) took the atDatabase child of connectStatement (Pro*COBOL E.9 CONNECT, 19c GUID-8E024106; 10.2 E-12) for the OpenESQL "AT after FOR". Runtime (to_database connect_at) and Java (CobolSql.connectAt) already handle it. Fix: exclude connectStatement. Tests: interp cases connect_at_a_database_using_guid_8e024106 (mock, picked up by java sql cross-check), oracle.rs connect_at_a_database_using_guid_8e024106 (run + Java JDBC). Docs databases.md en/zh/ja cite the test. Progress 50% (code+tests written, not yet run).

- 2026-12-25 20:33 procobol-engineer: EC2: check -p ir/interp/cli(oracle) --tests and --workspace --tests 0 warnings; interp sql connect_at/what_is_only_of_open_esql/autocommit_per_connection 3/3; java sql connect_at 1/1; rules manual_pages 3/3; COBALTITE_ORACLE_KEEP=1 tools/oracle-test.sh connect_at_a_database 1/1 (run + Java JDBC). target/tmp deleted. Commit 13cc112af. Progress 100%.

- 2026-12-25 20:37 reviewer: verdict MUST-FIX (1). Confirmed: `AT DB1 CONNECT :U IDENTIFIED BY :P AT DB2 USING :S` (both ATs, in no syntax: E.9 GUID-8E024106 has AT only after the user) was refused before (by of_open_esql, wrong reason) and now runs: to_database.rs:470 and CobolSql.java:7318 take self.at first and never read connect_at, so the connection is made at DB1 and DB2 is silently dropped. Fix: refuse CONNECT with both at_of(s) and its own atDatabase (sql.rs, near :239), with a cases.rs test reaching it. Checked OK: connectStatement has no arrayRows, so FOR :N AT stays refused (what_is_only_of_open_esql_is_refused unchanged); the only atDatabase in connectStatement is the user form; run/Java share precedence and connect_at; tests name GUID-8E024106; databases.md en/zh/ja agree, CJK spacing ok; no refusal text changed; trailer ok. Doubt (not blocking): `CONNECT ... AT db` without USING (E.9 keyword text allows omitting USING = default database) now runs; consistent with the manual.

- 2026-12-25 20:40 procobol-engineer: review must-fix: the lowering (sql.rs, before of_open_esql) refuses a connectStatement with a leading AT (at_of) and its own atDatabase, citing E.9 GUID-8E024106 / 10.2 3-4, E-12. Test connect_with_two_ats_is_refused_guid_8e024106 (cases.rs): Pro*COBOL (lowered_for) and default (refused) both reach the message; lowering refusal means nothing runs (run, compiled, Java share it). EC2: interp sql connect_/what_is_only 5/5, java sql connect_ 4/4, check --workspace --tests 0 warnings, target/tmp deleted. Docs databases.md en/zh/ja one line. Commit 59fddb800.

- 2026-12-25 20:44 reviewer: re-review of 59fddb800: PASS. The refusal is in Lowerer::sql (sql.rs:605), before the OpenESQL check and before lowering, so nothing runs or is shown (DISPLAY 'BEFORE' in the test is never executed); the condition (connectStatement with own atDatabase and at_of) matches exactly the case found. connect_with_two_ats_is_refused_guid_8e024106 reaches it as Pro*COBOL (lowered_for true) and as the default (refused), checks the full message with GUID-8E024106; run, compiled and Java share the lowering. databases.md en/zh/ja agree, CJK spacing ok. Nit (not blocking): zh says 'CONNECT 前后都有 AT' (before and after), en says 'before and within'; '前面和内部' would be exact.

## Result

Done (13cc112af, 59fddb800 in t0558-connect-at-using; 59fddb800 refuses AT both before and within CONNECT): of_open_esql no longer takes the AT within CONNECT for OpenESQL "AT after FOR" (Pro*COBOL 19c E.9 CONNECT GUID-8E024106; 10.2 E-12). Run time and Java already handled it, so no Java change. Tests: interp cases + Java cross-check connect_at_a_database_using_guid_8e024106 (mock); oracle.rs connect_at_a_database_using_guid_8e024106 (Oracle, run and JDBC; CONNECT AT by name and host, statements at AT, default not logged on -1012). OpenESQL refusal of FOR :N AT DB1 kept (what_is_only_of_open_esql_is_refused). Docs: databases.md en/zh/ja cite page and tests. Compatibility table unchanged: the row already claimed CONNECT; this was a defect against that claim. No refusal added or removed; no refusal text replaced.

## Notes for others
- 2026-12-25 20:21 pm: dispatched from main 5b64b76ce (batch 270 merged; load-based fill).
- 2026-12-25 20:33 pm: 13cc112af verified; review dispatched.
- 2026-12-25 20:36 pm: review must-fix (leading AT plus CONNECT ... AT: refuse, E.9 GUID-8E024106) sent back to author.
- 2026-12-25 20:41 pm: 59fddb800 verified; re-review sent to ac4a539bd40569ecc.
- 2026-12-25 20:41 pm: re-review PASS; zh nit fixed by PM (docs only); ready-to-merge at 7477a7765.
- 2026-12-25 22:03 pm: merged in batch 271b (main 45294fdc8).
