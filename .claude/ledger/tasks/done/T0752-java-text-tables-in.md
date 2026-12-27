---
id: T0752
title: Pro*COBOL Java - a text table that a block only reads can come back from the JDBC driver with other characters (AL32UTF8)
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.7
actual_min: 95
progress: 100
depends: [T0686]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
claims:
  - crates/cobaltite-java/src/{CobolDatabase,CobolSql}.java, sql.rs, lib.rs, plsql.rs (deleted), tests/sql.rs
  - apps/cobaltite-cli/tests/oracle.rs, oracle_sjis.rs, oracle/, oracle-sjis/
  - docs (en, zh, ja): translation/java.md, evidence/sql.md, unspecified-behaviour.md, using/input/procobol-options.md, dialects/compatibility/README.md
  - reference/README.md, reference/SHA256SUMS
commits: [51d8efcdb]
updated: 2026-12-26 20:25
---

## Brief

Measured by T0686 at a real Oracle: at AL32UTF8 the driver returns a text table which is only an IN argument with other bytes. U+FFFD is refused; valid characters would be taken without a message, a wrong result. Pass such tables through a local table of the block, as RAW tables go (Result of T0686, "text tables through a local table").

## Time

- 2026-12-26 19:52 → 20:17 procobol-engineer (25 min, T0752, T0737 and T0711 together)
- 2026-12-26 20:20 → 20:25 procobol-engineer (probe of the assumptions on EC2)
- 2026-12-26 20:27 → 20:42 procobol-engineer (rework of T0752, T0737 and T0711, then T0757)

- 2026-12-27 00:46 → 02:43 procobol-engineer (50 min, share of one session, set by the pm)

## Log

- 2026-12-26 19:51 pm: created from the report of T0686.
- 2026-12-26 20:17 procobol-engineer: code, tests and docs written for T0752, T0737 and T0711, read for compile errors, nothing compiled. Progress 75: the compile, the Oracle runs and what they correct are left. State blocked: needs EC2.
- 2026-12-26 20:25 procobol-engineer: probe at both databases done, table in the Result; 1b, 3, 6 and b2 do not hold as assumed. Rework not begun.
- 2026-12-27 02:42 procobol-engineer: one commit 51d8efcdb for T0752 T0737 T0711 T0757 T0765 T0766 T0769 T0776: only the whole tree was tested, not each task alone. Unit suites 173 binaries, golden full 3/3, NIST samples (run, Java), check 0 warnings (with the feature oracle too). Oracle at both sets: whole suite, then 14 affected tests again after the last fix. after the review: a table read and also a target of INTO as a whole is local; a NULL element after a block with an exception handler is refused in Java (a value too long leaves NULL in a PL/SQL table); hosttab.jdbc.out; expectations of raise, t0526 and t0656 (RAW overloaded: the interpreter says PLS-00306, a gap of it).

- 2026-12-27 02:55 pm: reviewed PASS and joined in branch batch283 (44211597d); Spot took the box 4 minutes into the full test. Waits for the full test of the next round (batch 284).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Patch: `C:/Users/lhttjdr/.cobaltite/patches/T0752.patch` on bb79e92c7, then `T0757.patch`. Probe programs: `C:/Users/lhttjdr/.cobaltite/patches/T0752-probe/`.

Code first, uncommitted, nothing compiled or run. One patch for the three tasks, on bb79e92c7: `C:/Users/lhttjdr/.cobaltite/patches/T0752.patch` (30 files).

What Java does now:

- **T0752**: a host table of texts or numbers whose elements a block reads, or which is at more than one place, is a local table of the wrapped block; one which is only read does not come back at all. The driver binds only a table whose only place gets a value, and a table as a whole.
- **T0737**: a CHARF scalar is a `CHAR(n BYTE)` of the block and a host table of CHARF a table of such elements, at both databases; USQ051 as in run.
- **T0711**: the mode of a parameter comes from the declaration in the block, else from DBMS_UTILITY.NAME_RESOLVE and ALL_ARGUMENTS.IN_OUT, else from compiling. The translation note of T0686 about calls which may not run and its module `plsql.rs` are gone, as the difference is.
- **RETURN**: a block with a RETURN statement of its own is the body of a local procedure of the wrap (`returnsItself`), and the ORA-06512 line of the call is taken out (`withoutCallLine`). Other blocks go as before.
- **Incomplete character at the end of a CHARF which goes in**: only read (IN parameters too): a VARCHAR2 of its bytes, as on main; may be given a value or mode unknown: refused before the block. An element of a CHARF table which goes in: always refused (main refused every CHARF table).
- **Dictionary**: by OWNER, PACKAGE_NAME and OBJECT_NAME; one question per execution for all arguments, only where the block does not tell; no cache, about 0.6 ms each time (0.61 to 0.65 measured for one argument; the question for several was not measured).
- **Whole table of an unknown mode**: refused before the block, with the argument and the way out; the check after the block is gone.
- **Overloads**: `TO_NUMBER('0')` in the place of a number.

