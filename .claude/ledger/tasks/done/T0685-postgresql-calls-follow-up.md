---
id: T0685
title: OpenESQL - calls of PostgreSQL routines, points left from T0513
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.6
depends: [T0513]
actual_min: 71
progress: 100
started: 2026-12-26 17:31
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0685-postgresql-calls
branch: t0685-postgresql-calls
updated: 2026-12-26 19:19
---

## Brief

From the Result and the reviews of tasks/T0513-*.md. All give a visible error today, no wrong result:

1. A function cursor with no row or several rows at CLOSE is refused without a point code: search the pages, then register it or settle it.
2. A procedure and a function of one name, pg_temp, void functions, integer overloads with the same number of parameters, VARIADIC, pseudo-types, numbers inside an expression.

## Time
- 2026-12-26 19:15 → 2026-12-26 19:19 4 min procobol-engineer
- 2026-12-26 17:31 → 2026-12-26 17:54 23 min procobol-engineer
- 2026-12-26 18:00 → 2026-12-26 18:09 9 min procobol-engineer
- 2026-12-26 18:12 → 2026-12-26 18:15 3 min procobol-engineer
- 2026-12-26 18:37 → 2026-12-26 19:09 32 min procobol-engineer

## Log

- 2026-12-26 15:13 pm: created from T0513.
3. EXECSP with an INOUT parameter is refused: does OUT send the value? 4. P(INTEGER) beside P(TEXT) gives 42883.
5. First: with several fitting overloads the directions are not compared: CALL P(:X, :Y OUT), where PostgreSQL picks P(INOUT A NUMERIC, IN B NUMERIC), puts A into Y silently (high for this reason). 6. INOUT for a declared OUT sends the value: spaces for a NUMERIC, test it. 7. Style: import order at odbc/driver.rs:13, long doc line above :841.
- 2026-12-26 17:27 pm: dispatched, batch 282, code first without the box.
- 2026-12-26 17:54 procobol-engineer: code, tests and docs of all seven points written; nothing compiled and no test run (box off). Uncommitted in the worktree; patch C:/Users/lhttjdr/.cobaltite/patches/T0685.patch (21 files, no new file). Code read twice for compile errors. progress 80: what is left is compiling, the ODBC tests and fixes.
- 2026-12-26 17:54 evidence: PostgreSQL 16 documentation, "Function Type Resolution" (10.3), "CALL", pg_proc, pg_cast, pg_type, "Constants"; other server versions not read. Micro Focus and web search in docs/evidence/sql.md (USQ114, directions of EXECSP).
- 2026-12-26 17:54 behaviour against main:
  - Refused now before the call: the chosen overload differs in direction from the call (was a wrong value), or every fitting one does (also where PostgreSQL would have given its own error).
  - Refused now after the call: an expression as a parameter beside overloads of different directions, where the row tells a disagreeing one or does not tell which.
  - Runs now: EXECSP OUT for INOUT; INOUT text for a declared OUT of another type; P(INTEGER) beside P(TEXT) by the digits; a function chosen beside a procedure of the name; pg_temp; void functions without a cursor; VARIADIC with numbers.
  - Same refusal, now with a code: CLOSE with other than one row, USQ114, no value.
- 2026-12-26 17:54 tests to run on EC2 (grep "test result|FAILED|panicked|error:|overflow|signal"):
  1. ec2.sh t0685-postgresql-calls 'cargo check --locked --workspace --tests'
  2. ec2.sh t0685-postgresql-calls 'cargo check --locked --tests -p cobaltite-description -p cobaltite-interp --features cobaltite-description/odbc,cobaltite-interp/odbc'
  3. cargo test --locked --no-fail-fast -p cobaltite-description --lib
  4. cargo test --locked --no-fail-fast -p cobaltite-rules (unspecified_sql, manual_pages)
  5. cargo test --locked --no-fail-fast -p cobaltite-interp --test sql
  6. cargo test --locked --no-fail-fast -p cobaltite-java --test sql --test unspecified (the 3 rows of USQ114 in Unspecified.java are written by hand: if they differ, COBALTITE_WRITE_UNSPECIFIED=1)
  7. bash tools/odbc-test.sh --no-fail-fast (new: overloads_of_postgresql_..., close_of_a_call_...; changed: calls_of_postgresql_..., directions_of_parameters_...)
