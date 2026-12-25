---
id: T0332
title: "Pro*COBOL: cursor variables (SQL-CURSOR) fetched into PIC N where NLS_LANG lacks database characters"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 43
progress: 100
state: merged
worktree: ../koopa-rs-t0332-picn-cursor-vars
branch: t0332-picn-cursor-vars
depends: [T0324]
claims: [crates/cobaltite-description (cursor variable fetch), crates/cobaltite-java SQL runtime (cursor variables), apps/cobaltite-cli/tests/oracle* (new programs)]
evidence: T0324 Result (open from round 1: cursor variables into PIC N still refused); input.md PIC N receive section; Pro*COBOL Developer's Guide 26 14.8.5; Programmer's Guide 10.2 6-25, 4-36
commits: [e3a15ae7a, de5107782]
updated: 2026-12-23 15:12
started: 2026-12-23 14:22
finished: 2026-12-23 15:12
---

## Brief

T0324 made PIC N receive in the national character set for ordinary cursors, RETURNING and descriptors; cursor variables into PIC N are still refused when NLS_LANG lacks characters of the database. Make them receive the same way in Rust and Java, or keep the refusal with the page if the manual does not settle it. Tests on both Oracle containers; docs en/zh/ja.

## Time
- 2026-12-23 14:22 → 15:00 procobol-engineer (38 min)
- 2026-12-23 15:07 → 15:12 procobol-engineer (5 min)
- 2026-12-23 15:02 → 15:07 rules-reviewer (5 min, review)

## Log

- 2026-12-23 pm: created from T0324 Open.
- 2026-12-23 14:22 procobol-engineer: started; reading T0324 Result and the cursor-variable refusal code.
- 2026-12-23 14:34 procobol-engineer: design: vendor oracle ResultSet::define (Stmt::define_again) redefines a ref cursor before any row; Database::nationals at the first FETCH of a cursor variable (Open.nationals per opening); later FETCH: PIC X of a defined-national column refused, PIC N of a non-national column keeps national_lossless refusal. Java: Database.nationals, CobolSql mirror. check workspace + cli/description oracle: 0 warnings.
- 2026-12-23 14:47 procobol-engineer: run 1: cli oracle 9/10 (Rust run/compiled/answers all pass incl. DATE RR-MM-DD), oracle_sjis 3/3; Java picn-curvar: DATE via defineColumnType on the ref cursor statement -> ORA-17028 'Cannot do new defines until the current ResultSet is closed' (ojdbc11 23.26.4). Java CHAR data via getNString is the server's Unicode conversion, no define needed. DATE/RAW/BINARY of a cursor variable into PIC N refused in Java (picn-curvar-date in REFUSED_IN_JAVA). progress 70% (code+tests written, docs en/zh/ja done, rerun pending).
- 2026-12-23 14:48 procobol-engineer: run 2 started (cli oracle+sjis, java sql).
- 2026-12-23 14:55 procobol-engineer: run 2: oracle_sjis 3/3 (20 programs incl. picn-variable-8790); cli oracle red only from picn-curvar-date (missing PWD in my new program, fixed). Run 3 had Java diffs in descvals/samecharset-lobwrite/scroll, unrelated: merge-228 and t0335 ran oracle tests on the same containers at the same time (ps). Run 4 alone: cli oracle 10/10. java sql 148/148, manual_pages 3/3, check workspace --tests 0 warnings, cli --features oracle --tests 0 warnings.
- 2026-12-23 15:00 procobol-engineer: committed e3a15ae7a; ec2 line removed (26 min); box left up.
- 2026-12-23 15:07 procobol-engineer: review fixes started: RAW/BINARY_FLOAT/BINARY_DOUBLE Java refusal programs; compatibility BINARY_DOUBLE.
- 2026-12-23 15:12 procobol-engineer: review fixes de5107782: oracle/picn-curvar-raw, -bfloat, -bdouble (run/compiled RAW 0102AB, 1.5E+000; Java refused, REFUSED_IN_JAVA); compatibility en/zh/ja BINARY_DOUBLE; input.md test lists. check workspace + cli oracle 0 warnings, java sql 148/148, cli oracle 10/10 (flock /tmp/cobaltite-oracle.lock).
- 2026-12-23 15:07 rules-reviewer: review of e3a15ae7a: pass with 3 minor findings (untested Java RAW/BINARY_* refusals; BINARY_DOUBLE missing from compatibility.md en/zh/ja; pre-existing Java DATE-from-cursor-variable divergence to a follow-up task).