Still refused in Java: CALL with a CHARF OUT; a CHARF which a block may give a value with NLS_LANG in another set (at `USQ051=measured` too); a table of CHARF whose elements differ in bytes in the set of the database; CHARF, STRING and CHARZ tables as a whole, STRING and CHARZ tables in any block.

Known difference left: a read-only CHARF with an incomplete last character is a VARCHAR2, so PL/SQL does not compare it blank-padded with another variable or literal, as run does. A formal parameter `IN CHAR` kept the bytes in the probe and could close it.

**Nothing compiled or run since the rework.** Next round, box name `t0686-given-tables`, `--locked --no-fail-fast`:

1. `cargo check --locked --workspace --tests`, 0 warnings.
2. `cargo test -p cobaltite-java`; `-p cobaltite-description --lib`; `-p cobaltite-interp --test sql`; `-p cobaltite-rules`. For T0757 also `-p cobaltite-core`, `-p cobaltite-parser`, `-p cobaltite-semantics`, `-p cobaltite-interp` and golden full (tokens and SQL.kg changed).
3. `tools/oracle-test.sh`, both databases. New in oracle.rs, to be found by name: `the_mode_of_a_parameter_by_the_data_dictionary_guid_1f535054`, `host_tables_of_char_which_java_refuses_in_a_block_guid_f737a34f`, `a_block_which_ends_by_return_gives_its_values_back`, `a_charf_which_ends_with_an_incomplete_character_in_a_block_guid_c6e97cc3`, `an_element_which_is_longer_in_the_set_of_the_database_6_10`, `a_longer_value_at_a_database_in_ja16sjis_usq051`; with T0757 `a_range_of_host_variables_plsql_example_12_28`.
4. Delete `target/tmp` of the worktree on the box.

Not measured, may fail there: hosttab, overload and storedsql may need a `.jdbc.out`; an element of 20000 bytes of JA16SJIS which has 30000 at the database, through the driver; DBMS_OUTPUT.GET_LINES into a host table.

Reference pages added: `reference/oracle/plsql-packages-19/DBMS_UTILITY.html`, `reference/oracle/database-reference-19/ALL_ARGUMENTS.html` (main checkout; the S3 backup needs a sync).
- 2026-12-26 20:17 pm: written, not compiled; review of the patch started; tests in the next EC2 round (batch 283).
- 2026-12-26 20:19 pm: the user wants the risk settled first: the assumptions of Result are measured now at the real Oracle, both character sets, slot task.

### Assumptions measured at the real Oracle (2026-12-26, before any rework)

Oracle Database Free 23.26.4, ojdbc11 23.26.4.0.0, slot `task`; run is the binary of T0686 (ODPI-C). Probes in `~/p0752` on the box: `Probe`, `P2`, `P3`, `P4` (Java), `leads.cbl`, `leadu.cbl`, `ov.cbl`. NLS_LANG is that of the database.