- 2026-12-26 17:54 to watch in 7: that psqlODBC and PostgreSQL choose as the unit test computes; the query of pg_proc with 12 columns; CREATE PROCEDURE in PG_TEMP; CAST(NULL AS t) for OUT.

- 2026-12-26 18:09 procobol-engineer: the review worked in, still nothing compiled or run. Needs EC2. Patch C:/Users/lhttjdr/.cobaltite/patches/T0685.patch renewed.
  - 1, 2: beside any other routine of the name all values are cast (CallText::pinned). Where that does not make sure which one runs (pseudo-type, same types in another schema, bytes for a text), the row has to tell it, and routines which only take the sent values count as candidates.
  - 1: beside VARIADIC the types decide first; the only one without VARIADIC only where they do not tell.
  - 3: aligned leaves out VARIADIC with a default; values which come back with no fitting routine are refused.
  - 4: pages for each type found: Small Integer jaa1742952539433, Integer kpz1742952539497, Big Integer ocn1742952539566 (Visual COBOL 12.0). COMP, COMP-5, BINARY, COMP-X of 2 and 4 bytes, COMP-5 and COMP-X of 8 bytes: integer type first. S9(18) COMP is on no page, S9(18) COMP-3 is both SQL_DECIMAL and SQL_BIGINT: numeric first. Sizes between, S9(6) COMP-5, by their bytes: our reading.
  - 5: USQ114 only for the number of rows (Gave::not_one_row). 6: test of CLOSE after FETCH. 7, 8: left to the server, as on main.
- 2026-12-26 18:09 change against main by point 4 and the review:
  - COMP/COMP-5 S9(9) with P(INTEGER) beside P(NUMERIC) calls INTEGER, was NUMERIC; the same for SMALLINT and BIGINT. S9(9) COMP-5 with P(NUMERIC) beside P(DOUBLE PRECISION) calls DOUBLE PRECISION, was NUMERIC (preferred type for an integer).
  - Where the integer type does not tell the routine (S9(4) with INTEGER and NUMERIC) it stays NUMERIC.
  - P(INTEGER) beside P(VARIADIC NUMERIC[]) with a COMP-3 number calls the VARIADIC one, was INTEGER.
  - F(A) RETURNS t called as CALL F(:A, :Y OUT) is refused before the call; main put its result into Y. The form for a result is :Y = CALL F(:A).
- 2026-12-26 18:09 tests to run: the 7 commands above; new in 7: integers_for_routines_of_postgresql_...; changed: overloads_of_postgresql_..., close_of_a_call_....
- 2026-12-26 18:09 to measure in the EC2 round:
  - SQLPrepare + SQLNumResultCols/SQLDescribeCol of CALL and SELECT * FROM f() before SQLExecute with psqlODBC: are the names of the columns there without running it? If so, move the refusal of columns_among before the call.
  - which type psqlODBC sends for PIC X and for bytes (typed or open): decides review point 7.
  - format_type(bpchar, -1) gives "bpchar", not "character", which would cut to one character.

- 2026-12-26 18:15 procobol-engineer: second review worked in, still nothing compiled or run. Needs EC2. Patch renewed.
  - A: the only routine of a name gives its result, or the columns of its TABLE, to the OUT host variables as on main. The refusal of CALL F(:A, :Y OUT) in the list above holds only beside another routine.
  - B: pinned casts a literal, a text or bytes only where the parameter takes the type implicitly or the type is open, and never an expression. Numeric host variables are cast as on main.
  - C: new ODBC test routines_not_known_before_the_call_...: pseudo-type, two schemas, bytes for a TEXT, and 4.5, an expression and a PIC X for an INTEGER. The result of a scalar function is known by the name of the function (13th column of the query); composite results and domains stay unknown.
  - Integers: only 2, 4 and 8 bytes. S9(6) COMP-5 has 3 bytes without IBMCOMP, so NUMERIC, and 4 with it, so INTEGER: both tested. S9(7) COMP-5 is the example of the inference in the docs. S9(18) COMP-3 is NUMERIC, tested.