## Result

Commits e3a15ae7a and de5107782 (review fixes: RAW/BINARY_FLOAT/BINARY_DOUBLE Java refusal programs, compatibility BINARY_DOUBLE) on t0332-picn-cursor-vars (from t0324-picn-receive 2ed782ac5).

Done:
- The first FETCH of a cursor variable (opened by a block or a stored procedure) defines the columns it puts into PIC N as NVARCHAR2 before any row is fetched, as OPEN does for a cursor (14.8.5; 10.2 6-25 "as you would from a static cursor"). Reopened by a block, it starts anew (Open.nationals per opening).
- Rust: vendor/oracle `ResultSet::define` + `Stmt::define_again` (README.cobaltite.md updated); `Database::nationals` (Oracle, Logged "nationals" entry, Interpreted, InText); to_database `defines`.
- Refused before fetching (Rust and Java): a later FETCH into PIC X (takes bytes) of a column the first FETCH defined national; a later FETCH into PIC N of a column not defined national where NLS_LANG is lossy (national_lossless, as before); LONG/CLOB into PIC N via a cursor variable (national_refused, as for cursors).
- Java: `Database.nationals` (Jdbc, Logged), CobolSql mirror. CHAR data of a ref cursor comes as the server's Unicode characters (getNString), so no define is needed. A DATE/RAW/BINARY_FLOAT/BINARY_DOUBLE of a cursor variable into PIC N is refused in Java: ojdbc11 23.26.4 answers defineColumnType on the ref cursor statement with ORA-17028 (measured).
- Tests: oracle/picn-curvar (block 2 FETCHes with PIC X beside, stored procedure, reopened; run, compiled, answers, Java), oracle/picn-curvar-date (RR-MM-DD; REFUSED_IN_JAVA), oracle-refused/picn-variable (rewritten: first FETCH into PIC X, later into PIC N), picn-variable-mixed, picn-variable-clob (both in REFUSED_ALSO_IN_JAVA), oracle-sjis/picn-variable-8790 (X'8790' via a cursor variable is U+2252; PROGRAM_COUNT 19 -> 20).
- EC2: check --workspace --tests 0 warnings, cli --features oracle --tests 0 warnings; cli --test oracle 10/10; oracle_sjis 3/3; java --test sql 148/148; rules manual_pages 3/3.
- Docs en/zh/ja: input.md (PIC N receive: cursor variable bullet, refusals, tests), compatibility.md Pro*COBOL bullet (T0332). Version table cells unchanged (no level change).
- Outside the stated claims: vendor/oracle (src/row.rs, src/statement.rs, README.cobaltite.md), needed to redefine a ref cursor; apps/cobaltite-cli/tests/oracle_sjis.rs PROGRAM_COUNT (also claimed by T0328: trivial conflict, the sum of both additions).

Open:
- Possibly a pre-existing Java difference, not verified: a DATE/RAW of a cursor variable into PIC X; Rust defines it as VARCHAR2 by the block's for_rows, Java applies no defines to ref cursors (getString of the driver). Worth one test program in a later task.
- description --features oracle unit tests not rerun (no unit test touched; covered by cli oracle).

## Notes for others
- 2026-12-23 14:22 pm: dispatched from t0324-picn-receive 2ed782ac5; runs beside T0328 (T0328 is tests-only; docs conflicts expected trivial).
- 2026-12-23 15:00 procobol-engineer (for PM/T0328): oracle_sjis.rs PROGRAM_COUNT 19 -> 20 (one program, picn-variable-8790); at merge with T0328 add both counts. docs/input.md (en/zh/ja) PIC N receive Tests bullet changed.
- 2026-12-23 15:00 procobol-engineer (for PM): oracle tests of several worktrees ran on the same containers at once (merge-228, t0335, T0332) and gave false Java diffs (descvals, samecharset-lobwrite, scroll); a lock or separate containers per run would avoid it.
- 2026-12-23 15:01 pm: e3a15ae7a verified; vendor/oracle edits accepted for review; to rules-reviewer. T0337 dispatched from this branch + t0334.
- 2026-12-23 15:07 pm: review passed; findings 2,3 sent back (small); finding 1 -> T0344.
- 2026-12-23 15:13 pm: de5107782 verified; ready-to-merge (batch 230).
- 2026-12-23 15:47 pm: merged in batch 230 (main 56b187d37, pushed).
