---
id: T0627
title: "Pro*COBOL: INSERT ... SET and BY NAME / BY POSITION (insert_set_clause, by_name_position_clause of SQL Language Reference 26)"
short: INSERT ... SET
owner: procobol-engineer
priority: high
size: S
estimate_h: 0.6
actual_min: 26
progress: 100
batch: 296
state: merged
worktree: ../koopa-rs-six-296
branch: none (staged on the merged SQL tree, base 71a5ff7b3; before: t0907-to-t0665-296-wip)
depends: T0622
claims: crates/cobaltite-grammars/kg/SQL.kg (insertStatement), crates/cobaltite-parser/tests/sql_insert.rs
---

## Brief

Seen in T0622: these forms of INSERT are not in the grammar and were not looked into. Find from which version they exist and whether Pro*COBOL's own manual allows them in static SQL (its precompiler grammar may be older than the server), then add them by version or refuse with the page. Medium: only the newest database has them.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 16:02 → 16:09 procobol-engineer (the six on the merged SQL tree, about 1 min for each)
- 2026-12-29 14:52 → 14:55 procobol-engineer (rebase of the six, about 1 min for each)
- 2026-12-29 12:40 → 13:18 procobol-engineer (compile and tests of the six, about 6 min for each)
- 2026-12-29 12:27 → 12:42 procobol-engineer (the join of the six, about 3 min for each)

- 2026-12-29 11:43 → 12:25 procobol-engineer (T1007, T0627 and T0665 together)

## Cases

Pages: SQL Language Reference 23ai, INSERT, chapter 18, pages 70 (diagrams), 78, 79; none in 21 (18-62) or 19. Pro*COBOL Developer's Guide 26, E.30: only VALUES and a subquery, as for t_alias.

| form | places | rows |
|---|---|---|
| SET a = v, ...; SET (..), (..); DEFAULT, NULL; with alias, RETURNING, AT, FOR n | static, multitable INSERT, PL/SQL block | PST-390, 363 |
| VALUES (..), (..) | static, PL/SQL block | PST-391, 363 |
| BY NAME, BY POSITION before SELECT, a parenthesis, WITH | static, PL/SQL block | PST-392 |
| host variable, host table, table with scalar, FOR n; SQLERRD(3) | run, Java, compiled (same library) | PST-393 |
| not of Pro*COBOL (Db2, OpenESQL) | refused before the run where a host variable is in it; strict mode of OpenESQL | PST-394 |
| strict mode by version; graph (columns written and read); remark lint.sql.values-first-element | check, graph, lint | PST-395, graph.rs |

## Log
- 2026-12-29 14:55: rebased on 9e17b6ef0 (sql-tree-295), branch t0907-to-t0665-296-wip, 14 commits, not compiled there; patches and the tests to run: ~/.cobaltite/patches/batch296/t0907-to-t0665 (tests.txt). The tested tree on the old base stays as t0907-to-t0665-295.
- 2026-12-29 13:18: compiles without warnings, also with the feature oracle; corrections in 40b15461a. Without a database: rules, parser, semantics, golden full, plsql, unspecified, graph and json (names with sql, password), compile (REF DATA) green; interp sql 422/426, java sql 458/462, description 98/99, compile examples_of_openesql red: all of the base, corrected uncommitted in koopa-rs-t0971-check. No Oracle run yet: after the rebase.
- 2026-12-29 12:42: in one tree with the others, commits 33e215a75, 0b7d5ad63 in t0907-to-t0665-295, on a snapshot of koopa-rs-t0971-check. Not compiled, no test ran: waits for the first SQL tree. The message of INSERT without Pro*COBOL is "not supported yet without Pro*COBOL"; GRANT and REVOKE of the SQL Language Reference 26 are read (PST-399).

- 2026-12-26 03:34 pm: created from the T0622 report.
- 2026-12-29 16:09 On the merged SQL tree of batch 296 (tree afa47f539 on 71a5ff7b3): staged in ../koopa-rs-six-296 (tree da0a60a3c), not committed, not compiled. Two conflicts settled as the union (calls.rs, unspecified-inventory.tsv). Patch and tests.txt: ~/.cobaltite/patches/batch296/t0907-to-t0665/.

## Result

INSERT with SET, BY NAME, BY POSITION and several rows in VALUES (SQL Language Reference 23ai, chapter 18) is read, runs with host variables and tables in run and Java, and is reported by strict mode before 23. SQLERRD(3) counts each row of each element.

