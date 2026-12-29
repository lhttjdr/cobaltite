---
id: T1007
title: Pro*COBOL - REF DATA of a parameter is not kept as an address
short: Pro*COBOL：REF DATA 参数地址
state: merged
priority: high
size: S
estimate_h: 3
owner: procobol-engineer
worktree: ../koopa-rs-six-296
branch: none (staged on the merged SQL tree, base 71a5ff7b3; before: t0907-to-t0665-296-wip)
depends: [T0883, T0933]
claims: [crates/cobaltite-interp sql descriptors, CobolSql.java]
progress: 100
batch: 296
actual_min: 25
---

## Brief

SET DESCRIPTOR ... REF DATA = :P with P a parameter: a FETCH in a later CALL writes into that call's argument, and a FETCH by the caller after the CALL stops with "is used, but the program was called without it"; Java loses the value without a word. The address counts (guide, REF semantics of ANSI dynamic SQL: find the page). run, compiled and Java; REF INDICATOR and REF RETURNED_LENGTH too. Programs: ~/.cobaltite/patches/batch294/t1007/.

## Cases

Pages: Developer's Guide 26, 10.4.1, 10.4.2, 10.6.4; Programmer's Guide 10.2, 10-6. Each in run, compiled and Java. check, lint, graph: no change (the statement reads and writes the same names); looked at, not changed.

| place | cases |
|---|---|
| host variable of REF | parameter (PST-380, 351), record of LINKAGE with SET ADDRESS OF (354), WORKING-STORAGE (neighbour: as now), table (357), VARCHAR, item with a subscript whose index changes after SET, Local-Storage (356), BY CONTENT argument (356), EXTERNAL |
| item | DATA, INDICATOR, RETURNED_LENGTH (350, 352); DATA without REF is a copy (355); INDICATOR without REF is a value |
| statement which uses it | FETCH, EXECUTE with input (353), EXECUTE INTO, OPEN USING; DESCRIBE does not use the addresses |
| who | second CALL, caller after the CALL, after CANCEL, recursion |
| storage gone | refused before the statement does anything, message names the SET (356); a second SET puts it right (359) |
| not allowed | REF before TYPE, LENGTH (358): refused before the run |

## Log
- 2026-12-29 14:55: rebased on 9e17b6ef0 (sql-tree-295), branch t0907-to-t0665-296-wip, 14 commits, not compiled there; patches and the tests to run: ~/.cobaltite/patches/batch296/t0907-to-t0665 (tests.txt). The tested tree on the old base stays as t0907-to-t0665-295.
- 2026-12-29 13:18: compiles without warnings, also with the feature oracle; corrections in 40b15461a. Without a database: rules, parser, semantics, golden full, plsql, unspecified, graph and json (names with sql, password), compile (REF DATA) green; interp sql 422/426, java sql 458/462, description 98/99, compile examples_of_openesql red: all of the base, corrected uncommitted in koopa-rs-t0971-check. No Oracle run yet: after the rebase.
- 2026-12-29 12:42: in one tree with the others, commits 6a82eb72e, 0b7d5ad63 in t0907-to-t0665-295, on a snapshot of koopa-rs-t0971-check. Not compiled, no test ran: waits for the first SQL tree. Review: the Java refusal of REF of a section parameter has its test in run and Java, PST-400, the guide and design.

- 2026-12-29 12:25 Committed c4003ac89. Patches: ~/.cobaltite/patches/batch295/t1007-t0627-t0665/. Not compiled in Rust, no test run: javac without errors, rustfmt as a parse check, `precheck.py text 569d9b11d` clean. Waits for a machine; commands in T1007.
- 2026-12-29 16:09 On the merged SQL tree of batch 296 (tree afa47f539 on 71a5ff7b3): staged in ../koopa-rs-six-296 (tree da0a60a3c), not committed, not compiled. Two conflicts settled as the union (calls.rs, unspecified-inventory.tsv). Patch and tests.txt: ~/.cobaltite/patches/batch296/t0907-to-t0665/.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 16:02 → 16:09 procobol-engineer (the six on the merged SQL tree, about 1 min for each)
- 2026-12-29 14:52 → 14:55 procobol-engineer (rebase of the six, about 1 min for each)
- 2026-12-29 12:40 → 13:18 procobol-engineer (compile and tests of the six, about 6 min for each)
- 2026-12-29 12:27 → 12:42 procobol-engineer (the join of the six, about 3 min for each)

- 2026-12-29 11:43 → 12:25 procobol-engineer (T1007, T0627 and T0665 together)

## Result

REF DATA, REF INDICATOR and REF RETURNED_LENGTH keep the address of the host variable at the SET, in run, compiled programs and Java; storage which is gone is refused before the statement does anything.

Affected: a program which SETs REF in one CALL and uses the descriptor in a later one, or in the caller; which moves a record by SET ADDRESS OF after the SET; or whose storage is gone (docs/using/input/sql.md, "Programs this changes", PST-380 to 359).

At the join: 1181c6cf5 has the rows PST-380 to 359 in design/cases/rules-to-code.tsv and the section "REF DATA keeps an address" in design/rules-to-code.md. They are in procobol-statements here: drop them there. The evidence hunk is the same in both.

## Commands

For T1007, T0627 and T0665; after step 1 to 4 of T0907, in the same tree (one compile, one Oracle run for all six: the whole suites of step 4 of T0907 and the third command of step 4 here are the same, run it once); M is the machine, one run at a time in the worktree.

1. Compile, no warnings:
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'cargo check --locked --workspace --tests'
2. The tests of the three:
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'KOOPA_JAVA=$HOME/koopa cargo test --locked --no-fail-fast -p cobaltite-core -p cobaltite-grammars -p cobaltite-runtime -p cobaltite-parser -p cobaltite-semantics -p cobaltite-ir -p cobaltite-graph -p cobaltite-description'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'cargo test --locked --no-fail-fast -p cobaltite-interp'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'cargo test --locked --no-fail-fast -p cobaltite-cli --test compile --test graph --test json --test lint'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'cargo test --locked -p cobaltite-rules --test manual_pages'
   Red on the base already: `returning_into_descriptor_10_17_10_18` (interp and java sql).
3. Grammar (SQL.kg, T0627):
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'KOOPA_JAVA=$HOME/koopa COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'COBALTITE_WRITE_OVERVIEW=1 cargo test --locked -p cobaltite-parser --test diagrams syntax_diagram_overview' (then copy docs/(zh/|ja/)dialects/syntax-diagrams back and commit what changed)
4. Oracle, after /run/oracle-ready:
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh _t0627'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh statements_of_pro_cobol'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-six-296 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start COBALTITE_ORACLE_SUITES="oracle sjis settings" bash tools/oracle-test.sh --no-fail-fast'
5. To measure with it: whether Java has a ROWID after INSERT ... SET. `CobolDatabase.wantsGeneratedKeys` asks for keys only for VALUES.

## Notes for others

### Research, 2026-12-29, 2

Rows PST-380 to 359 in design/cases/rules-to-code.tsv (t0997-mf-research, 1181c6cf5); evidence docs/evidence/sql.md#procobol-ref-data-address. The brief is right. Also wrong: REF DATA of a record of LINKAGE, then SET ADDRESS OF: the FETCH writes into the new area (PST-384); EXECUTE in the caller with an input descriptor stops too (PST-383). To refuse: an address whose storage is gone (PST-386).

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
