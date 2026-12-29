---
id: T0913
title: Pro*COBOL - groups, indicators and FOR in statements; forms accepted or refused wrongly
short: Pro*COBOL 变量写法
batch: 297
state: merged
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-t0913-host-groups
branch: t0913-round3
depends: [T0870, T0912]
claims: [apps/cobaltite-cli/tests/compile.rs, crates/cobaltite-semantics/src/syntax.rs, crates/cobaltite-semantics/src/lib.rs, crates/cobaltite-ir/src/syntax.rs, SQL.kg, apps/cobaltite-cli/tests/check_for.rs, apps/cobaltite-cli/tests/compile.rs, crates/cobaltite-semantics/src/syntax.rs, crates/cobaltite-semantics/src/lib.rs, crates/cobaltite-ir/src/syntax.rs, crates/cobaltite-rules/unspecified/sql.toml, crates/cobaltite-interp, crates/cobaltite-runtime/src/sql.rs, crates/cobaltite-ir/src/sql.rs, crates/cobaltite-ir/src/unknown.rs, crates/cobaltite-semantics/src/pro_cobol.rs, crates/cobaltite-lint, crates/cobaltite-description, CobolSql.java, CobolDatabase.java, Unspecified.java]
size: M
estimate_h: 5
actual_min: 128
progress: 100
updated: 2026-12-30 03:13
---

## Brief
Defects of the audit T0870, by number in its task file ("## Defects", with pages and programs); rows in design/cases/procobol-host-variables.tsv (branch t0870-audit-hostvars). R1, R2, R3, L2 to L6. Also groups and FOR in UPDATE, DELETE, MERGE, RETURNING and OPEN USING.
Every corrected row changes from `defect` to `ok` with its test at the database (run, compiled, Java). Neighbours named in the Result of T0870 ("Where else") get rows too.

## Cases
Pages: Programmer's Guide 10.2. Database: run, compiled, Java; the refusals also without one. Rows of design/cases in brackets. "Now" is by reading and T0870's runs.

Groups in VALUES (R1). `:G` is replaced by `:G.K, :G.V` in the text before it is bound, "the semantics of substituting the group item with elementary items" (4-17).
- G01 INSERT INTO T VALUES (:G), columns left out and named: one row | 4-17 [042, 116]
- G02 a group beside others: VALUES (1, :G, 'x', :N), two groups, the same group twice: values in their places | 4-17
- G03 VALUES (:G.K + 2, :G.V), items of the same name in two groups | 4-17, 4-18 [042, 116]; runs now
- G04 a group of one item | 4-17 [116]
- G05 a group with a group of indicators, as many and fewer than its items: the first items have them | 4-20 [052]
- G06 a group with a table of half-word indicators, as long and shorter | 4-20
- G07 a group of indicators with more items than the group: refused, as now | 4-20 tells only fewer
- G08 a table of groups, alone, with a table of groups of indicators, with one elementary table of indicators: a row for each element. One elementary table of indicators: INSERT stores NULL in every column of row i where element i is -1 (each item has the same indicator after substitution; inferred, 7-16 only allows the form). INTO: each column of row i writes element i; where they agree it has that value, where they differ no page tells which one stays, so the statement is refused at that row and not left to the last column as now | 7-15, 7-16 [074]
- G09 a group of tables, with a group of indicator tables; tables of different length: the smallest | 4-17, 7-4, 7-3 [075]
- G10 a group of tables with one table of indicators: refused, naming 7-4 | 7-4 "cannot be used"
- G11 FOR :N INSERT with G08 and G09: n rows | 7-12
- G12 a table of groups with a table in it, of nested groups: refused, naming 7-16; a group with a group in it: refused, naming 4-17 ("only one level") | 7-16, 4-17
- G13 VARCHAR=YES, two items of level 49: one value; of level 48: two; VARCHAR=NO, level 49: two; the group beside an item, NULL by an indicator | 4-21, 4-22, 14-31 [032]
- G14 a group with a VARYING item, a FILLER, a REDEFINES in it: VARYING is one value, REDEFINES is left out as for INTO; FILLER as for INTO now (a value) | FILLER 2-12, REDEFINES 2-13, sample 14 on 7-17
- G15 SELECT INTO and FETCH into the same groups: run now and stay | 4-17, 7-15
- G16 INSERT ... VALUES (:G) RETURNING K INTO :N; `:G` in a text literal, a comment or a quoted name stays | 5-7, 4-17
- G20 a scalar and a table in one group: one row, with the warning | 7-10
- G21 a group in the group with two items of level 49: one value with VARCHAR=YES, refused with NO | 4-17, 4-21
- G22 `:BOND`, a group which itself REDEFINES another | 2-13
- G23 more and fewer items than columns: the error of the database | 5-7
- G24 INSERT ALL, and several rows in VALUES: each `:G` in its place | 4-17
- G25 SQLERRD(5) after a parse error behind `:G`, `:V :I` and FOR: the offset in the text of the program, not in the text sent; where it cannot be told, the points which are there (USQ076, PCR-051)
- G26 `:V(1:2)` is no subscript, so 7-3 does not cover it: as now, and a row says what that is | 7-3
- G17 INSERT ... SELECT :G FROM DUAL, WHERE, SET, MERGE, RETURNING INTO :G, a block, CALL: refused before anything runs, naming 4-17, where now the message is of host variables "not those of the statement". Only what does not run today: with answers (which may not bind by name) and RETURNING INTO :G each form is run first; one that runs stays, and one that stops gets its guide entry (old, new, remedy) in en, zh, ja | 4-17 names INTO of SELECT and FETCH and VALUES of INSERT only
- G18 EXECUTE S USING :G, OPEN C USING :G stay accepted; also FOR :N EXECUTE S USING :G with a group of tables and with a table of groups. The row says "inferred": "the semantics of substituting" (4-17) and a list of host variables (E-30); no page names USING
- G19 the same through answers without a database: as with one