Affected: such a program was refused before the run and goes to the database now; strict mode with a version before 23 reports it (docs/using/input/sql.md, "Programs this changes", PST-390 to 363, 365).

Open: the ROWID after INSERT ... SET in Java is not measured (T1007, Commands, 5).

## Notes for others
- 2026-12-29 12:25 Committed 3d7eb9d32. Patches: ~/.cobaltite/patches/batch295/t1007-t0627-t0665/. Not compiled in Rust, no test run: javac without errors, rustfmt as a parse check, `precheck.py text 569d9b11d` clean. Waits for a machine; commands in T1007.

## Review 1 (PASS)

T0937 PASS. T0627 PASS. T1007 and T0665 RETURN, one small point each.
All by reading. I compiled nothing and ran none of the new code. Trials used only the older built binary in the main checkout. The authors of these commits have not run a test either.

**T0937 (43121110d), second round: PASS**
- The three points of the last review are answered: the second try is gone in Rust and Java, the false Java message is gone, and the JA16SJIS exception is in the test, the guide (en, zh, ja) and java.md.
- I found nothing new in what the corrections changed.

**T1007 (c4003ac89): RETURN, a refusal without a test at its place**
- crates/cobaltite-java/src/sql.rs, `Translator::sql` (the loop over `held_places`) now refuses REF of a parameter of a parameterized section in Java. The commit has no test for it, and neither the guide nor PST-350 to 359 name it. docs/using/input/sql.md says "run, compiled and Java" without this exception.
- Program (Micro Focus, DYNAMIC=ANSI): `PERFORM SETS(REFERENCE X)` with `SETS SECTION (REFERENCE P AS T5). EXEC SQL SET DESCRIPTOR 'D' VALUE 1 REF DATA = :P END-EXEC.`
- The place can be reached: the older binary runs this program up to the SET (it stopped there only because my trial had no COUNT), and its `java` command reported no error.
- To do: a Java test with the message, a case row, and a line in the guide (en, zh, ja) with its row in "Programs this changes".
- Otherwise I found no fault: run, compiled and Java keep the address in the same way, and storage which is gone is refused before the statement does anything.
- Note: the task's own case list names VARCHAR, EXTERNAL and a subscript changed after the SET. None has a row or a test.

**T0627 (3d7eb9d32): PASS**
- Rust and Java count the rows by the same rule.
- ROWID after INSERT ... SET in Java: `wantsGeneratedKeys` does not ask for it, so SQLROWIDGET is refused with a message that names the reason. Nothing is wrong without a word.
- Note: crates/cobaltite-ir/src/sql.rs:~824 says that more than one row in VALUES is "of Pro*COBOL". SQL Server and Db2 LUW have it too (from my own knowledge, I found no page in the repository). It was refused before as "not understood". Better: "not supported yet without Pro*COBOL"; PST-364 should say the same.

**T0665 (4710ede06): RETURN, a password still comes out in a message**
- crates/cobaltite-description/src/sql.rs:5013 and crates/cobaltite-java/src/CobolSql.java:10640 (`not_known` / `notKnown`) mask the statement but print the dynamic text as it is.
- Program: `STRING "ALTER USER U IDENTIFIED BY Secret9 PROFILE " W DELIMITED BY SIZE INTO Q`, where W is a parameter which the description does not have. Then PREPARE S1 FROM :Q, DECLARE C1 CURSOR FOR S1, OPEN C1.
- `cobaltite sql` of the older binary prints "OPEN C1, as only part of the text of the statement is known: ALTER USER U IDENTIFIED BY Secret9 PROFILE ...". The commit does not change this line. DESCRIBE and EXECUTE with a descriptor reach it too.
- It makes docs/using/input/sql.md:1017 and 1020 false (messages; a host variable which holds a dynamic statement).
- To do: mask `text` in both places and add this program to the tests of run and Java.
- Notes, both for the guide's list of what is still shown:
  - `EXECUTE IMMEDIATE :A || :P` shows the password in :P when IDENTIFIED BY is in the value of :A.
  - A PL/SQL variable with the password as a literal (`PW VARCHAR2(30) := 'Secret9'`) shows it.
- I found no other leak in the statement record, ir, graph, Java comments or the remaining messages of sql.rs. Not checked: `'... BY '||:P` without spaces around `||`.

**For the join:** PST-350 to 359 are also in design/cases/rules-to-code.tsv (1181c6cf5), so drop them there. Graph format 24 is also used in the T0924 tree.

**found.md:** no older defect to add.

**Proposed line for cases.md:** "A message with two texts (the statement and what it executes): is each of them masked and cut, not only the first?"