- 2026-12-26 18:15 to watch in command 7: the case of bytes in routines_not_known_... expects that psqlODBC sends bytea; if it leaves the type open, PostgreSQL takes the TEXT routine and the call gives 9.

- 2026-12-26 19:09 procobol-engineer: compiled, tested, committed ded91e266. Patch renewed.
  - Measured (PostgreSQL 16.16, psqlODBC 16.00): SQLPrepare + SQLNumResultCols/SQLDescribeCol give the column names of CALL and SELECT * FROM f() without running them. SQLExecDirect sends SQL_DECIMAL as numeric, SQL_VARBINARY as bytea, a text open; SQLPrepare leaves all types open. format_type(1042, -1) is bpchar.
  - Changed beyond compile fixes, for re-review:
    1. driver.rs known_before: where only PostgreSQL finds the routine and values come back, the statement is prepared and its columns compared before it runs, in call and open_call. Known::Among no longer reaches OwnRow::of.
    2. odbc.rs typed: in that case the text has CAST(? AS numeric/bytea/real/double precision), as the types of SQLPrepare are open and another routine was described than ran (seen in the test: F(ANYELEMENT) beside F(TEXT)). The same text is described and executed.
    3. Tests overloads_... and routines_not_known_...: these refusals now come before the call; a cursor is refused at OPEN, no longer at CLOSE after FETCH.
    4. Test directions_...: CBL_ODBC_PU returns NULL for its DATE and NUMERIC, as a DATE value which comes back is refused (code of main, see Open).
    5. "searched" of USQ114 names docs/evidence/sql.md in the form which sql_points_and_their_scopes wants.
  - Tests: check of the workspace without warnings; description --lib 81/81; odbc-test.sh 30/30 and 64/64. Before change 2, which touches only description: rules all passed, interp --test sql 292/292, java sql 325/325 and unspecified 2/2. Not run: the full suite.

- 2026-12-26 19:19 procobol-engineer: final review worked in, 4a49ea722 on ded91e266. Patch renewed.
  - The arm without a comparison only where the only routine has no INOUT or OUT parameter; tests CBL_ODBC_FI (INOUT A) and CBL_ODBC_FJ (INOUT A, OUT B), refused before they run. Two comments of tests; the PIC X case is pinned to 12 for both functions.
  - Tests: description --lib 81/81, odbc-test.sh 30/30 and 64/64, check of the workspace without warnings.
  - odbc-test.sh with UseServerSidePrepare=0 in the connection string: 30/30 and 59/64, see Open. SQLPrepare and SQLDescribeCol do not run the statement there either (measured).

## Result

Of several fitting routines the one which PostgreSQL chooses is computed by its rules, compared with the call before it runs, and called with all parameters cast to its types; where the choice is not known, the names of the columns, read after SQLPrepare, tell it or the call is refused; both before it runs. A declared OUT gets NULL. OUT of EXECSP is that of CALL. CLOSE with other than one row is USQ114. Verified on PostgreSQL 16.16 with psqlODBC 16.00.

Open, each a visible error of PostgreSQL (42883 or 42725) or as on main:
- a number inside an expression, F(:H) with F(INTEGER);
- S9(4) with P(INTEGER) beside P(BIGINT): both are as good for SMALLINT;
- a DATE, TIME or TIMESTAMP value which comes back of a routine is refused with "which is a defect of Cobaltite" (given_back in to_odbc.rs, on main too): needs a task;
- UseServerSidePrepare=0: the tests of routines pass with it, but for calls_of_postgresql_..., case CALL CBL_ODBC_P8(:NAME OUT, :VG) with a backslash in VG, which runs there instead of being refused. No SQLDescribeParam there (IM001), so 4 other tests end in their refusals;
- only the PostgreSQL 16 manual was read;
- parameters of pseudo-types are not cast where several routines fit.

commits: ded91e266, 4a49ea722

## Review

- 2026-12-26 18:00 reviewer: **RETURN**. Diff on bcccd3e02 read; nothing run. Server behaviour below is by the PostgreSQL rules, not measured. Points 1 to 3 are the goal of the task (as on main, but not closed); each needs an ODBC test.