FOR (R2, L3, L6)
- F01 FOR :N EXECUTE S USING :TK, :TV; n below and equal to the tables; the host variable of FOR is no bind of the statement | 7-12, 9-23 [111, 118]
- F02 the same: UPDATE, DELETE prepared; AT before FOR; an indicator table; a group of tables is G18 | 7-12
- F03 FOR :N OPEN C USING :TK, FOR :N FETCH: run now and stay | 7-12
- F04 FOR with the same host variable which is a value too: FOR :N INSERT ... VALUES (:N, :TV): the scalar is a table of one, so N = 1 gives one row and N = 2 is refused as F09 | 7-10
- F11 FOR :N EXECUTE S USING :N, :TV: refused, as now: "must be either all scalars or all arrays" | E-30
- F05 FOR 2 INSERT, UPDATE, DELETE, EXECUTE, FETCH, OPEN: accepted **with a warning which names 7-13** (decided); PHV-130 and phv130.cbl change in the same commit. 7-13 has FOR 25 INSERT as illegal, but the syntax of each statement has `FOR { :host_integer | integer }`: DELETE E-23, EXECUTE E-30, FETCH E-34, INSERT E-40, OPEN E-53, UPDATE E-64; the same in 19 and 26. L3 of T0870 is no defect [130 to ok]
- F06 FOR :N SELECT: refused, naming 7-13 and the remedy, FETCH with FOR | 7-13 [131]
- F07 FOR before CALL, EXECUTE IMMEDIATE, a static MERGE, a static `EXECUTE BEGIN ...`: refused, with a message of Pro*COBOL and not of OpenESQL | 7-12 has none of them
- F12 must still run: FOR :N EXECUTE S USING tables with S a block or a MERGE (executed once for each element), FOR with ALLOCATE, FREE and descriptors | E-30, 6-13; 10-7, 10-8 (PST-116)
- F13 FOR with CURRENT OF: refused, as now | 7-13
- F14 FOR 0 as a literal: as F08; a literal above the smallest table: refused as F09 | 7-13
- F15 FOR with scalars only: a table of one, N = 1 runs, more is refused as F09 | 7-10, 7-13
- F16 FOR :N with RETURNING into a descriptor (from T0934) | to be read before the code
- F08 FOR :N of 0 (decided): no row is processed; a new registered point as USQ118, tested at the default and at a non-default level in run, compiled and Java. The program stops where it looks at SQLCODE, SQLSTATE, SQLERRMC, SQLWARN or SQLERRD(3); at the statement where a WHENEVER other than CONTINUE is active, and always for OPEN. FETCH leaves tables, indicators and position. OpenESQL's USQ103 still refuses at the statement, and the guide says so | 8.0.5 10-12; Precompilers 21, 9.7; the later Pro*COBOL guides do not name 0 [060, 161]
- F09 FOR :N below 0, above the smallest table: refused, as now | 7-13
- F10 FOR :F of COMP-2, of a scaled item, a table, with an indicator: refused, as now; of COMP, COMP-3, DISPLAY without decimals: runs | 7-13 "an integer host variable"

Indicators (R3)
- I01 :V :I, :V INDICATOR :I, :V:I, with a new line between, in VALUES, SET, a host table, CALL | 4-19 [043]
- I02 WHERE V = :V :I: as :V:I, with the measured value of PHV-051: a NULL finds no row and is no error (4-19 says "triggers an error at run time") | 4-19, PHV-051
- I03 a block: `:V :I` is an indicator too; `:A := :B` and `:A:=:B` are none; a label or range `:A..:B` stays | 6-9; must still run
- I04 dynamic SQL: two placeholders side by side stay the matter of the database | 9-7
- I05 `SELECT :A :I FROM DUAL`: an indicator, no alias | 4-19

Forms accepted wrongly (L2, L4, L5): refused when the program is read, for Pro*COBOL only, also without a database
- A01 (outside a PL/SQL block only) :TK(1), :TK(J), :TK (1), an element of a table of groups, in VALUES, INTO, WHERE, SET, USING, an indicator :V:TI(1): refused, naming 7-3 and the remedy, MOVE to an item without OCCURS | 7-3, 7-10, 7-16 [129]
- A02 must still run: `:N (+)`, `IN (:A, :B)`, `F(:A) (…)`, SUBSTR(:V, 1), `:N-(K)`: no subscript of a host variable; and in a block, static and prepared, `:T(1)`, an element of a PL/SQL table: hosttab.cbl, samecharset-table.cbl
- A03 a PIC A item, in each place, in a group, in CONNECT, PREPARE FROM: refused, naming 4-16 and the remedy PIC X | 4-16 [039]
- A04 an edited item, numeric and alphanumeric: refused, naming 4-16, not "the description of the input" | 4-16 [040]
- A05 COMP, COMP-4, COMP-5, BINARY with digits after V: refused, naming 4-13; COMP-3 and DISPLAY with V run | 4-13, note 6; PCB-00209 [019]
- A06 the same items with EXEC SQL VAR: A03 to A05 stay, as the declaration cannot be made | 4-16
- A07 the same forms in OpenESQL, Db2 and HiRDB: unchanged

Does not apply: LOBs and cursor variables (no item of a group here). Through ODBC (`bound_odbc`) the group in VALUES has the same gap, OpenESQL: a task of its own, see Notes.

