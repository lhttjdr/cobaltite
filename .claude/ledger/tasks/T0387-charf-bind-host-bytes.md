---
id: T0387
title: "Pro*COBOL run: bind a CHARF PIC X host table/variable in a PL/SQL block as CHAR of the item's bytes (not CHAR(2000)); over-long block values = unspecified point (refuse / measured)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 3.0
actual_min: 17
progress: 55
state: running
worktree: ../koopa-rs-t0387-charf-bind-bytes
branch: t0387-charf-bind-bytes
depends: [T0384 research (merged with this batch or cited from its branch a9ab80704)]
claims: crates/cobaltite-java/src/Unspecified.java (generated; PM 2026-12-24), crates/cobaltite-description/src/sql/oracle.rs, crates/cobaltite-description/src/sql.rs (give_back/fitted), vendor/oracle (byte-sized CHAR bind, no OCI_ATTR_MAXDATA_SIZE for PL/SQL), the unspecified registry entry, oracle and oracle_sjis test programs (not apps/cobaltite-cli/tests/oracle_sjis.rs PROGRAM_COUNT until T0383 merges — coordinate via PM)
---

## Brief

The user decided on 2026-12-24 to bind as the manual says, and to treat over-long values by the existing policy: refuse by default, `measured` allowed.
Evidence: tasks/T0384-run-charf-block-refuse-before.md, Result "Research result":
- type CHAR (96), with the bind length = the host item's bytes (Pro*COBOL 19c 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F);
- table dimension = OCCURS, or ARRAYLEN (6.6.1 GUID-FD098D13);
- measurement program tasks/T0384-afc.c, output T0384-afc.out (Oracle Free 23.26.4).
Do:
1. Bind a CHARF PIC X host table, and a scalar if the same path applies, in a PL/SQL block as SQLT_AFC with value_sz = the element's bytes and maxarr_len = OCCURS, without OCI_ATTR_MAXDATA_SIZE. Today it is CHAR(2000) (sql/oracle.rs:596). The oracle crate's Char(n) counts characters, and ODPI-C sets MAXDATA_SIZE, so patch vendor/oracle minimally and document the patch.
2. blocktable-charf then runs without refusal in run, with short values padded to n. Java must match. Java refuses this case before execute today (CobolDatabase.java:1359); either implement the same binding in Java, with JDBC CHAR of n bytes, or leave Java refusing and list it as "not yet" with the reason. Say which in the Result.
3. A block value longer than n: register an unspecified point.
   - At the default, refuse, and test the message at its place.
   - At `measured`, run as measured on Oracle Free: ORA-06502 when the client and database character sets match; when they differ, the value is cut and the indicator is 0. Give a warning naming the source.
   - Test both levels at the place, per .claude/rules/testing.md.
