---
id: T0937
title: Pro*COBOL - host tables bound as CHAR over 2000 characters come short where the sets differ
short: CHAR 宿主表超 2000 字符
batch: 296
state: merged
priority: high
size: M
estimate_h: 2
owner: procobol-engineer
depends: [T0906]
claims: []
progress: 100
worktree: ../koopa-rs-six-296
branch: none (staged on the merged SQL tree, base 71a5ff7b3; before: t0907-to-t0665-296-wip)
actual_min: 25
updated: 2026-12-29
---

## Brief

Possible silent wrong result, seen by T0906: a host table of `EXEC SQL VAR ... IS STRING/CHARZ` over 2000 characters, with NLS_LANG in another set than the database and `plsql = "database"`; Oracle Free gave LENGTH 2976 for 3000 characters. Find the page (OCI, bind of CHAR in PL/SQL, the 2000 bytes of CHAR), measure at both databases, for scalars and tables, CHARF, CHARZ and STRING, SQL statements and blocks; then the right value or a refusal before the block runs, alike in run, compiled and Java.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time
- 2026-12-29 16:02 → 16:09 procobol-engineer (the six on the merged SQL tree, about 1 min for each)
- 2026-12-29 14:52 → 14:55 procobol-engineer (rebase of the six, about 1 min for each)
- 2026-12-29 12:40 → 13:18 procobol-engineer (compile and tests of the six, about 6 min for each)
- 2026-12-29 12:27 → 12:42 procobol-engineer (the join of the six, about 3 min for each)
- 2026-12-29 11:14 → 11:42 procobol-engineer (T0907, T0908 and T0937 together)

## Log
- 2026-12-29 14:55: rebased on 9e17b6ef0 (sql-tree-295), branch t0907-to-t0665-296-wip, 14 commits, not compiled there; patches and the tests to run: ~/.cobaltite/patches/batch296/t0907-to-t0665 (tests.txt). The tested tree on the old base stays as t0907-to-t0665-295.
- 2026-12-29 13:18: compiles without warnings, also with the feature oracle; corrections in 40b15461a. Without a database: rules, parser, semantics, golden full, plsql, unspecified, graph and json (names with sql, password), compile (REF DATA) green; interp sql 422/426, java sql 458/462, description 98/99, compile examples_of_openesql red: all of the base, corrected uncommitted in koopa-rs-t0971-check. No Oracle run yet: after the rebase.
- 2026-12-29 12:42: in one tree with the others, commits 51fbaf3f5, bf5c93bd9 in t0907-to-t0665-295, on a snapshot of koopa-rs-t0971-check. Not compiled, no test ran: waits for the first SQL tree.
- 2026-12-29 11:42 Code, Java, tests, tables, guide and evidence written; not compiled in Rust (javac without errors, precheck text ok): waits for a machine. Patch ~/.cobaltite/patches/batch295/t0937-t0908/0002-*.patch, on 1deb5a6a5.
- 2026-12-29 16:09 On the merged SQL tree of batch 296 (tree afa47f539 on 71a5ff7b3): staged in ../koopa-rs-six-296 (tree da0a60a3c), not committed, not compiled. Two conflicts settled as the union (calls.rs, unspecified-inventory.tsv). Patch and tests.txt: ~/.cobaltite/patches/batch296/t0907-to-t0665/.

## Result
A host table of STRING, VARCHAR and LONG VARCHAR goes as a PL/SQL table of VARCHAR2 (Table 6-1), PLB-072 and 073. Where the block does not compile so, it goes again with a table of CHAR, so that a program with a parameter TABLE OF CHAR still runs (PLB-074); the error is that of the first (PLB-075). An element of a table of CHAR which Oracle gives too small a LENGTH is refused before the block (PLB-076). The research rows PLB-040 to 048 of 7f4556d9d are answered by these; PLB-049 is right up to 8001 bytes and refused above.

Affected: programs with such tables, by the table in docs/using/input/interpreters.md, "Host tables" (en, zh, ja): no blanks behind a value which the block gives; Java now runs them.