A01, A03, A04, A05 and what stops of G17 run today: each has a guide entry (old, new, remedy) in en, zh and ja in the same commit.

The three questions are decided (Notes, 2026-12-29 12:20): F05, G18, F08.

To run at Oracle, in the one run of T0912 ("To run"): the suite `oracle` with the rows above. An OCI probe cannot settle F08: ORA-24333 is of OCI, and no page ties it to FOR.

## Time
- 2026-12-29 → 2026-12-29 12:15 procobol-engineer: case table (12 min, within the line of T0912)
- 2026-12-29 19:32 → 2026-12-29 19:49 procobol-engineer: rows for design/cases, step 1 of batch 297 (17 min)
- 2026-12-29 19:55 → 2026-12-29 20:28 procobol-engineer: table after its second review, then the code, tests and guide (33 min)
- 2026-12-29 20:28 → 21:15 procobol-engineer: compile and test without a database
- 2026-12-29 21:18 → 21:25 procobol-engineer: returned by the review, corrected without compiling; worktree on main
- 2026-12-29 23:08 → 23:13 procobol-engineer: design and table after review 2; the code patch prepared, not compiled (5 min)
- 2026-12-29 23:15 → 23:17 procobol-engineer: points of review 3 (2 min)
- 2026-12-30 01:17 → 01:58 procobol-engineer: points 6 to 10 of the unit test review (with T0922)

## Log
- 2026-12-29 12:15 procobol-engineer: case table written; base of the worktree renewed (joined SQL tree and step 3 of T0912, tree a95cc0b06, staged). No code yet. phv039.cbl and phv042.cbl in tests/oracle-defects have `PIC C17-A(5)` and `PIC C20-X(2)` by an error of their generator: correct them when they move

- 2026-12-29 12:40 procobol-engineer: table corrected after its review (points 1 to 8) and the decisions. No code: the order is that written work gets to main first

- 2026-12-29 19:49 procobol-engineer: rows PHV-268 to PHV-393 (126, all `no-test`), section "Groups, indicators, FOR and forms of host variables" of design/procobol-host-variables.md, record docs/evidence/sql.md#procobol-groups-and-for. Uncommitted in the worktree. No code. The rows replace the list under Cases where they differ. T0971 and T0912 settled none of the 17 defect rows (by reading); T0971 settled the neighbour USQ134, T1036 FOR with CURRENT OF (F13).
  - New evidence: the PCB- messages of Database Error Messages 10.2, 55-5 to 55-14, and E-24, E-35, E-42, E-65 of the guide. It changes reviewed points: G17 (RETURNING INTO and MERGE VALUES take a group), G18 (USING takes none), F09 (FOR above the table: the table counts), F05 (release 8.0 refuses the literal; no warning before descriptors), F15 (single items: a table of one).
  - Today's results: binary target/debug/cobaltite of 2026-12-29 00:53 with answers only; with a database and Java by reading. Nothing built, no test run, `design_cases` not run (format checked by a script).

- 2026-12-29 20:28 procobol-engineer: written, NOT compiled and no test run (no pool until the PM writes), uncommitted; copy of the patch: ~/.cobaltite/scratch-moved/T0913/t0913-uncommitted-on-cf24bf574.patch
  - Code: crates/cobaltite-ir/src/sql.rs (forms, groups, substitution), crates/cobaltite-description/src/sql.rs with to_database.rs and database.rs (FOR, USQ138, USQ139, binding), CobolSql.java, CobolDatabase.java, points USQ137 to USQ139, lint SQL009 (`lint.sql.for-literal`).
  - Tests: 12 new and 4 changed in crates/cobaltite-interp/tests/sql/cases.rs (run and Java), unit test in database.rs, registry test, programs hostgroups and hostfor for tests/oracle. Expected values were written from the pages and by reading, so the first run can show errors of the tests too.
  - The rows stay `no-test` and `defect` until a green run: then `python3 ~/.cobaltite/scratch-moved/T0913/rows_ok.py <worktree>` sets test and state; `defects_with_the_database` names the settled programs, which move to tests/oracle or tests/oracle-refused.
  - No test yet: PHV-271, 324 and 367 only at the database (271 and the block of 324 are in hostgroups and hostfor; 367 is a measurement), 301, 302, 320, 351, 356, 376, 395, 401.
  - Order in the pool: `cargo check --locked --workspace --tests`; cobaltite-rules (unspecified_sql, manual_pages, design_cases); cobaltite-lint; cobaltite-interp and cobaltite-java `--test sql`; the Oracle suites once; precheck.sh; results_of_run.
  - Three quotations of my own comments and design were not in the guide word for word; corrected against the text of 10.2 and 8.0.5.
  - Web search for USQ137: the cached Chromium is gone, so over HTTP only: Yahoo! JAPAN in three languages without an answer, Bing not readable.