| Assumption | AL32UTF8 | JA16SJIS | Shown by |
| --- | --- | --- | --- |
| 1a. A value which the **block gives** and which ends with a first byte alone: a local CHAR(4 BYTE), or an element of a table of it, has the same bytes as the CHAR bind of run | holds: X'41E3' is X'41202020' in both; X'4182' is X'41822020' in both, as X'82' is no first byte there | holds: X'4182' and X'41E3' are X'41202020' in both | `Q := UTL_RAW.CAST_TO_VARCHAR2(HEXTORAW('4182'))`, SELECT INTO, `Q(1) := ...`; run: `:B1 := ...`, `:E(1) := ...` |
| 1b. A value which the **program sends** and which ends with a first byte alone has the same bytes in the block | **does not hold**: X'414243E3' stays in run, is X'41424320' in the local CHAR | **does not hold**: X'41424382' stays in run, is X'41424320' in the local CHAR | `DECLARE Q CHAR(4 BYTE) := <the bytes>`; the other ways tried to fill a CHAR variable or element drop it too; only a formal parameter `IN CHAR` keeps it |
| 2. NAME_RESOLVE, context 1, resolves a top-level procedure and function, a quoted name, a synonym (of a procedure and of a package), a schema; the mode by position and by name; overloads which agree and which do not | holds | holds | `NAME_RESOLVE('"CBL_P0752T"', 1, ...)` and others |
| 2b. (review, d) A quoted name where compiling does not tell | holds: IN; compiling alone is PLS-00306 | holds | `K."Tq"(T IN U, N OUT NUMBER)`, U a type of the package |
| 3. ALL_ARGUMENTS.OBJECT_ID is the object number of NAME_RESOLVE | **does not hold** for DBMS_OUTPUT: 9149 there, 9147 in ALL_ARGUMENTS, so the mode is not found; holds for the user's own | the same | by OWNER, PACKAGE_NAME and OBJECT_NAME instead, GET_LINE is OUT, GET_LINES OUT and IN/OUT, PUT_LINE IN |
| 4. The driver takes a table as IN only, texts and numbers | holds | holds | `BEGIN K.R(:1, :2); END;` without a registration |
| 5. A bound table assigned to a local table of elements of another size, and back | holds | holds | bound with 6 bytes, `Q := :1`, elements VARCHAR2(32000 BYTE) |
| 6. For an IN parameter with the table registered as OUT, the driver fails with NegativeArraySizeException | **does not hold**: NullPointerException in the 3 calls tried, so the message about the mode would not appear (still refused, with the text of the driver) | the same | `getPlsqlIndexTable` after `K.R`, `K.S`, `K.W` |
| 7. A too long value for the local CHAR, or an element of it, is ORA-06502 with a text which `tooSmall` knows | holds: "character string buffer too small"; for the table bound by the driver "host bind array too small" | the same | `Q CHAR(4 BYTE); Q := 'ABCDEF'` |
| 8. The interpreter refuses an overloaded OUT element with the text of t0656 | holds (one case, OUT) | holds | `ov.cbl`, `plsql = "interpreter"` |
| a. RETURN in the block as it is now wrapped | **loses the value**: NULL | the same | `BEGIN BEGIN Q1 := 'NEW'; RETURN; END; :1 := Q1; END;` |
| b1. The block as the body of a local procedure: RETURN (also in a loop, an inner block, a handler), labels, GOTO, own subprograms | holds | holds | `PROCEDURE Z IS BEGIN <block> END; BEGIN Z; :1 := Q1; END;` |
| b2. The same error lines and SQLERRMC | **does not hold as it is**: one more line at the end, `ORA-06512: at line 4`, that of the call of the wrap; the lines before it, and the lines and columns of compile errors, are the same | the same | TO_NUMBER('A'), RAISE_APPLICATION_ERROR, an own procedure which raises. `PRAGMA INLINE` gives the wrong line instead |
| b3. SQLERRM, FORMAT_ERROR_BACKTRACE and FORMAT_CALL_STACK in a handler of the block | the first two are the same; the call stack has one line more | the same | |
| c. P(X IN PLS_INTEGER) and P(X OUT NUMBER) | a NUMBER variable takes the OUT one; `P(0)` compiles by the IN one (the reviewer is right); `P(TO_NUMBER('0'))` is PLS-00363, right | the same | also with BINARY_DOUBLE and VARCHAR2 against NUMBER: right with TO_NUMBER |
| c2. The same for texts and RAW | `'A'` and `TO_CHAR('A')` choose as a VARCHAR2 variable does, against DATE and CLOB; RAW against VARCHAR2 is PLS-00307 for all, the block too | the same | |
| Cost of one question to the dictionary | 0.85 ms by object id, 0.65 ms by names; an empty block takes 0.19 ms | 0.80, 0.61 | 300 calls each, box under load |
| 9. Whether hosttab, overload and storedsql need a `.jdbc.out` | not measured: needs the build | not measured | `in_java_with_the_database` |

Changes to come:

- **1b**: Java refuses before the block a CHARF host variable or element which goes into it and ends with an incomplete character of the set of the database. Without this T0737 gives a wrong value silently. A CHARF which a block only reads goes as a VARCHAR2 on main and keeps the byte, so this refuses programs which run there.
- **a, b**: the block becomes the body of a local procedure of the wrap, and the last ORA-06512 line, that of the call, is taken from the error. Open: for each block, or only for one with a RETURN statement. Only the second leaves FORMAT_CALL_STACK as it is for all others; proposed.
- **3**: ask by OWNER, PACKAGE_NAME and OBJECT_NAME, with a test on DBMS_OUTPUT.
- **6**: falls away, as a whole table of an unknown mode is refused before the block (decision 2).
- **c**: `TO_NUMBER('0')`; texts and RAW stay.

