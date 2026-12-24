---
id: T0380
title: "UB SQL follow-up: measure USQ006/007/008 on Oracle Free"
owner: procobol-engineer
priority: medium
size: S
estimate_h: 2.0
actual_min: 34
progress: 90
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0380-ub-sql-measure
branch: t0380-ub-sql-measure
depends: T0362
commits: [bed9e4ab3, 44e03a63e, 6861f2c8a]
claims: crates/cobaltite-rules/unspecified/sql.toml, crates/cobaltite-runtime/src/sql*, docs/unspecified-inventory.tsv (USQ rows)
---

## Brief

Left open by T0362 (see its Result and Log 07:25): USQ006/007/008 can be measured on Oracle Free (allowed source) but need recorded values and code; USQ012, 014, 015, 048, 050 are not yet routed through the registry; sibling refusals missing from the inventory. Measured values go in the registry with source and version; tests at each place; docs en/zh/ja. Oracle runs under flock /tmp/cobaltite-oracle.lock.

## Time

- 2026-12-25 07:22 → 07:48 procobol-engineer (26 min)
- 2026-12-25 07:54 → 08:02 procobol-engineer (8 min)
- 2026-12-25 07:49 → 07:53 rules-reviewer (4 min, review)
- 2026-12-25 08:03 → 08:07 rules-reviewer (4 min, re-review)

## Log

- 2026-12-24 pm: created from T0362's Open item.
- 2026-12-25 07:46 procobol-engineer: (logged late) measured on Oracle Free 23.26.4 (task container, sqlplus DBMS_LOB): CLOB OPEN twice -> ORA-22293 in all 4 mode pairs, stays open; BFILE OPEN twice -> no error, isopen 1, one CLOSE closes, counted once of SESSION_MAX_OPEN_FILES=10; READ unopened BFILE -> ORA-22289 FILEREAD, LOADFROMFILE -> ORA-22289 LOADFROMFILE, GETLENGTH unopened works (5).
- 2026-12-25 07:46 procobol-engineer: code: sql.toml values+measured for USQ006-008; lob.rs measured_lob (refuse/accept with notice, text only for NLS_LANG AMERICAN); CobolSql.java same + runtime warnings at exit; Unspecified.java regenerated; tests cases.rs (both levels+unguaranteed, measured values, Japanese refusal), java sql.rs warning test, oracle.rs lob_points_measured_usq006_usq007_usq008, rules unspecified_sql. Claims widened to the code of the points: cobaltite-description/src/sql/lob.rs, sql.rs comment, CobolSql.java, Unspecified.java, tests (no running task claims them). progress 60 (code done, tests running, docs next).
- 2026-12-25 07:46 procobol-engineer: EC2 (no DB): cargo check --workspace --tests 0 warnings; cobaltite-rules unspecified_sql+manual_pages+docs_contents 11/11; cobaltite-java unspecified 2/2; interp sql lob 2/2; java sql lob 3/3 (one fix: BUF initialised in test). Oracle: lob_points_measured_usq006_usq007_usq008 1/1 (DB, answers default+measured, Java answers+JDBC). Docs en/zh/ja: unspecified-behaviour, evidence/sql, compatibility note 17; inventory USQ006-008 rows. Commit bed9e4ab3. progress 90 (full Oracle suite running).
- 2026-12-25 07:48 procobol-engineer: full Oracle suite green (50+13+17+7); Result written; state review.
- 2026-12-25 07:53 rules-reviewer: review of bed9e4ab3 44e03a63e: MUST-FIX, one item. (1) Compiled programs: cobaltite-native runs EXEC SQL through the same cobaltite-description lob.rs (Sql::unspecified filled at cobaltite-ir sql.rs:968 from the compile-time policy), so `compile --unspecified USQ=measured` executes the Oracle behaviour of measured_lob (ORA-22293/22289, second BFILE OPEN ignored) and note() records a notice nobody prints (take_reached only in cli run.rs:294, java.rs:64, main.rs:1667; none in cobaltite-native/llvm): an accepted point without its warning, against design.md. New in this task for USQ006-008 (USQ051 has the same older gap). Fix, either: (a) preferred, fixes the source: the native runtime prints the reached notices at program end as run does (also covers USQ051 and native UOO points); or (b) as T0426 did for UCA001 (emit.rs): refuse compilation when a statement's Sql::unspecified accepts USQ006/007/008 (USQ051) and it is LOB OPEN / LOB READ / LOB LOAD FROM FILE (USQ051: block or CALL giving a CHARF). Either way a compile test (apps/cobaltite-cli/tests/compile.rs) at default and at measured, and drop the "Not yet" bullet in en/zh/ja. Checked OK: values match the measurements and tests; each point driven by a program at default, unguaranteed and measured (cases.rs, interp + Java), JAPANESE refusal for 007/008, 006 accepted; Oracle test pins DB vs answers vs Java incl. warnings; refusal before any state change (open_file before changed(); stdout empty); Java mirrors Rust; Unspecified.java regenerated; table/counts en/zh/ja agree; inventory rows and lines (lob.rs:716/728/773) right; CJK spacing ok; no vendor comparison. Doubts, not blocking: open_file notes USQ008 before the bfiles check and before LOAD's changed() (USQ004 / READ ONLY), so a warning can be counted for a statement then refused for another reason; a zero-amount READ/LOAD of an unopened BFILE is refused at default and warns at measured though no value is applied (follows run-with-database).