- 2026-12-29 21:15 procobol-engineer: stopped here, as the machine ends. NOT committed: two tests corrected after the last run have not run again. Work in the worktree and as ~/.cobaltite/patches/batch297/t0913/t0913-on-cf24bf574.patch (47 files; log of the run and scripts beside it).
  - Last run without a database (that folder, run-without-database.log): check of the workspace without warnings; description, lint, rules (design_cases, manual_pages, docs_contents), runtime, semantics green; sql with run 442 of 443, sql in Java 483 of 484, check_for 28 of 29; the other tests of tests-for.py green; results_of_run passes but names 1845 changed programs against the list (none with EXEC SQL, which it leaves out). The list is of the last batch, so they are probably those of batch 296 in the base; NOT checked against the base: compare tomorrow with main after 296, where the list is new. `oracle -- refused_programs_share_no_object_with_the_others` ran 0 tests (needs the feature oracle).
  - Red, corrected by reading only: `for_of_pro_cobol_refused_7_12_7_13` (the case with AT needed DECLARE DATABASE), `groups_and_for_of_pro_cobol_4_17_7_13_usq137` in check_for.rs (declared no SQLCA; its part with the graph has never been reached).
  - Found by the tests: FOR with FETCH into single items was still refused; it fetches one row now (E-34, PHV-338). The message for an indicator whose PICTURE is too short is gone in Rust and Java, as an indicator which is no 2-byte binary is refused before (4-18).
  - Rows: 65 ok and 64 refused, set before those two tests are green (PHV-332, 334 to 336, 353 to 355, 357, 358 and 401 rest on them); no-test with the reason: PHV-271, 301, 302, 324, 367.
  - The commands for tomorrow are in the next entry.

- 2026-12-29 21:25 procobol-engineer: review 1 (~/.cobaltite/patches/batch297/t0913-review-code-1.md) corrected by reading, NOT compiled, not committed. Worktree on main 5d6c02abe (no conflict); patch ~/.cobaltite/patches/batch297/t0913/t0913-on-main-5d6c02abe.patch (51 files; the old-… one is of before).
  - Point 1 and 4: `subscripted_host` and `with_items` go by the nodes hostParameterName and hostParameterSpecification (`text_with_places` in cobaltite-semantics/src/syntax.rs); only in what the grammar does not read (`VALUES (:V(1:2))`) the text counts. Seen with the binary of main: every subscripted form has the node or is unread, but for FETCH INTO :T(1), which is not understood as before. Tests: `no_host_variables_of_pro_cobol_4_13_4_16_7_3` (JSON, `:TBS. TV(1)`), `text_for_the_database_with_groups_4_17` (PHV-402, 403).
  - Point 2: `for_of_zero_stops_a_compiled_program_at_the_look_10_12_usq138` in compile.rs (run and compiled, 9 programs, 3 levels). Exit code 3 for WHENEVER is by reading.
  - Point 3: guide en, zh, ja, "One form gives another result with a database"; tested in `indicators_after_a_blank_4_19`, at the database in hostgroups.cbl.
  - Doubts: both were right. The indicators of a replaced group are left out of its text (PHV-403); `:V :I` is an indicator in `gives_at` and in `gives` of Java (PHV-404).
  - Tomorrow (P = ~/.cobaltite/patches/batch297/t0913, W = /home/demo/Workspaces/koopa-rs-t0913-host-groups, M = a machine which the PM names, R = /home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh):
    1. `$R M $W 'cargo check --locked --workspace --tests'`
    2. `$R M $W 'cargo test --locked --no-fail-fast -p cobaltite-interp --test sql -p cobaltite-java --test sql -p cobaltite-description --lib -p cobaltite-cli --test check_for --test compile -- groups for_of host_variables indicators group no_host neighbours text_for host_tables raw_route rows_processed errors_in_a_row'`, then all without a database: $P/tests-for.txt has each command; $P/all.sh runs them (the machine is in $P/run.sh).
    3. Oracle, each as `$R M $W 'until [ -e /run/oracle-ready ]; do sleep 2; done; COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh <name>'` with <name> = with_the_database_and_with_the_answers, in_java_with_the_database, defects_with_the_database, refused_with_the_database, samples_of_the_guide, statements_of_pro_cobol, refused_programs_share_no_object_with_the_others.
    4. The settled programs of oracle-defects go to tests/oracle or tests/oracle-refused, their rows to ok or refused; PHV-271 and 324 get hostgroups and hostfor as test; PHV-367: measure `PREPARE S FROM 'INSERT INTO T VALUES (:A :B)'` with EXECUTE USING one and two host variables.
    5. results_of_run against the new list of main; one commit; `$R M $W tools/dev/precheck.sh`; hand over.
- 2026-12-30 01:58 procobol-engineer: 9a2778b5c on unit297-sql, points 6 to 10 and the command of tests-for.py. Oracle: with_the_database 9/9, statements_of_pro_cobol, samples_of_the_guide green. Rows PHV-408, 409 new; the 17 defect rows are ok. The design said that the graph has the items of a group in VALUES as read; the guide of the graph and the code have the group: design, PHV-401 and test corrected.

## Result

## Notes for others
- With a database, the colon of JSON right before a name, `JSON_OBJECT('id':NAME)`, is taken for a host variable by `bound_text` (cobaltite-description/src/sql/database.rs), as on main: by reading. With a blank after the colon it is not.
- PCB-00214 (JUSTIFIED is not allowed for a host variable; Error Messages 8.0.5 to 11.2) contradicts row PHV-137, which accepts it as inferred. The guide is silent. Not in this task's rows.
- PCB-00231, PCB-00580 and PCB-00581: one item as host variable and as its own indicator, or one host variable with two different indicators in a block, are refused by Pro*COBOL and accepted here with answers.
- A group in VALUES for OpenESQL through ODBC (`bound_odbc`) has the same gap as R1: a task of its own.

- 2026-12-29 12:20 pm: case table reviewed, usable after points 1 to 4: `~/.cobaltite/patches/batch295/t0913/table-review.md`. Decided: FOR with a literal accepted with a warning naming 7-13; EXECUTE/OPEN USING :G kept (row says inferred); FOR of 0 = no row, stop at the look, registered point as proposed there.