### Review

2026-12-26 20:25 cobaltite-reviewer, by reading the patch only: nothing compiled, nothing run. **RETURN**. Lines of CobolDatabase.java are those of the patched file.

1. **Wrong result without a message: a block with RETURN loses its host tables** (`wrapped`, 4477-4530; `asLocal`, 2426). The block is an inner block of the wrap, and "in an anonymous block, the RETURN statement exits its own block and all enclosing blocks" (PL/SQL Language Reference 19, "RETURN Statement in Anonymous Block"), so the statements after it, `:g1 := Q1`, do not run.
   - `BEGIN P(:E(1)); RETURN; END;`, P with IN OUT, AL32UTF8: on main the driver binds the table and the value comes back; now `told` gives IN OUT, the table is local and its value is lost.
   - `BEGIN :T(2) := :T(1); RETURN; END;`: was refused (ORA-17041), now loses `T(2)`.
   - The scalars (`:o1 := Q1`) have the same defect on main already; the source has no handling of RETURN there and no test has a RETURN at a database.
   - Way out: the block as the body of a local procedure of the wrap, so that RETURN leaves only that; or a refusal before the block. With tests for a scalar, a text table, a number table, RAW and CHARF, and RETURN in an inner block, both databases.
2. **Refusal without a test**: a CHARF element of 32767 bytes outside of JA16SJIS (`tableSizes`, 1360, and 2541 after conversion). `an_element_of_a_host_table_sized_to_it_t0569` has only 32768 for CHARF, which `longElement` refuses first.
3. Not pinned (doubt): the driver's table has `driverElement` bytes, the local one `localElement`, which is larger where NLS_LANG is another set. No test gives an element longer than the first and not than the second.

Read and found right: names of the wrap against those of the block, labels, handlers (nothing comes back after an error, as in run), NULL elements and holes, `:k.COUNT`, a table at several places, line numbers and the prefix of line 1. No compile error seen. Docs: en, zh and ja agree, no task ids of open work, "not yet" with reasons.
- 2026-12-26 20:23 pm: review RETURN; decisions sent (refuse an unknown mode before the block, block as a local procedure because of RETURN, no cache, one query per block).
- 2026-12-26 20:26 pm: measured (table in Result): the assumption on half characters holds for what a block returns, not for what the program sends. Rework decided, code first; tests in the next round.
- 2026-12-26 20:43 pm: review started; tests in the next EC2 round (batch 283).

### Review, second round

2026-12-26 20:46 cobaltite-reviewer, the findings and the rework only, by reading; nothing compiled or run. **PASS**, on condition of the runs listed in Result.

- RETURN: `returnsItself` skips declared and nested subprograms, strings, q-quotes and comments; labels, GOTO, handlers and inner blocks are found and tested. A subprogram with `WHILE x = CASE ... END LOOP` ends too early for it, which can only give the local procedure without need (one line more in FORMAT_CALL_STACK), not lose a value.
- ORA-06512: only the last line, only with the local procedure, and not where it is the only one (an error after the call).
- An incomplete character at the end of a CHARF: refused before the block where a value may come back or it is an element that goes in; tests at both character sets. The VARCHAR2 comparison is T0765.
- The untested refusals (32767 bytes) and the longer element in the set of the database have tests now.
- 2026-12-26 20:47 pm: review PASS; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.

### Review, the delta 33936d570..51d8efcdb (2026-12-27 02:45, by reading): PASS

Nothing compiled or run.
Read and found right: the order of the slots of `NullGiven` against the text of the wrap; a hole is not counted, only an element which exists and is NULL. No silent wrong result found. Not blocking:

1. The refusal of a NULL element after a block with a handler (CobolDatabase.java 4551-4571) is tested for CHARF only (oracle.rs 3638-3642). No test has it for RAW or VARCHAR2, nor the exception for tables of numbers, which docs/translation/java.md states.
2. It also refuses programs which main runs right in Java: a table of RAW (or of texts at JA16SJIS) whose element the block sets to NULL on purpose, in a block with a handler. Documented in java.md; the batch note should say it.
3. `handled` looks for the word EXCEPTION, so `E EXCEPTION;` in DECLARE without a handler is refused too, with a message which speaks of a handler.
4. hosttab.jdbc.out is new, but the list of such programs in docs/translation/java.md 422 (zh, ja 170) lacks hosttab, and rowidget-delete.
