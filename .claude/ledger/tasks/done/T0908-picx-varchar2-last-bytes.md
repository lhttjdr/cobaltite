---
id: T0908
title: Pro*COBOL - PIC X(32767) with PICX=VARCHAR2 gives ORA-06502 for its last bytes
short: 最长字符变量的末尾字节
batch: 296
state: merged
priority: high
owner: procobol-engineer
worktree: ../koopa-rs-six-296
branch: none (staged on the merged SQL tree, base 71a5ff7b3; before: t0907-to-t0665-296-wip)
depends: [T0659, T0906]
claims: []
size: S
estimate_h: 1
actual_min: 25
progress: 100
updated: 2026-12-29
---

## Brief

Open point 1 of T0659 (its Result): PIC X(32767) with PICX=VARCHAR2 and NLS_LANG in the set of the database: the last 3 bytes (AL32UTF8) or the last byte (JA16SJIS) give ORA-06502 in run, compiled programs and Java, where a Pro*COBOL program runs. A bind sized in bytes may correct it. Neighbours: PICX=CHARF, VARCHAR items, RAW, host tables, the national set.

## Cases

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
- 2026-12-29 12:42: in one tree with the others, commits 8858d8b2f, 44afccc21 in t0907-to-t0665-295, on a snapshot of koopa-rs-t0971-check. Not compiled, no test ran: waits for the first SQL tree.
- 2026-12-29 11:42 Code, Java, tests, tables, guide and evidence written; not compiled in Rust (javac without errors, precheck text ok): waits for a machine. Patch ~/.cobaltite/patches/batch295/t0937-t0908/0001-*.patch, on 1deb5a6a5.
- 2026-12-29 16:09 On the merged SQL tree of batch 296 (tree afa47f539 on 71a5ff7b3): staged in ../koopa-rs-six-296 (tree da0a60a3c), not committed, not compiled. Two conflicts settled as the union (calls.rs, unspecified-inventory.tsv). Patch and tests.txt: ~/.cobaltite/patches/batch296/t0907-to-t0665/.

## Result
A text of a block and an element of a host table are bound in bytes: 32765 to 32767 bytes come whole, in run, compiled programs, the interpreter and Java (PLB-011, 012, 070). Java refuses an element of exactly 32767 bytes, as its driver takes 32766; where the block gave it, its changes are undone (PLB-071). The research rows PLB-060 to 065 and 069 of f2db7e0dd become ok with it; 063, 066 to 068 are unchanged.

Affected: a program which got ORA-06502 for such a value gets the value; docs/using/input/interpreters.md, "The interpreter of PL/SQL" (en, zh, ja).

Known limit: a table which goes whole to a routine that gives an element of 32767 bytes ends in Java with the error of the driver.

To run: T0907, "Commands for the Oracle run". Not tested yet: everything in Rust and with a database.

## Notes for others

### Research, 2026-12-29, 2

Rows PLB-060 to 069 (f2db7e0dd); evidence docs/evidence/sql.md#procobol-text-of-32767-bytes. The brief is right: bind by bytes (sizeIsBytes of dpiConn_newVar; vendor/oracle has it for CHAR and RAW). PLB-011 pins ORA-06502 as right and changes; docs/using/input/interpreters.md tells the limit, in three languages. To measure at both databases first.

### Measured, 2026-12-29, procobol-engineer

~/.cobaltite/patches/batch295/t0937-t0908/measured-binds.tsv (code beside it: measure.patch); columns: bytes of a byte bind or 0, set of the database, NLS_LANG, case, result of Oracle Database Free 23.26.4.
- Now, VARCHAR2 sized in characters, OUT of 32765 to 32767 bytes: ORA-06502 at AL32UTF8 with NLS_LANG AL32UTF8; at JA16SJIS with NLS_LANG AL32UTF8 the value comes cut to 32764 without an error of Oracle.
- Sized as 32767 bytes (`sizeIsBytes`): every OUT and IN OUT from 100 to 32767 bytes comes whole, both databases, NLS_LANG AL32UTF8, UTF8, JA16SJIS and US7ASCII; also 10922 katakana at AL32UTF8.
- Still ORA-06502 with it: 10923 katakana at AL32UTF8, which are 32769 bytes there. At JA16SJIS 16383 katakana (32766 bytes) with NLS_LANG AL32UTF8 come cut to 32766 bytes without an error.
- Elements of a table: whole where our own size limit let them through; the limit refuses 32765 and more with AL32UTF8.
- Not measured: a DATE put into a bind of 32767 bytes at AL32UTF8.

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

- 2026-12-29 11:53 Review 4 corrected: 6917640d8. Test `an_element_of_32767_bytes_which_a_block_gives_t0908` (alone and with a second place, COMMIT inside; run and Java); message, PLB-071, design and guide say "since its last COMMIT". Found with it: at the only place of the table in the block the driver bound it with 32766 bytes, and Java would have given another error; such a table is a local one now. Not compiled.