- 2026-12-29 12:29 pm: from T0934: FOR n with RETURNING into a descriptor belongs here.
- 2026-12-29 16:55 pm: only the case table is written; code after 296.
- 2026-12-29 21:13 pm: claim of check_for.rs confirmed. Code is reviewed by reading tonight; answers and tests on 2026-12-30 on main.

## Review 1 (RETURN)

T0913, review by reading: **RETURN**. 1 valid form is newly refused, 1 test gap, 1 guide gap; the rest is small. Nothing was built. "Base" below means a run of `cobaltite.296` with answers.

**To correct in this task**
1. **Valid SQL refused, high.** `crates/cobaltite-ir/src/sql.rs`, `subscripted_host` (about 3930): it skips blanks after any colon in the text, so a colon that starts no host variable counts too.
   - `INSERT INTO T SELECT JSON_OBJECT('id' : UPPER(NAME)) FROM U` runs on base (SQLCODE 0). By reading, it is now refused with "the host variable : UPPER(NAME) has a subscript … 7-3"; `JSON {'a' : F(X)}` takes the same path.
   - `key : value` is a form we list as supported from 19 (`docs/dialects/compatibility-notes/procobol.md:190`). Run, compiled and Java share this code.
   - Correction: start from the `hostParameterSpecification` nodes, not from the text. Add the form to PHV-375 and its test.
2. **USQ138 has no test in a compiled program, medium.** The decision on F08 asks for run, compiled and Java, and PHV-344 to 346 say "yes" for all three, but their only test is `sql/cases.rs` (run and Java).
   - The new condition `may_be_none` in `crates/cobaltite-ir/src/unknown.rs:95` matters only for compiled code. If it is wrong, the program ends with "internal error: the code of the program does not look for what is not known".
   - `hostfor.cbl` never looks at the SQLCA after FOR of 0. Model for a test: `rows_processed_not_known_stop_a_compiled_program_8_9_usq118_usq119` in `apps/cobaltite-cli/tests/compile.rs`.
3. **A changed result is not told, medium.** `to_database.rs:403` and `CobolSql.java` `toBind`: the n-th use of a name now takes the n-th host variable.
   - With a database and I = -1, `UPDATE T SET A = :V:I, B = :V` stored NULL in both columns; now B gets the value. That is right (PHV-400), but the guide (en, zh, ja) lists only programs that stop. Add old, new and what to do, and name it under `Affected`.
4. **Names split after the dot, low.** `SQL.kg` allows `:G. K` over two lines; both text scanners stop at the blank.
   - `VALUES (:TBS. TK(1))` passes the 7-3 check (it runs on base, and still will), against PHV-369 and 373.
   - `VALUES (:OUTR. GRP)` is not replaced in `with_groups`, so with a database it ends with "host variables which are not those of the statement". Using the nodes as in point 1 corrects both.

**Doubts, by reading only**
- `with_groups`: `VALUES (:G:GI, :GI)`, a group of indicators also used as a value, becomes `:G.K, :G.V:GI.A, :GI.B, :GI.A, :GI.B`: one bind too many, so probably ORA-00913, not wrong data. Skip the indicator when replacing.
- `to_database.rs:2551` (`gives_at`) still takes `:I` in `:V :I` for a host variable of its own, and `only_given` now gets that text. It could matter only for the NULLs of host table elements in a static block. Add `:V :I` to the unit test at 3343.

**Checked, no finding**
- Groups in VALUES and INTO, their indicators (4-17, 4-20, 7-4, 7-16), PIC A and edited items (4-16), scaled binary (4-13, note 6) and indicators (4-19) agree with the text of 10.2. The outer join, blocks, VARYING, level 49 with VARCHAR=YES and the other precompilers stay accepted.
- FOR: FETCH into single items gets one row (E-34). The host variable of FOR is taken off only for EXECUTE and OPEN; descriptors, ALLOCATE and FREE keep their own path.
- The new refusals come before anything is sent. Those of the form are made when the program is read; USQ138, USQ139, FOR below 0 and OPEN of a prepared query at the statement.
- `CobolSql.java` and `CobolDatabase.java` do the same as Rust in every changed branch.
- The required changes of the table review are in the code: USQ137, USQ139, one result for 342 and 343, N = 0 and 2, release 8.0.
- Guide: the three languages have the same table, example and messages, and a test compares them.
- USQ137 to 139, SQL009 and PHV-268 to 401 are free in main (5d6c02abe) and in the other `koopa-rs-*` worktrees.

No scores: every point belongs in this task. For `cases.md`: "A check on the text of a statement: which other meanings has the character (`:` in JSON_OBJECT, `:=`, `..`)?"
- 2026-12-29 21:33 pm: the added claims are confirmed. Blocked only by the machine of 2026-12-30.
- 2026-12-29 22:20 pm: joined with the other written tasks of batch 297 in refs/join297/1 (../koopa-rs-join297); list ~/.cobaltite/patches/batch297.md. Corrections after the first compile go on that tree.
- 2026-12-29 23:13 procobol-engineer: design after review 2, on refs/join297/3 (branch t0913-round3, uncommitted; the worktree has both patches below).
  - Design, for loop 1: ~/.cobaltite/patches/batch297/t0913/round3-design-on-join297-3.patch. PHV-404 names the right Java test; new row PHV-406 (names on two lines in the query of a cursor, 2-9, 5-10); PHV-402, 403 and 406 name a test that looks at the values, 402 and 406 also hostgroups.cbl; a paragraph on check, lint and graph, for which PHV-401 stands.
  - Code, for loop 2 after the pass: ~/.cobaltite/patches/batch297/t0913/round3-code-on-join297-3.patch, applied after the design. `Query::Text::substituted` and `Query::sent` (Rust, Java), sent at OPEN; the look for characters other than ASCII (`text_in_nls_lang`) takes the sent text too, for statements and queries. Value tests in `text_for_the_database_with_groups_4_17`; hostgroups.cbl has the cursor. Not compiled, no test run; hostgroups.out is by hand.
  - The values that PHV-402, 403 and 406 tell are true only with the code patch: do not merge the design alone.

