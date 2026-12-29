---
id: T0665
title: Mask passwords in SQL other than CONNECT (CREATE or ALTER USER ... IDENTIFIED BY, database links)
short: SQL 里的密码遮盖
state: blocked
priority: high
owner: procobol-engineer
size: S
worktree: ../koopa-rs-six-296
branch: none (staged on the merged SQL tree, base 71a5ff7b3; before: t0907-to-t0665-296-wip)
estimate_h: 0.4
depends: [T0513]
actual_min: 26
---

## Brief

T0513 masks every CONNECT form in messages, the statement record, JSON, ir, Java comments and the graph export (cobaltite-core). Statements such as CREATE USER, ALTER USER, CREATE DATABASE LINK, SET ROLE ... IDENTIFIED BY are not masked. Go by the SQL Language Reference; the same outputs, the same table test.

## Time
- 2026-12-29 16:02 → 16:09 procobol-engineer (the six on the merged SQL tree, about 1 min for each)
- 2026-12-29 14:52 → 14:55 procobol-engineer (rebase of the six, about 1 min for each)
- 2026-12-29 12:40 → 13:18 procobol-engineer (compile and tests of the six, about 6 min for each)
- 2026-12-29 12:27 → 12:42 procobol-engineer (the join of the six, about 3 min for each)

- 2026-12-29 11:43 → 12:25 procobol-engineer (T1007, T0627 and T0665 together)

## Cases

Pages: SQL Language Reference 26, chapters 10 to 19 (syntax of each statement with IDENTIFIED BY, REPLACE, SECRET, transport_secret); the same in 21.

| where | cases | rows |
|---|---|---|
| form | each statement of crates/cobaltite-core/tests/data/statement-passwords.txt; EXTERNALLY, GLOBALLY, USING package, EXTERNAL STORE are none | PST-396 |
| place | static; literal of EXECUTE IMMEDIATE, PREPARE, block; host variable with the statement; variable joined with `||`; USING | PST-397 |
| output | message, refusal, record (json, sql), ir, unknown, graph (format 24), Java comment; not the SQL sent | PST-396 |
| nested | CONNECT in a refused statement of COBOL (`shortened`) | PST-398 |
| none | value of INSERT, SELECT; MOVE and VALUE of COBOL; statements of SQL Server and Db2 (not yet) | unit tests, guide |

## Log
- 2026-12-29 14:55: rebased on 9e17b6ef0 (sql-tree-295), branch t0907-to-t0665-296-wip, 14 commits, not compiled there; patches and the tests to run: ~/.cobaltite/patches/batch296/t0907-to-t0665 (tests.txt). The tested tree on the old base stays as t0907-to-t0665-295.
- 2026-12-29 13:18: compiles without warnings, also with the feature oracle; corrections in 40b15461a. Without a database: rules, parser, semantics, golden full, plsql, unspecified, graph and json (names with sql, password), compile (REF DATA) green; interp sql 422/426, java sql 458/462, description 98/99, compile examples_of_openesql red: all of the base, corrected uncommitted in koopa-rs-t0971-check. No Oracle run yet: after the rebase.
- 2026-12-29 12:42: in one tree with the others, commits 2095d5693, 0b7d5ad63 in t0907-to-t0665-295, on a snapshot of koopa-rs-t0971-check. Not compiled, no test ran: waits for the first SQL tree. Review: `not_known` and `notKnown` mask the text too (test text_known_in_part). `:P||` and `:P)` without spaces, and a function around the variable (`DBMS_ASSERT.ENQUOTE_NAME(:P)`), showed the value: corrected in Rust and Java. The two cases still shown are in the guide. ADMINISTER KEY MANAGEMENT and the passwords of SQL Server and Db2: found.md.

- 2026-12-26 11:58 pm: created from T0513.
- 2026-12-26 12:13 pm: also: `shortened` in crates/cobaltite-ir/src/syntax.rs quotes the first 60 characters of an unsupported statement, which could hold the password of a nested CONNECT (from T0513, not proven). Test the masking of EXECUTE SQL CONNECT in Java too.
- 2026-12-26 12:15 pm: the leak through `shortened` is shown by reading (review of T0513), on main too: dialect MF, F indexed, READ F PREVIOUS AT END EXEC SQL CONNECT 'U/PW1' END-EXEC END-READ; files.rs:939-951 quotes PW1 in the refusal.
- 2026-12-29 12:25 Committed 4710ede06. Patches: ~/.cobaltite/patches/batch295/t1007-t0627-t0665/. Not compiled in Rust, no test run: javac without errors, rustfmt as a parse check, `precheck.py text 569d9b11d` clean. Waits for a machine; commands in T1007. The Java reading of the passwords was run by itself over both files of forms and the 57 pairs of the unit tests: all equal.
- 2026-12-29 16:09 On the merged SQL tree of batch 296 (tree afa47f539 on 71a5ff7b3): staged in ../koopa-rs-six-296 (tree da0a60a3c), not committed, not compiled. Two conflicts settled as the union (calls.rs, unspecified-inventory.tsv). Patch and tests.txt: ~/.cobaltite/patches/batch296/t0907-to-t0665/.

## Result

The passwords of the statements of Oracle are *** in messages, the record, ir, unknown, the graph and the Java comments, also in dynamic statements, host variables and USING. The leak by `shortened` is closed (with --dialect ibm: READ F PREVIOUS with a CONNECT in it).

Affected: who reads a password in these outputs, or copies an answer from them, finds ***; a base layer of graph format 23 is refused, write it anew (docs/using/input/sql.md, "Passwords in the statements of Oracle"; docs/ai/graph-export/README.md).

At the join: the graph format is 24 here, and also in the data-flow tree (t0924-snap); one 24 is enough where both are in the batch.

Open: GRANT ... IDENTIFIED BY and ADMINISTER KEY MANAGEMENT are not understood by the grammar and refused, though valid (SQL Language Reference 26, chapters 10 and 18). The passwords of SQL Server and Db2 (CREATE LOGIN, SET ENCRYPTION PASSWORD) are not masked.

## Review 1 (RETURN)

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