- 2026-12-25 08:02 procobol-engineer: review fix 6861f2c8a: native runtime (described.rs exit) prints run-time reached notices as run does (closes USQ051 gap too, untested for it); USQ008 notice deferred until the measured value is taken (zero-amount LOAD/READ and bfiles/target refusals give no notice; default still refuses zero-amount). Tests: tests/compile sql-oracle-lob-measured + sql-oracle-lob-refused (compiled == run) in compiled_programs_do_what_run_does 1/1 (309 programs), compile 13 others ok; interp sql lob 2/2, java sql lob 3/3; cargo check 0 warnings; Oracle suite 50+13+17+7 ok. Docs en/zh/ja: Not yet bullet replaced. state review.
- 2026-12-25 08:07 rules-reviewer: re-review of 6861f2c8a: MUST-FIX, one item. (1) USQ008 zero amount (lob.rs:690-695 LOAD, 843 READ; CobolSql.java ~11001, ~11129): refused at the default (so it is the point), but at measured accepted with no notice, and the value applied (LOAD: nothing, no error; READ past the end: 1403) was never measured on Oracle: evidence/sql.md T0380 records ORA-22289 only with data; "the database is then not asked" is Cobaltite's own DB path (oracle.rs:1119 amount==0, lob/database.rs:194 asked==0), not Oracle. Against design.md (measured = the value measured on an allowed source, with a warning; without a source still refused). Fix: measure on Oracle Free DBMS_LOB.READ with offset > length and LOADFROMFILE with src_offset > length on an unopened BFILE; if no error / NO_DATA_FOUND, keep the result and note the USQ008 notice (point reached, measured value used); if ORA-22289, the zero case gives ORA-22289 (and the skips at oracle.rs:1119 / database.rs:194 are wrong for the DB path too); without a measurement refuse at measured. Docs bullet en/zh/ja accordingly. In the same fix: Java's zero-case warning is untested (ran() in cobaltite-java/tests/sql.rs does not compare Java stderr with the interpreter's reached; `unasked` checks only cobaltite_interp::reached()); add zero steps to accepted_lob_points_warn_as_run_does_13_14_13_16 or compare warnings in ran(). Checked OK: described.rs exit prints take_reached as "warning: <text> (reached n times)", same text as cli unspecified::lines, in order of first notice, after the refusal text and before "not used", as run.rs:538-546; compile.rs compares run and compiled stdout/stderr/exit in full for both new programs (default refuses before output, no warning; measured pins 3 warnings, each 1 time, so the zero steps give none); USQ051: docs make no compiled claim (unspecified-behaviour.md 479-487 silent; the removed "Not yet" bullet only named it), so untested but unclaimed is acceptable; Java mirrors Rust (decision before the bfiles check, noted only when data is asked); docs en/zh/ja agree, CJK spacing ok; no vendor comparison. Doubt, not blocking: native exit prints every notice of the process, the interpreter only those taken per operation (place()); a notice given outside an operation would print compiled but not in run. Ledger note for PM: this file has ~770 lines of Rust source pasted under "## Log addendum" (lines 37-807); not touched.

## Result

Commits bed9e4ab3, 44e03a63e on t0380-ub-sql-measure.
- USQ006/007/008 measured on Oracle Database Free 23.26.4: BFILE OPEN twice no error (stays open, counted once, one CLOSE closes); LOB OPEN twice ORA-22293; READ/LOAD of unopened BFILE ORA-22289 (FILEREAD/LOADFROMFILE). sql.toml values + [[measured]]; description lob.rs measured_lob (refuse default/unguaranteed; measured executes with notice; message texts only for NLS_LANG AMERICAN, else refused); CobolSql.java same plus run-end warnings like run; Unspecified.java regenerated.
- Tests: rules unspecified_sql+manual_pages+docs_contents 11/11; java unspecified 2/2; interp sql lob 2/2; java sql lob 3/3; cargo check --workspace --tests 0 warnings; Oracle suite (tools/oracle-test.sh, task slot, KEEP=1) 50+13+17+7 passed, incl. lob_points_measured_usq006_usq007_usq008.
- Docs en/zh/ja: unspecified-behaviour (Points of EXEC SQL, table), evidence/sql (T0380 record), compatibility note 17; inventory USQ006-008 rows.
- Review fix 6861f2c8a: compiled programs now print run-time reached warnings like run (tests/compile sql-oracle-lob-measured/-refused); USQ008 notice only when the measured value is taken.
- Open: USQ012/014/015/048/050 routing and inventory siblings of the original title not done (dispatch narrowed to 006-008). Claims widened to lob.rs, sql.rs comment, CobolSql.java, Unspecified.java and tests (no other task claims them).

## Notes for others
- 2026-12-24 10:05 pm: from T0362 review: USQ013 (to_database.rs:579) refuses after the database already ran the statement (no row returned); move the decision before execution.
- 2026-12-24 10:53 pm: brief addition (lesson of 2026-12-24 round): every registered point needs a test that drives a program to its refusing place and pins the code (point()/unspecified_text), at the default and a non-default level, test name/comment citing the manual page; an unreachable place is not a point (retire the code). Self-check this before reporting; reviewers reject otherwise.
- 2026-12-25 07:21 pm: dispatched code-first from origin/main 36c1ae5ff.
- 2026-12-25 07:49 pm: bed9e4ab3 44e03a63e reported; claims extended (description sql/lob.rs, CobolSql.java, tests); review dispatched. Remaining USQ012/014/015/048/050 -> T0444.
- 2026-12-25 07:52 pm: review must-fix: native runtime prints reached-point warnings at end (fixes USQ051 too); USQ008 warning order. Claims + cobaltite-native end-of-program, cli tests/compile.rs.
- 2026-12-25 08:03 pm: 6861f2c8a (native warnings at exit; USQ008 warning order) reported; re-review dispatched.
- 2026-12-25 08:06 pm: removed ~770 lines of pasted Rust from the Log; re-review must-fix (measure zero-amount READ/LOAD of unopened BFILE on Oracle; Java stderr test) sent back.