## Review 2 (RETURN)

T0913, second round, read only, on refs/join297/3 (tip b2e5eb195; T0913 = 83106ab44). Nothing was compiled or run from this tree. Parser checks used the binary of batch 296, whose grammar is the same for these forms.

**(1) design/ and case table: RETURN** (3 points, all small)
1. `design/cases/procobol-host-variables.tsv`, PHV-404 names the wrong Java test. `raw_route_host_tables_of_blocks_t0358` has no `:V :I(2)`. The case is in `GIVEN_PROBE` (`crates/cobaltite-java/tests/sql.rs:2559`), checked by `binds_a_block_may_give_values_in_java_guid_edb24807` (2607).
2. `design/procobol-host-variables.md:96` says "a name can be on two lines" without a limit. That does not hold for the query of a cursor (code point 1), and PHV-402 covers only VALUES. Add a row for a cursor, or write "not yet" with the reason.
3. PHV-402 and PHV-403 say yes for run, compiled and Java, but their only test compares the text in the IR.
   - PHV-403 expects "each with its indicator … four values"; no test looks at a value. Add `sends` with `(:GRP:GRI, :GRI)` and GVI = -1: 1, NULL, 0, -1.
   - PHV-402 can also name `hostgroups.cbl`, which has `:GRP.` / `GK`, once that is green.

**(2) code: RETURN** (1 point)
1. **Valid Pro*COBOL refused with a database, by reading; as on main; missed before.** `crates/cobaltite-ir/src/sql.rs:1099-1103`: `with_items` joins split names only in the statement itself. OPEN sends the query of its cursor as `text_of` gives it.
   - Program: `DECLARE C CURSOR FOR SELECT A FROM T WHERE K = :GRP.` / `GK`, then OPEN.
   - `host_name_end` (`database.rs:1296`) stops at the dot, so OPEN ends with "not supported with a database yet: host variables which are not those of the statement" (`to_database.rs`, `to_bind`). Nothing is executed and no data is wrong.
   - The author's log names it as a note for others. It is the rest of point 4 of round 1, and the design claims it. Join the names in the cursor's query too, with a test.

**Points of round 1**
- 1, JSON colon: corrected. I parsed 12 subscripted forms in 17 places; each has a `hostParameterName` before the parenthesis or is in unread text, which is what the new code looks for. The one exception was my own line cut at column 72. The JSON forms of PHV-375 have no such node.
- 2, USQ138 compiled: the test is there, with 9 programs, 3 levels, `run` and compiled. Its texts match the messages in the source, and `may_be_none` covers `:N` and the literal 0.
- 3, guide: en, zh and ja say the same (before, now, what to do).
- 4, split names: corrected for statements, not for cursors (above).
- Both doubts: corrected, and Rust and Java have the same condition for `:V :I`.

**Also checked, no finding**
- `text_with_places`: byte offsets, continued literals and token identity are right.
- `hostgroups.out` agrees with the new statements of `hostgroups.cbl`, by hand.
- In the joined tree: no id twice in this case table, SQL009 used once, no test name twice in `cases.rs`. The PHV-405 test of T1133 reaches Java through `include!`. In what I read of the T1017 join (semantics, lint, llvm, native) nothing touches this code.

**For loop 3, not a finding**: exit code 3 of the compiled program for WHENEVER is by reading.

**Only Oracle can decide**
- PHV-271: SQLCODE for too few and too many items.
- PHV-301: SQLERRD(5) behind a replaced group, whose text is longer than the program's.
- PHV-302: a group with the PL/SQL interpreter beside a database.
- PHV-324: FOR with a prepared block and a prepared MERGE.
- PHV-367: `VALUES (:A :B)` in a prepared text.
- The outputs of `hostgroups` and `hostfor`, with the new JSON_OBJECT and `K = :K:I, V = :K` lines.

No scores: all points belong in this task. I changed nothing in the project.
For `cases.md`: "A correction of the text of a statement: does the query of a cursor, which OPEN sends, get it too?"

## Review 3 (RETURN)

T0913, third round, read only: the two round3 patches in /home/demo/Workspaces/koopa-rs-t0913-host-groups on b2e5eb195 (its uncommitted diff has the same lines as the patches). Nothing was compiled. I did run programs with `cobaltite.296`, the state before this correction.

**The NLS_LANG question**
- **Can it stop a program that runs today? No, by reading.** The check removes every host name from the text first (`bound`), and `is_host_char` counts every non-ASCII character as part of a name. So the inserted names (`:GRP.項目`) leave nothing behind, and the rest of the text is unchanged. It can only refuse less. Rust and Java read the same text.
- **It does change a result: it removes a wrong refusal.** Source in Shift_JIS, `VALUES (:集団.` / `項目)`, or the same name in a cursor's query at OPEN, with answers only:

| NLS_LANG | 296 | with the patch (by reading) |
| --- | --- | --- |
| JA16SJIS | runs | runs |
| AL32UTF8, JA16EUC | stops: "its text has the character 項 (U+9805) from the source" | runs |
| not told | stops: "does not tell NLS_LANG" | runs |

  On one line, `:集団.項目` runs with all four.