Confirmed by reading:

1. **Value of another parameter, silently: one plain routine beside VARIADIC ones.** odbc.rs `CallText::chosen`, arm `(_, [one])`: when the plain one *takes* the values it is returned as `(one, true)`, without asking whether PostgreSQL would choose the VARIADIC one. With `is_only` true, driver.rs `text_of_call` casts only numbers, so the server is free to choose.
   - `P(IN A VARCHAR, INOUT B VARCHAR)` beside `P(INOUT A TEXT, VARIADIC B TEXT[])`, `CALL P(:NAME, :Q INOUT)` with PIC X. As bpchar or unknown, step 4.d/4.e prefers `text`: the VARIADIC one runs. Its row has one column, as has that of the plain one, so A goes into Q.
   - With numbers: `F(DOUBLE PRECISION)` beside `F(VARIADIC NUMERIC[])`, a decimal number: we pin the DOUBLE one, PostgreSQL has an exact match with the VARIADIC one. This contradicts openesql.md:384 ("the one which PostgreSQL chooses by the types is called").
2. **Same, one fitting function which is called with fewer values than the call has parameters.** `chosen` `(1, _)`, with `given` = Nothing for OUT of a function.
   - `F(IN A VARCHAR, OUT B NUMERIC)` beside `F(A TEXT) RETURNS NUMERIC`, `CALL F(:NAME, :Y OUT)`. `aligned` drops the second (one parameter for two), but the text sent is `SELECT * FROM F(?)`, for which PostgreSQL prefers TEXT. One column each: the result of the other function goes into Y.
   - The `Among` path has the same gap: a function which is not in `fitting` can run.
   - Fix for 1 and 2: cast all parameters whenever the name has more than one routine (`routines.len() > 1`), not only when more than one fits.
3. **Same, no routine fits by `aligned` but PostgreSQL runs one.** `aligned` refuses a left out VARIADIC parameter, which may have a DEFAULT. Then `fitting` is empty, `columns` is None, and `OwnRow::of` falls to `call.columns`, which only counts.
   - `P(INOUT A NUMERIC, IN B NUMERIC, VARIADIC C INTEGER[] DEFAULT '{}')`, `CALL P(:X, :Y OUT)`: A goes into Y.
   - Fix: let `aligned` leave out VARIADIC within `defaults`; and refuse a row where values come back, the name has routines and none fits.
4. **COMP-5 S9(9) with P(INTEGER) beside P(NUMERIC) calls NUMERIC: yes, a silent call of another routine than the page leads to.** uie1742952528511 has SQL_INTEGER for `PIC S9(9) COMP-5`, SQL_SMALLINT for `PIC S9(4) COMP-5` and SQL_DECIMAL for COMP-3. `Own::of_param` and to_odbc.rs:916 look at the digits only, not at the USAGE. Main left this to the server; the new code decides it and pins NUMERIC with casts.
   - The page is also cited for more than it says: openesql.md:386 and the comments of `Own` and `choice` give "PIC S9(9)" without COMP-5, and BIGINT is there for `PIC S9(18) COMP-3`.
   - Wanted: the integer type first for COMP-5, or a refusal where the two readings choose different routines. It changes which routine runs against main, so the PM decides. At least the docs must say it.

Smaller:

5. to_odbc.rs:900: the test for USQ114 is `rows != 1` with any `not_given`. `OwnRow::values` gives the error of the columns first, so a function RETURNS SETOF a composite type with two rows says "the row ... has the columns a, b" and then USQ114, the wrong reason. Same for `Among` with no row. Ask for the reason, not for the count.
6. Refusal after the call: the message says so (`after_procedure`: "the stored procedure has already run, and ..."), tested with NOAUTOCOMMIT. With AUTOCOMMIT the changes stay, and it looks avoidable: SQLPrepare and SQLDescribeCol before SQLExecute should give the names of the row without running it (a CALL has a row description too). To be measured on the box. With a cursor the program can FETCH the row of the disagreeing routine before CLOSE refuses; no test for that path.

Doubts:

7. `choice` takes a routine which only one of the two readings (type sent, type open) finds. A binary host variable with `P(TEXT)` beside `P(INTEGER)`: as bytea none takes it (42883), as unknown TEXT; the new `CAST(? AS text)` then passes `\x4142` silently. Depends on psqlODBC sending bytea; if it does, an error of main becomes a wrong value.
8. `choice` goes on to the integer types also when several routines take `numeric` equally well (`Ok(None)` has both meanings), while its comment and the docs say "only where no routine takes them".

Checked, nothing found: compile errors (types, borrows, struct literals of Param and Declared, the 12 columns); exact match, preferred types, unknown literals, domains (step 4.d with the base type), same types in two schemas and defaults among routines which do fit (left to the server, then row or refusal); directions of EXECSP; NULL for a declared OUT. USQ114: search recorded in docs/evidence/sql.md (en, zh, ja), refusal reached at CLOSE at the default and at `unguaranteed`. Docs in three languages, version tables, inventory and NOT_YET of Java are there. No comparison with a vendor compiler, no Cargo.toml change, no stolen `#[test]`.

- 2026-12-26 18:12 reviewer, second round: **RETURN**, for A to C. Read, nothing run; server behaviour by the PostgreSQL rules, not measured.

Points of the first round: 1, 2, 3 and 4 closed, each with an ODBC test (PV, FX, FY, PW, `integers_for_routines_...`). 5 closed (`not_one_row`, test CBL_ODBC_SC). 6: test of FETCH before CLOSE is there; the refusal before the call waits for the measurement. 7 closed for bytes, but see B. 8 closed.

To fix:

A. **`CALL F(:A, :Y OUT)` for F(A) RETURNS t: main gave the right value where F is the only routine of the name. Keep it there.**
   - PostgreSQL ("Functions with Output Parameters", from memory, not opened now) has OUT parameters as another way to write the result: `F(IN A, OUT B)` and `F(A) RETURNS t` are called alike and give the same single column. So Y gets the only value there is.
   - The page of CALL (iaq1742951816041) has `:result = CALL` for a result and OUT for "an output parameter". It says nothing of OUT for a function without one, neither that it works nor that it is an error. No psqlODBC manual is in `reference/`, so nothing there speaks against it.
   - The new refusal is wider than the log says: `F(A) RETURNS TABLE(X, Y)` with `CALL F(:A, :X OUT, :Y OUT)`, right on main by the order of the columns, is refused too (`aligned` drops mode t).
   - Wanted: with `routines.len() == 1`, a function which takes the sent values (`takers`) and gives as many columns as the call has OUT is called, its numbers cast. Beside another routine of the name it stays refused. Test both; turn the FZ case into a value and give FZ a second routine for the refusal. State it in the docs.
B. **New silent values by the explicit casts: `CallText::pinned` casts beside any other routine, also where the parameter does not take the type by an implicit cast.** An unrelated overload then turns an error of main into a value.
   - `P(INTEGER)` beside `P(INTEGER, INTEGER)`, `CALL P(4.5)`: one fits, so main sent `P(4.5)`, 42883. Now `CAST(4.5 AS integer)`: runs with 5. The same for an expression, `CALL P(:I + 0.5)`.
   - Same routines, PIC X with '12': `CAST(? AS integer)` runs, where main has 42883 if the driver sends bpchar.
   - `chosen` returns the only fitting one, and the only one without VARIADIC, without asking whether it takes the values; bytes are the only exception in `pinned`.
   - Fix: cast a literal, a text or an expression only where its type is the declared one, is in `accepts`, or is unknown (`'...'`, NULL); else leave it as it is written, with `is_sure` false. Host variables which are numbers stay as on main. Tests: 4.5 and PIC X.
C. **The three cases which cannot be pinned are tested only in the unit test** (`pinned`, `candidates`). No ODBC test runs a pseudo-type, the same types in two schemas, or bytes for a text; the place in `columns_among` is reached only by an expression. Each needs one ODBC case (told by the names, or refused).
   - By reading, all three go to `Among`, so none is silent.
   - But the names tell less than the docs say: `columns_among` lets a candidate without names (a function RETURNS a scalar) match every row. `F(IN A ANYELEMENT, OUT B NUMERIC)` beside `F(A TEXT) RETURNS NUMERIC` is refused after the call though the column is `b` and not `f`; main gave the value. The column of a scalar has the name of the function; only a composite result has unknown names. Use that, or say it in the docs.

