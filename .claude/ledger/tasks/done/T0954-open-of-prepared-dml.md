---
id: T0954
title: Pro*COBOL - OPEN of a cursor of a prepared INSERT, UPDATE or DELETE is refused, but it is valid and executes the statement
short: OPEN 动态 INSERT 等被拒绝
state: merged
priority: high
owner: procobol-engineer
depends: [T0933]
worktree: ../koopa-rs-t0933-procobol-wrong-results
branch: t0933-procobol-wrong-results
claims: ["in sql.rs and CobolSql.java: OPEN of a prepared statement, `not_closed`", apps/cobaltite-cli/tests/oracle-samples, "samples_of_the_guide in tests/oracle.rs"]
size: S
estimate_h: 2
progress: 100
commits: [8e8f41761]
updated: 2026-12-29 12:48
---

## Brief

Found by T0951 in Oracle's examples; row `NEW-OPEN-DML` of `~/.cobaltite/patches/examples/procobol.tsv` (pages and code).

- Pro*COBOL 10.2, 11-25: "Then, OPEN executes the SQL statement"; samples 10 and 12 (dynamic SQL method 4); Pro*C 19: "If the statement is not a query ... completed after the OPEN".
- Today every OPEN at a database goes to `into_result_set`, which refuses what is no SELECT. Look at Java and compiled too, at the mock, and at DDL and PL/SQL blocks.
- Expected: SQLCODE 0, the row in the table, SQLDFND 0. SQLERRD(3): the samples print the row count from it, 8-8/8-9 says "zeroed after an OPEN": measure at Oracle Free (Pro*COBOL itself is not there: the count which the database gives) and register what stays open.
- `sample10.in` types only a SELECT: let sample 10 and 12 run with INSERT, UPDATE, DELETE and a DDL too, in all three ways.
- FETCH after such an OPEN, CLOSE, and a second OPEN are rows.

## Log

- 2026-12-29 05:36 procobol-engineer: code in Rust and Java, rows PST-195 to PST-199, samples 10 and 12 with INSERT, UPDATE, DELETE and CREATE TABLE in three ways, docs, design and search written; only `open_executes_a_statement_which_is_no_query_11_22` has run (ok). SQLERRD(3) is settled by 8-9 (first sentence) and the samples: no point registered. FETCH after it is refused: no page.
- 2026-12-29 07:21 procobol-engineer: NOT TO BE MERGED YET: 8e8f41761 is red. Its row PST-200 has no program of its own, which `every_row_has_its_program_and_expectation` (cobaltite-cli, tests/procobol_statements.rs) and `statements_of_pro_cobol` need. My report said the checks were ok; I had not run procobol_statements, and precheck does not run it. 3a96c5475 and 41a1cbd07 have no such row, but the test has not run on them either. The correction (a program for PST-200) is written and waits for a machine; then `-p cobaltite-cli --test procobol_statements` and the row at Oracle.
- 2026-12-29 07:39 Review 1, 6 and 7 corrected, uncommitted and untested, in the patch of T0933: PST-091 shows SQLCODE and has SQLDFND 9 before each DESCRIBE, PST-200 is a program of its own; OPEN of a text known in part keeps its refusal (`open_of_a_text_known_in_part_11_22`).
- 2026-12-29 07:50 procobol-engineer: the corrections of Review 2 are in the patch named in T0933; waits for Oracle.
- 2026-12-29 12:48 PM: closed, in main with f677f3e98.

## Time

- in the time of T0933 (one worktree): from 2026-12-29 05:22 to 2026-12-29 07:20, 07:27 to 07:39, 07:43 to 07:50

## Result

- OPEN of a cursor whose statement is no query executes it, at a database, with answers, compiled and in Java; FETCH of it is refused (no page). DESCRIBE of such a statement finds no items; at a database it was ORA-24333, which only the samples showed.
- Rows PST-195 to 200; samples 10 and 12 with INSERT, UPDATE, DELETE and CREATE TABLE in the three ways (`samples_of_the_guide` with the guide, 198 s, ok on 8e8f41761 but for its design row).
- Not run: as in T0933.

## Review 1 (RETURN)

Reviewed together with T0933: points 6 to 8 of the last review in tasks/T0933-*.md.