- **Is there a row and a test? No.** PHV-402 and 406 and their test have ASCII names only. `static_text_not_converted_to_nls_lang_…` has no split name.

**(1) design/ and rows: RETURN** (2 small points)
1. Add a row for the case above: statement and query of a cursor, name not ASCII and on two lines, NLS_LANG of another set and not told. Expected: it runs, as host names do not go to the database. Add one sentence to "How it is sent" in `design/procobol-host-variables.md`: the check for characters other than ASCII reads the sent text.
2. In the new paragraph on check, lint and graph, "What is only known at the statement" names the value of FOR (USQ138) and of an indicator (USQ139). It leaves out two refusals which the FOR section of the same page has: FOR below 0, which is not USQ138, and `FOR :n OPEN` of a prepared query, refused at the OPEN.

The rest passes:
- The three points of round 2 are corrected. PHV-404 names the right Java test, and PHV-402 and 403 have value tests.
- PHV-406 agrees with 2-9 (continuation lines), 4-17 and 5-10. No page is wrong.
- The claims on check and graph are what `groups_and_for_of_pro_cobol_4_17_7_13_usq137` tests.

**(2) code: RETURN** (1 point, a missing test; no fault found in the product code)
1. `crates/cobaltite-description/src/sql.rs:2464-2466` and `CobolSql.java:5969-5975`: no test reaches the changed behaviour. With `s.text` and `text` put back, every test would stay green.
   - Add to `cases.rs`, which Java includes, a Shift_JIS source with `:集団.` / `項目` in VALUES and in a cursor's query, with AL32UTF8 and without NLS_LANG: it runs.
   - Keep a neighbour that must still stop: the same statement with `'あ'` in it.

Checked, no finding:
- **Cursor's query:** `with_items` fills `substituted` at DECLARE, and OPEN sends it in Rust and Java. Prepared queries still take their own text. OpenESQL's `moreQueries` is not affected, as `with_items` is for Pro*COBOL only.
- **Other uses of `Query::Text`:** all patterns are adapted. Answers and messages still get the program's text.
- **Codes of characters:** they go by character, not by place, so a joined name does not shift them.
- **Tests:** the expected values in `text_for_the_database_with_groups_4_17` are right by hand, including 1, NULL, 0, -1 for PHV-403. `hostgroups.out` agrees with the two new lines (`0`, `0 z `).

**For the report:** name the table above under `Affected`. Nothing that ran now stops; some programs that stopped now run.

**Only Oracle can decide:** as in round 2 (PHV-271, 301, 302, 324, 367, and the outputs of `hostgroups` and `hostfor`), now with the cursor CS in `hostgroups`.

No scores: all points belong in this task. I changed nothing in the project.
For `cases.md`: "A name which is put together or replaced: the same with a name that is not ASCII, in Shift_JIS, for each NLS_LANG (that of the source, another, not told)."

## Cause of the returns (pm, 2026-12-29 23:15)

A change beside the points of the review came without a row and a test. A change that is not in the design goes into it first.

- 2026-12-29 23:17 procobol-engineer: points of review 3 corrected, nothing else changed; no product code changed. ~/.cobaltite/patches/batch297/t0913/round4-design-on-join297-3.patch, then round4-code-on-join297-3.patch (they replace round3); the worktree has both, uncommitted.
  - PHV-407 and a sentence in "How it is sent"; FOR below 0 and `FOR :n OPEN` of a prepared query named in the paragraph on check, lint and graph.
  - Test: `static_text_not_converted_to_nls_lang_...` in cases.rs, with the name on one line, after a blank and on two lines, 4 settings of NLS_LANG, and the neighbour with a literal which still stops. Not compiled.
  - Tried with the existing debug binary, without the correction: on one line it runs, on two lines INSERT stops for the character of the name, and the neighbours (name on one line) stop for the literal, in statement and query.

## Review 4 (PASS)

T0913, fourth round, read only: what changed between the round3 and round4 patches (on b2e5eb195). Nothing was compiled or run. The uncommitted diff of the worktree has the same lines as the two round4 patches.