To run: T0907, "Commands for the Oracle run". Not tested yet: everything in Rust and with a database.

## Notes for others

### Research, 2026-12-29, 2

Rows PLB-040 to 052 (7f4556d9d); evidence docs/evidence/sql.md#procobol-text-tables-of-a-block. The cause for STRING is another than the brief has: Table 6-1 of the guide maps STRING, VARCHAR and LONG VARCHAR to a PL/SQL table of VARCHAR2, not of CHAR; the comment in crates/cobaltite-description/src/sql/to_database.rs (kinds) and database.rs (TableKind::Char) says the manuals give none, which is wrong. CHAR stays for CHARZ and CHARF. That a VARCHAR table goes as CHAR is read in the code, not run. The measurements needed are listed in the evidence.

### Measured, 2026-12-29, procobol-engineer

~/.cobaltite/patches/batch295/t0937-t0908/measured-binds.tsv (code beside it: measure.patch); columns: bytes of a byte bind or 0, set of the database, NLS_LANG, case, result of Oracle Database Free 23.26.4. ASCII letters; elements of 2000 to 8001 and 32767.
- Table of VARCHAR2: LENGTH is right for 2000 to 8001 bytes, both sets, each NLS_LANG. 32767 is refused by our own limit, but for US7ASCII, where it is right.
- Table of CHAR (now STRING): short from 2001 with US7ASCII (3000 gives 2844 or 2980), from 8000 with UTF8, at 8001 with AL32UTF8 at a JA16SJIS database. LENGTHB stays right.
- CHARF, bound by bytes: right up to 8001; a table of 32767 given to a TABLE OF CHAR parameter is short in five of eight combinations.
- A table of VARCHAR2 given to a parameter TABLE OF CHAR is ORA-06550, and so is CHAR to TABLE OF VARCHAR2: the change for STRING stops programs which pass it to a TABLE OF CHAR.
- Not measured: CHARF of 8002 to 32766 bytes in another set (refused); a CHARF element which the block gives its full length, which was ORA-06502 at 2000, 2001, 3000 and 8001 bytes in the measurement but not at 8000 and 32767: a possible defect, for a task.
- PICX=VARCHAR2 still makes a host table of EXEC SQL VAR CHARF or CHARZ one of VARCHAR2, where Table 6-1 has CHAR. Not changed, as programs may rest on it.

## Review 1 (RETURN)

By reading only: nothing compiled or run. T0928 left to a590a9906d74e9161, as you said.

**Verdicts: T0907 RETURN (one red test; the code is right). T0908 RETURN (one refusal). T0937 RETURN (three points).**
I found no compile error in the Rust and Java parts I read (borrows in `check_using`, `executed_block`, vendor/oracle).

**T0907, 1deb5a6a5**
1. **Red test.** crates/cobaltite-interp/tests/sql/cases.rs:2566, `nested`: the inner text is `BEGIN :B := new; END;`, with `new` unquoted. The block gets ORA-06550 instead of the expected SQLCODE 0 and `new`. It needs `''''new''''`, as crates/cobaltite-plsql/tests/sessions.rs does with `''''!''''`.
- Right: `Inner` is set for every block of EXECUTE IMMEDIATE, so review 3 point 1 is answered. UPL005 is tested at its place at refuse, measured and unguaranteed. I saw no clash in PID-051, 054, 055.
- Note: at `measured`, a value given before the EXECUTE IMMEDIATE or in an untaken branch is not measured yet (evidence/plsql.md says so). PID-054 and 055 are "ok" but "not measured yet". The ignored Oracle test covers all of these; run it before the merge.

**T0908, f393de8e7**
1. **Refusal without a test at its place.** CobolDatabase.java, `executeBlock`, `givenOverDriver`: Java refuses a block that *gives* an element of 32767 bytes. The tests only call the helper and compare the wrapped text. PLB-071 cites `an_element_of_a_host_table_sized_to_it_t0569`, but its 32767 "java" cases have `gives = 0` and are refused before the block. Missing case: `:ELEM(2) := RPAD('c', 32767, 'd')`, by element, database in AL32UTF8.
2. **The same message can be false.** It says "what the block did is taken back". With `INSERT …; COMMIT; :ELEM(2) := RPAD('c', 32767, 'd');` the INSERT stays. Say "since its last COMMIT", also in PLB-071 and design/plsql-binds.md.
- Right: `given_bytes`/`givenBytes` and `table_size`/`tableBytes` have the same rules and numbers. The LONG limit is 32768 in every set. The third hexadecimal table is consistent both ways.