Integer types against the pages (jaa1742952539433, kpz1742952539497, ocn1742952539566, uie1742952528511):

- Right for 2 and 4 bytes (COMP, COMP-5, COMP-X, BINARY; COMP-4 is on the page of SMALLINT and is COMP here) and for 8 bytes COMP-5 and COMP-X. S9(18) COMP is on none of them: numeric, as on main.
- S9(18) COMP-3: two pages have it as BIGINT, uie1742952528511 also as DECIMAL by the general row. Numeric first is defensible and as on main, but only docs/evidence/sql.md says it. Say it in openesql.md, and test it beside P(BIGINT) and P(NUMERIC): no test has it.
- Sizes between: not named as ours. openesql.md:386 (zh, ja too) says "are taken by their bytes too" right after the pages. Two different cases:
  - S9(5) to S9(8) in 4 bytes, S9(10) to S9(17) COMP-5 in 8: the pages define the types as "a 4-byte integer" and "an 8-byte integer", so it is an inference from them. Name it as ours; no registered point needed in my view.
  - 1, 3, 5, 6 and 7 bytes (`whole_of` has `0..=2`, `3..=4`, `5..=8`): no SQL type of these pages has such a size, so "by its bytes" does not follow. Take numeric as on main, which needs no point; if they stay integers, that is a choice which no page settles and needs one.

Small: the comment "Not known: the names of the row tell the routine" stands twice in odbc.rs (unit test); S9(4) COMP-5 with P(INTEGER) beside P(NUMERIC) calls NUMERIC, where PostgreSQL has 42725 for a smallint: as on main and in the docs, fine. No compile error found.

- 2026-12-26 19:12 reviewer, final round, ded91e266: **RETURN**, one condition in driver.rs and a test. Read, nothing run.

To fix:

- **driver.rs, `text_of_call`, arm `_ if fitting.is_empty() && routines.len() < 2 => None`: still a value of another parameter, silently.** Only the number of columns is compared, also where the only routine has INOUT parameters.
  - `F(INOUT A NUMERIC)`, `CALL F(:X, :Y OUT)`: two parameters for one, so nothing fits; `SELECT * FROM F(?)` runs and the value of A goes into Y. For a routine which fits, `agrees` refuses just this ("INOUT in the database and IN in the call"). Also `F(INOUT A, OUT B)` with `CALL F(:X, :Y OUT, :Z OUT)`: A into Y, B into Z.
  - As on main, and my proposal A of the second round did not exclude it. It is the goal of the task.
  - Fix: take this arm only where the routine has no parameter of mode b or o (a scalar result or TABLE, as FZ and FQ). Else `candidates` refuses it before it runs. Test: `F(INOUT A NUMERIC)`.

The four points:

1. `known_before`: right. The bound values live until the columns are read, the handle is freed on every path, an error of PostgreSQL is that of the call, and nothing runs before the refusal, in `call` and `open_call`.
2. `typed`: right. The same text is described and executed; `?` in quotes is left; the order of the parameters is that of the markers. Not covered, as the log says: UseServerSidePrepare=0. Whether psqlODBC then describes without running the statement is not measured either; add that to the Open item.
3. Tests of the refusals: stronger, not weaker (no run at all, OPEN instead of CLOSE).
4. CBL_ODBC_PU with NULL instead of a DATE: not weakened for its point, as the spaces of DT would still fail for a DATE if they were sent. The refusal of a DATE which comes back is a defect of main and needs its own task.
5. USQ114: the text names the place of the search, the same in sql.toml and the Java table; default and `unguaranteed` tested at CLOSE.

Small, with the fix: cases.rs:13707 ("after the call") and 13781 ("refused after it") describe the old behaviour; in `routines_not_known_...` the PIC X case only compares two runs, so pin its value too.
- 2026-12-26 19:19 pm: fix 4a49ea722 read: the condition and the tests are as the final review asked. Passed.
- 2026-12-26 20:39 pm: merged with batch 282, main bb79e92c7.