**(1) design/ and rows: PASS**
- PHV-407 has both places (VALUES, and a cursor's query at OPEN), the three NLS_LANG cases that stopped wrongly, and the neighbour that still stops. Its pages support it: 2-9 for the two lines, GUID-E8EED541 and GUID-50BE1BB8 for the text that is sent.
- The new sentence in "How it is sent" says what `text_in_nls_lang` does now.
- The paragraph on check now has all four refusals that only the run tells: FOR of 0, FOR below 0, `FOR :n OPEN` of a prepared query, and the value of an indicator.
- PHV-406 and 407 are used in no other worktree and in no other patch of batch 297. No id is there twice, and each line has 9 columns.

**(2) code: PASS**
- Confirmed: no product code changed since round 3. The two code patches differ only in `crates/cobaltite-interp/tests/sql/cases.rs`, by 32 added lines in `static_text_not_converted_to_nls_lang_…`.
- The new test reaches the changed place. With the old text in the check, the split names (blank or new line) would stop with AL32UTF8, JA16EUC and NLS_LANG not told; `cobaltite.296` did so for the new line. So the test would turn red if the change were lost.
- It also checks the value sent (`ab`), the name on one line, and JA16SJIS. With `'あ'` beside the name, the program still stops for the literal, before anything is displayed, in the statement and in the cursor's query.
- Java runs the same test through `include!`, and output, end and recorded statements are compared.

No findings and no doubts in what changed.

**For loop 3**
- All expected results are by reading, so a red test goes back to page, design and code first.
- Exit code 3 of the compiled program for WHENEVER is still by reading.
- Rows PHV-402, 406 and 407 say "yes" for compiled programs, but the tests they name run the interpreter and Java. Compiled programs share the runtime code, so I do not count this as a fault.

**Only Oracle can decide:** PHV-271, 301, 302, 324 and 367, and the outputs of `hostgroups` (with cursor CS) and `hostfor`.

I changed nothing in the project.

## Review 5 (RETURN)

Unit test review of unit297, 4a5cc9129. By reading, no cargo; NUM-629, 645, 648 and 649 measured again with cobc 3.2.
**T0922 RETURN (code). T0913 RETURN (code; design for its rows). T1133 RETURN (design: NUM-629; code: the rest). T1136 PASS. T1138 RETURN: no fault found, the Windows run is missing.**
Counts: 125 + 18 results, 3869 + 214 passed, 6 + 4 failed. Both commands together started every named binary. 1.91.1: exit 0.

**T1133**
1. NUM-629, design. cobc gives 027/002/007, so the row is right. All three ways stop at the 2nd INSPECT: `put_integer` (runtime statements.rs:660) and Java `Cobol.counted`. design/strings-dialects.md:30 and STF-360 have this for POINTER as a known defect; NUM-629 says `ok`. Settle one GC rule (keep the last digits, as measured) for TALLYING and POINTER, update STF-360, then code both sides.
2. NUM-645, 648, 649, code, Java only. `items_with_halves` (java/src/unused_half.rs) takes an ADD without a phrase only if `scale == 0`. Items with P get no characters, so `added_with_p` skips the check. Also put items with `scale < 0` into `checked`.
3. the_guide_on_numbers, test (arithmetic_cases.rs:753). `MOVE REC TO SHOWN(1:3)` goes to a PIC 9(5), which Java refuses (texts.rs:678/828). Make SHOWN PIC X(5) in `of_group`. The later GC `with_p` step should fail in Java until 2 is done.
4. every_point_is_asked_for, code. runtime number.rs:149-163 calls `decide(code, …)` with a variable; the scan needs the literal. Write `decide("UAR020", …)` and `decide("UAR027", …)` in the match; do not use NOT_YET_ASKED.
5. PHV-405, list. Java's tests/sql.rs includes cases.rs, so the function is not in that file. Drop the second test name; the `yes` for Java stays true.

**T0913**
6. PHV-407, list. Write `GUID-E8EED541 (Oracle Pro*COBOL Programmer's Guide 19)` and `GUID-50BE1BB8 (Oracle Database Globalization Support Guide 19)`.
7. groups_and_for, test (check_for.rs:857). `analyze` takes no `--sql` or `--dialect`. Write a cobaltite.toml with dialect and sql, as `graph_of` does (line 83), with only G.cbl as source.
8. a_table_of_tables, test (compile.rs:3018). The new refusal follows PHV-315 (7-16, PCB-00240). For `O` expect "is an item of the table R"; for `O(1)` and `O(1, 1)` the text of PHV-373 (7-3). Check R and T too: the loop stopped at the first. The remedy "write :R" is wrong here, as R is refused itself: code, small.
9. hostfor (with_the_database…, in_java…), code. FOR with single items: `first` comes from `s.text` and is "FOR" (to_database.rs:515-516; Java CobolSql.java:9883-9884). So `changes` is false and the row count is lost. Take `first` from the text without FOR, in both.
10. defects_with_the_database, design rows and files. PHV-019, 032, 039, 040, 043, 052, 060, 075, 111, 118, 129, 130, 131, 161 do what the page says: state `ok`, columns `yes`, programs to tests/oracle or oracle-refused. Three more are wrong fixtures:
   - phv042 and phv116 name `:C20-G2.X`, `:M03-G.GV`; the items are C20-X, M03-GV (also C20-Y, M03-GK).
   - phv074.out lacks the two trailing blanks of `c  zzza  `; with them it is right too.

**T0922**
11. three_ways, code (Java). READ or START of a file never opened, ASSIGN DYNAMIC W: run says `F (F)`, Java `F ()`. `named()` sets the name only at OPEN (java files.rs:881/888). The local main binary does the same, so it is older; the new program in uses.rs shows it. Give Java the item's name in the message; no line in messages.tsv.

**58 changed results:** all look meant, 15 are in no `Changed-results:` line (cause from the diff, not from old and new texts).
- T1133: policy_of_file numbers_uar020… #d2c66c63 (IBM, UAR027: 0 → 3); NUM-375, NUM-380 (UAR020 wording). Its commits have no such line at all.
- T0922: six of mf_run_time_directives `file_status_with_filetype_21`; FILES-951, 953, 955, 957, 959, 961 (UFI061 wording).

**Did not run**
- `refused_programs_share_no_object_with_the_others` (T0913): 0 tests, as oracle.rs needs `--features oracle`, and the Oracle step filters it out. My script found no shared object; run it properly and correct tests-for.py's command.
- T1138: FILES-1025, FLT-022 and CALLS-257 need a green Windows run; their Linux parts passed.
- Skipped: `a_read_only_file_system…` (needs COBALTITE_TEST_SUDO=1); no row names it. No JA16SJIS database in the Oracle suite.
No failure is an environment fault.

- 2026-12-30 02:02 PM: design review of the changed rows (PHV-401, 408, 409 and the 17 rows): PASS by acb5f587ae670a44f (docs/ai/graph-export README 522-526, dataflow.md step 6: storage, not names). `FOR :CTL.N` is a defect of main, corrected on branch procobol-for-qualified for the second push.
- 2026-12-30 03:13 pm: pushed with the first part of batch 297 (6a6b5bda6).