**T0937, 58f190ae9**
1. **The second try hides the program's own error (run).** to_database.rs, `executed_block`: `if !not_compiled(&again) { done = again }` also takes a *refusal* of the second try.
   - Program: NLS_LANG US7ASCII at AL32UTF8, S a STRING table with 3000 bytes in S(1), `BEGIN :N := LENGTH(:S(1)) + NO_SUCH; END;`.
   - First try: ORA-06550. Second try: `short_char` refuses. The program ends with "goes as a CHAR … set NLS_LANG" instead of getting SQLCODE -6550.
   - This contradicts PLB-075. Test case "wrong" misses it, because there the block only *gives* S(1).
   - Correction: try again only where an `or_char` table is passed whole, as Java does (`passedWhole`). If the second try is refused, the first error should not be lost.
2. **False message in Java.** CobolDatabase.java:3023-3029: any ORA-06550 in a block that passes such a table whole is blamed on the parameter type.
   - Program: `P(:S)` with a correct TABLE OF VARCHAR2 parameter, then `K := NO_SUCH;`. Java stops with "the parameter needs a table of VARCHAR2"; run gives -6550.
   - `lines().findFirst()` shows only "ORA-06550: line 1, column 7:", so the real PLS text is lost. Show the whole message, and refuse only for PLS-00306.
3. **Red test with the JA16SJIS database.** apps/cobaltite-cli/tests/oracle.rs, `host_tables_of_string_varchar_and_charz_in_a_block_6_11`: with NLS_LANG also JA16SJIS, Java takes the RAW route and refuses every whole table before the block ("other than by its elements", `wrapped`).
   - Case `varchar2` expects 3000. Cases `char` and `varying-char` expect the "which run tries with a table of CHAR" text. All three fail.
   - PLB-073, PLB-074 and the guide rows "TABLE OF VARCHAR2: runs" and "uses it in Java: runs" need this exception, in en, zh and ja.

**Your questions**
- **Can the block run twice?** Not in the normal case. An ORA-06550 from a nested EXECUTE IMMEDIATE carries ORA-06512, in Oracle and in our interpreter, and is not tried again.
  - Doubt: ODPI-C cuts error texts at 3072 bytes (`DPI_MAX_ERROR_SIZE`), and ORA-06512 comes last. A nested text with about 20 long errors could lose it, and the block, with any COMMIT in it, would then run twice. Restricting the second try as in point 1 makes this much rarer; also treat a text of about 3072 bytes as "ran".
- **Padding:** right. STRING and VARCHAR come back unpadded; after a second try they are padded as before. The guide tells old and new.
- **CHARF:** still a CHAR of its bytes. New: over 8001 bytes in another set it is refused before the block. 8002 to 32766 is not measured, and the docs say so.
- **Rust and Java:** same mapping of Table 6-1; they differ in points 2 and 3.
- **For your decision:** run accepts a STRING table for a TABLE OF CHAR parameter without a word, though Table 6-1 makes it VARCHAR2 and Oracle gives ORA-06550. A warning would be more honest.

**Proposed line for cases.md:** "A second try after an error: what if the second one is *refused*, or fails for another reason? The program must still get the first error; and how is it known that nothing of the first ran (cut messages)?"

- 2026-12-29 11:53 Review 4 corrected by the PM's decision: 43121110d. No second try; ORA-06550 of the database in run and Java; Java refuses a table as a whole only with NLS_LANG and the database in JA16SJIS (PLB-073, 074, guide en/zh/ja, test). Guide: a parameter TABLE OF CHAR ran, now ORA-06550; make it VARCHAR2 or the host table CHARF. Not compiled.

## Review 2 (PASS)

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