4. Docs: docs/** is held by T0343 until it merges. Write the docs text (input.md, todo item 45 removal, compatibility.md rows, evidence.md search record from T0384) in the task file under "Docs to apply", or apply it after the PM says T0343 has merged.
5. The ORA-06502 "host bind array too small" seen on JA16SJIS/JA16SJIS for one combined block: reproduce it, explain it, or record it as open in the Result.
Done:
- oracle and oracle_sjis green in all 4 runs on EC2;
- unit tests green;
- 0 new warnings;
- committed.
The box is started by the PM. Write the code first, then report "waiting for box".

## Time

- 2026-12-24 23:12 → 23:29 procobol-engineer (17 min)
- 2026-12-24 23:30 → (open) procobol-engineer

## Log

- 2026-12-24 pm: created from the user's decisions on T0384; dispatched.
- 2026-12-24 23:12 procobol-engineer: started; read T0384 Result, afc.c/out, oracle.rs, to_database.rs, vendor crate, ODPI-C dpiStmt.c (on box, read only).
- 2026-12-24 23:15 procobol-engineer: ODPI-C always sets OCI_ATTR_MAXDATA_SIZE = var->sizeInBytes for CHAR (dpiStmt.c:202, `var->type->sizeInBytes == 0 && !var->isDynamic`). It is not reachable from Rust without patching ODPI-C, so "without MAXDATA" cannot be done through the crate.
- 2026-12-24 23:17 procobol-engineer: measured raw OCI with MAXDATA_SIZE=4 added to T0384-afc.c (tasks/T0387-afcm.c, output T0387-afcm.out): same sizes and outcomes as without the attribute in every single-statement case (4/12/8; ORA-06502 when same, cut + ind 0 when different). Only difference: the combined block "lengths, padding" now also fails on AL32UTF8/AL32UTF8 with "host bind array too small".
- 2026-12-24 23:19 procobol-engineer: item 5 (combined block ORA-06502): narrowed but not explained. Every subset tried passes (T alone, T+C, T+L1..L4 constants, C:='Q';L4:=LENGTH(:C) with T(2):='ZZ', the block without `:L4 := LENGTH(:C)` and the block without `:C := 'Q'`). Only all six statements together fail, on both "same" setups. Recorded as open.
- 2026-12-24 23:20-23:27 procobol-engineer: code written (uncommitted, untested), see Result. Paths beyond the literal claims, same crate or tests: sql/database.rs, sql/interpreted.rs, sql/to_database.rs (claim said sql.rs; the block code lives here), crates/cobaltite-rules/tests/unspecified_sql.rs, apps/cobaltite-cli/tests/oracle.rs (new test), tests/oracle/hosttab.cbl (comment only). Progress 55%: code + tests written; compile, box tests, Unspecified.java regen and docs left; remaining estimate 1.5 h. 23:27 the box stopped (idle) before the first `cargo check`; ec2.md line removed. Waiting for box.

- 2026-12-24 23:31 procobol-engineer: PM relayed user decisions: scalars to CHAR(n) too (USQ048 alike), Unspecified.java regen allowed (claim added), commit only after T0343 merges, interpreter left alone.
- 2026-12-24 23:35 procobol-engineer: scalars: vendor `Statement::bind_char_bytes` + `SqlValue::init_char_bytes_handle`; oracle.rs `bind_one` binds a CHARF scalar of a PL/SQL statement (block or CALL, `is_plsql`) by bytes; `bound` lost its plsql flag. to_database: USQ048 via `usq048_before`/`usq048_after` at the static block, static CALL/block without tables (`executed_call`), dynamic block/CALL and the repeated-rows block.
- 2026-12-24 23:40 procobol-engineer: the before-execution refusal (differing charsets) is narrowed to CHARF binds the block may give a value (`given_values`: followed by `:=`, after INTO or OUT, or an argument of a call that is not a read-only SQL function; unknown counts as given). Without it every block with an input-only PIC X (e.g. oracle/sjiscut `INSERT ... VALUES (:K, :H2)`) would be refused under NLS_LANG ≠ database charset. picn-nvarchar2 (NLS_LANG JA16SJIS at the AL32UTF8 DB, `SELECT ... INTO :OUT`) gets `--precompiler-option PICX=VARCHAR2` so that it keeps testing PIC N, with a comment why.
- 2026-12-24 23:47 procobol-engineer: box (PM 23:41). `cargo check --locked --workspace --tests`: 0 warnings, 0 errors. Unspecified.java regenerated (3 lines USQ048), copied back. cobaltite-java --test unspecified 2/2; rules unspecified_sql 3/3; rules unspecified 18/19, the failure is `docs_list_the_points_of_the_registry` (USQ048 row missing in docs, expected until T0343 merges).
## Result

Status: code written in the worktree, **not compiled, not tested, not committed** (the box stopped at 23:27). Uncommitted files: see `git status` in ../koopa-rs-t0387-charf-bind-bytes (13 files).

What the change does:
- vendor/oracle: `Statement::bind_char_array_bytes(idx, values, size)` binds a CHAR array whose size counts bytes (`sizeIsBytes` of dpiConn_newVar), via `SqlValue::for_char_array_bind_bytes` and a split of `init_handle` into `new_var(oratype, size_in_bytes)`. README.cobaltite.md documents it, including the MAXDATA point and the measurement.
- `TableKind` gets `Charf(u32)` (bytes of the element) beside `Char`. A CHARF PIC X host table (column kind `BindKind::Char(n)`) is `Charf(n)`; other texts that went as CHAR tables (EXEC SQL VAR STRING/CHARZ…) keep `Char` = CHAR(2000) as before. oracle.rs binds `Charf(n)` with `bind_char_array_bytes(.., n)`; maxarr_len = elements passed. The interpreter (`interpreted.rs`) maps both to its CHAR(2000) table, as before.
- Scalars are not changed: in a block a CHARF scalar still goes as VARCHAR2 (T0352 decision, oracle.rs `bound`), so that a longer value comes back whole and `fitted` refuses it at its place, as today. Binding them as CHAR(n) would bring the same USQ048 problem to every block with a PIC X scalar. That is a separate decision for the PM/user.
- USQ048 `unspecified.sql.block-charf-longer` (scope ORACLE, values ["oracle"], measured oracle-free 23.26.4, test `apps/cobaltite-cli/tests/oracle.rs::a_longer_value_for_a_charf_table_in_a_block_usq048`). Places, in `to_database.rs::executed_block` (both block sites, static and dynamic):
  - client charset ≠ database charset (new `Database::charsets_differ`, Oracle: NLS_LANG name or AL32UTF8 vs NLS_CHARACTERSET) and a Charf table is bound: decided **before** execution. Refuse = nothing runs. Measured = runs, cut silently as Oracle does, with the notice.
  - block ends with ORA-06502 and a Charf table is bound: refused at default (Cobaltite cannot tell it from another ORA-06502). Measured = SQLCODE -6502 as Oracle gave it, with the notice.
- Tests written: oracle.rs `a_longer_value_for_a_charf_table_in_a_block_usq048` (4 runs: same/different charset × default/measured, at the place, short value padded too); description oracle.rs `a_charf_table_in_a_block_is_bound_by_its_bytes_guid_f737a34f` (crate-level pin of the measured table: 4 vs 12, padding, compare, longer → ORA-06502 / cut); cobaltite-rules unspecified_sql.rs `a_longer_value_for_a_charf_table_in_a_block_guid_edb24807` (refuse / measured "oracle" / unguaranteed refused) and the counts 27 / ORACLE list. oracle-sjis `blocktable-charf.out` now expects `ELEMENT 1  65 130  32  32` (no refusal; to be confirmed on the box). Comments in hosttab.cbl and blocktable-charf.cbl updated (no SQL changed).
- Java: left refusing a CHARF host table in a block before execution (CobolDatabase.java:1359); "not yet", for the reason the refusal already gives: Oracle maps CHARF only to a PL/SQL table of CHAR (6.6, Table 6-1), but the JDBC driver binds an index-by table so that Oracle takes it for a table of VARCHAR2 too. So the CHAR(n)-by-bytes binding of run cannot be reproduced in JDBC as is. blocktable-charf.java.out is unchanged. (Not re-measured in this task.)

To do on the box before commit:
1. `cargo check --locked --workspace --tests` (0 new warnings).
2. `COBALTITE_WRITE_UNSPECIFIED=1 cargo test -p cobaltite-java --test unspecified` to regenerate `crates/cobaltite-java/src/Unspecified.java` for USQ048 (generated from the registry; path outside the claims, generated only).
3. `cargo test -p cobaltite-rules --test unspecified_sql --test unspecified` — `docs_list_the_points_of_the_registry` will fail until the USQ048 row is in docs/unspecified-behaviour.md (en/zh/ja), which T0343 holds. **Commit is blocked on that** (no red commits).
4. `cargo test -p cobaltite-description --lib` and, under flock, `tools/oracle-test.sh` subset: description `a_charf_table_in_a_block`, cli `--test oracle a_longer_value hosttab calldemo`, `--test oracle_sjis` (blocktable-charf).

### Docs to apply (after T0343 merges; en, then zh/ja)

- docs/unspecified-behaviour.md table of points (exact row the test wants), en/zh/ja:
  `| \`USQ048\` | \`unspecified.sql.block-charf-longer\` | unknown | ORACLE | refuse, measured |`
  and under "Points of EXEC SQL": "USQ048: a block gives an element of a CHARF host table a value longer than the element. The table is bound as the manuals say (CHAR of the element's bytes; Pro*COBOL 19c 4.1.2.2, 6.6). Oracle Database Free 23.26.4 then raises ORA-06502 when NLS_LANG has the database's character set, and otherwise returns the value cut to the element with indicator 0. The guide says it is cut and the indicator gets the length (6.1.3.2), and OCI leaves the PL/SQL size open (GUID-2A4C92CD). Refused by default: after the block for ORA-06502, before it when the character sets differ (the cut cannot be seen). `measured` takes what Oracle does, with a warning."
- docs/input.md, Pro*COBOL host tables in PL/SQL blocks: "A CHARF PIC X host table is bound as a PL/SQL table of CHAR whose elements have the bytes of the host element, and as many elements as the OCCURS (Pro*COBOL Programmer's Guide 19c, 4.1.2.2 GUID-C6E97CC3, 6.6 GUID-F737A34F, 6.6.1 GUID-FD098D13). A shorter value the block gives an element comes back blank-padded to it. A longer one is USQ048 (see unspecified-behaviour.md). A CHARF scalar in a block still goes as VARCHAR2 (T0352). Java refuses a CHARF host table in a block (not yet)." Remove the old sentence that such a table is CHAR(2000).
- docs/todo.md: delete item 45 (how SQLLIB binds a CHARF in a block): the conclusion is above; what stays open is only the PL/SQL-side size, which is USQ048.
- docs/compatibility.md (en/zh/ja), Pro*COBOL version table, row for host tables in PL/SQL blocks: run ✔ for CHARF tables (bound CHAR of the element bytes, short values padded; over-long refused/measured, USQ048); Java ◐ (CHARF table in a block refused, not yet).
- docs/evidence.md, "Pro*COBOL: points of EXEC SQL no manual settles", new entry USQ048: the T0384 Result lists "Evidence (manuals)" and "Searched without result" (copy them), plus: ODPI-C dpiStmt.c sets OCI_ATTR_MAXDATA_SIZE for every CHAR bind; raw-OCI measurement with and without it (ledger T0384-afc.c/.out, T0387-afcm.c/.out), the same sizes; the combined-block ORA-06502 "host bind array too small" open.

### Open
- Item 5: the combined-block ORA-06502 "host bind array too small" (needs all six statements together; see Log 23:19). Not explained.
- The PL/SQL interpreter still models a CHARF table as CHAR(2000) (cobaltite-plsql run.rs:10864, outside the claims); with `plsql = "interpreter"` a block giving a CHARF element a shorter value is still refused after the block by `fitted`. A follow-up task should pass the size through `cobaltite_plsql::TableKind::Char`.
- Scalars: see above (unchanged by design).

## Notes for others
- 2026-12-24 23:29 procobol-engineer: the commit needs one table row in docs/unspecified-behaviour.md (+zh, ja) for the registry test `docs_list_the_points_of_the_registry`; T0343 holds docs/**. PM: either let me add the 3 rows, or merge T0343 first. Also needs a regenerated crates/cobaltite-java/src/Unspecified.java (generated file, outside my claims).
- 2026-12-24 23:31 pm: blocked on box (idle-stopped 23:27). Decisions: regenerate Unspecified.java OK (generated); USQ048 docs row after T0343 merges (then add in the new layout and commit green); scalars as CHAR(n) not in scope (asked the user); PL/SQL interpreter CHAR(2000) model -> follow-up task.
- 2026-12-24 23:35 pm: user decided: scalar PIC X (CHARF) in blocks also bound as CHAR(n) (item bytes), over-long under USQ048 like tables. Box restart after T0389/T0390 code is ready.
