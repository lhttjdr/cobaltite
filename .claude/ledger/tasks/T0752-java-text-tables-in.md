---
id: T0752
title: Pro*COBOL Java - a text table that a block only reads can come back from the JDBC driver with other characters (AL32UTF8)
state: running
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.7
actual_min: 30
progress: 75
depends: [T0686]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
claims:
  - crates/cobaltite-java/src/{CobolDatabase,CobolSql}.java, sql.rs, lib.rs, plsql.rs (deleted), tests/sql.rs
  - apps/cobaltite-cli/tests/oracle.rs, oracle_sjis.rs, oracle/, oracle-sjis/
  - docs (en, zh, ja): translation/java.md, evidence/sql.md, unspecified-behaviour.md, using/input/procobol-options.md, dialects/compatibility/README.md
  - reference/README.md, reference/SHA256SUMS
commits: []
updated: 2026-12-26 20:25
---

## Brief

Measured by T0686 at a real Oracle: at AL32UTF8 the driver returns a text table which is only an IN argument with other bytes. U+FFFD is refused; valid characters would be taken without a message, a wrong result. Pass such tables through a local table of the block, as RAW tables go (Result of T0686, "text tables through a local table").

## Time

- 2026-12-26 19:52 → 20:17 procobol-engineer (25 min, T0752, T0737 and T0711 together)
- 2026-12-26 20:20 → 20:25 procobol-engineer (probe of the assumptions on EC2)

## Log

- 2026-12-26 19:51 pm: created from the report of T0686.
- 2026-12-26 20:17 procobol-engineer: code, tests and docs written for T0752, T0737 and T0711, read for compile errors, nothing compiled. Progress 75: the compile, the Oracle runs and what they correct are left. State blocked: needs EC2.
- 2026-12-26 20:25 procobol-engineer: probe at both databases done, table in the Result; 1b, 3, 6 and b2 do not hold as assumed. Rework not begun.

## Result

Code first, uncommitted, nothing compiled or run. One patch for the three tasks, on bb79e92c7: `C:/Users/lhttjdr/.cobaltite/patches/T0752.patch` (30 files).

What Java does now:

- **T0752**: a host table of texts or numbers whose elements a block reads, or which is at more than one place, is a local table of the wrapped block; one which is only read does not come back at all. The driver binds only a table whose only place gets a value, and a table as a whole.
- **T0737**: a CHARF scalar is a `CHAR(n BYTE)` of the block and a host table of CHARF a table of such elements, at both databases; USQ051 as in run.
- **T0711**: the mode of a parameter comes from the declaration in the block, else from DBMS_UTILITY.NAME_RESOLVE and ALL_ARGUMENTS.IN_OUT, else from compiling. The translation note of T0686 about calls which may not run and its module `plsql.rs` are gone, as the difference is.
- The onlyReadTable message ends with "refused after the block ran".

Programs refused now which ran before: none on purpose. A CHARF which a block only reads, with NLS_LANG in another set, is now sized by its value; a value over 32767 bytes there is refused.

Still refused in Java: CALL with a CHARF OUT; a CHARF which a block may give a value with NLS_LANG in another set (at `USQ051=measured` too); a table of CHARF whose elements differ in bytes in the set of the database; CHARF, STRING and CHARZ tables as a whole, STRING and CHARZ tables in any block; a table as a whole of an unknown mode (overloads which do not agree, database links), after the block, if it did not come back as it was.

EC2 (box name `t0686-given-tables`, `--locked --no-fail-fast`):

1. `cargo check --locked --workspace --tests`, 0 warnings.
2. `cargo test -p cobaltite-java`; `-p cobaltite-description --lib`; `-p cobaltite-interp --test sql`; `-p cobaltite-rules` (with `--test manual_pages`).
3. `tools/oracle-test.sh` whole, both databases. Before: 101+13+54+8; now two tests more in oracle.rs, `the_mode_of_a_parameter_by_the_data_dictionary_guid_1f535054` and `host_tables_of_char_which_java_refuses_in_a_block_guid_f737a34f`.
4. Then delete `target/tmp` of the worktree on the box.

To be measured there, the code assumes it:

- a local CHAR(4 BYTE) drops a first byte of JA16SJIS alone at the end as the bind of run does (`block-4182`, `blocktable-charf`); if not, Java needs more work;
- NAME_RESOLVE with context 1 for a top-level procedure, a quoted name, a synonym and a schema (the page says "for 2 part names");
- the driver takes an IN-only table, and a bound table assigned to a local type of another element size;
- ORA-06502 through the local table has a text which `tooSmall` knows; ORA-06513 or other lines may need `<name>.jdbc.out` for hosttab, overload and storedsql;
- whether the driver fails or changes values for a whole table of an unknown mode (`overloaded`, `table-overloaded`);
- what the interpreter says for the `overloaded-*` cases of t0656.

Found, not fixed: `given_values` (Rust and Java) counts `:k.COUNT` as a bind variable of its own, so the checks of USQ051 and USQ056 by index are shifted for the later bind variables of such a block. The new Java path goes by names.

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
