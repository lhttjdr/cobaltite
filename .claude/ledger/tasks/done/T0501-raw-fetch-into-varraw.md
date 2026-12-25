---
id: T0501
title: "RAW column fetched into VAR RAW/VARRAW host variable gives hex text, not bytes (real database)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 5
actual_min: 37
progress: 100
state: merged
worktree: ../koopa-rs-t0501-raw-fetch-varraw
branch: t0501-raw-fetch-varraw
commits: 4dbbc1ad6
updated: 2026-12-25 13:34
depends: T0445
claims: crates/cobaltite-description sql/oracle.rs RAW column definition, Java JDBC RAW path, tests, docs
---

## Brief

Wrong data: with a real database, fetching a RAW column into a VAR RAW / VARRAW host variable gives the hex characters, not the bytes; sql/oracle.rs defines every RAW column as VARCHAR2(4000). Define/bind RAW as RAW per the Pro*COBOL guide (datatype tables) and ODPI-C; make Java JDBC equal. Change apps/cobaltite-cli/tests/oracle/varmf.cbl to check the RAW value directly instead of RAWTOHEX. See tasks/T0445-procobol-varchar-length-byte-order.md Result.
Standard checklist: Java does what run does or refuses before running; refusals tested at their place; docs en/zh/ja; compile before committing; Oracle tests via tools/oracle-test.sh (task slot).

## Time

- 2026-12-25 12:57 → 13:34 procobol-engineer (37 min)

## Log

- 2026-12-25 pm: created from T0445 Result (open points).
- 2026-12-25 13:04 procobol-engineer: started. Finding: a RAW column must be defined as RAW only for columns which a FETCH/SELECT puts into a RAW/VARRAW/LONG (VAR)RAW host variable (a character host variable needs the hex, Table 4-9 note 3, 10.2 4-31). JDBC cannot redefine after the ResultSet (ORA-17028), so per-column at OPEN like `Cursor::nationals`: new `Cursor::raws` (IR cursor_locators, one small hunk outside T0500's ANSI path), `Database::open`/`nationals` get `raws`, conflict FETCHes refused as for nationals; Java mirrors. Size S is wrong: new estimate 4-5 h remaining.

- 2026-12-25 13:25 procobol-engineer: code done (Rust: Cursor::raws in IR/runtime, Database::open/nationals take raws, oracle.rs keeps RAW/LONG RAW for raw hosts and gives Value::Bytes, VAR RAW binds as BindKind::Raw, refusals raw-fetch-mixed/raw-variable-mixed/raw-variable-later/raw-descriptor-mixed; Java mirror in CobolSql/CobolDatabase). check --workspace --tests 0 warnings (with and without oracle feature); description/ir/runtime ok, interp sql 161/161, java sql 189/189, java unspecified 2/2. varmf.cbl now checks SELECT INTO/cursor/cursor variable/LONG VARRAW bytes and DUMP type 23. Docs en/zh/ja: using/input/sql.md, databases.md, translation/java.md, compatibility README (note 17 bullet, Java row). Oracle run pending (first two attempts: script not executable, then without COBALTITE_ORACLE_KEEP=1 port clash).

- 2026-12-25 13:33 procobol-engineer: Oracle (tools/oracle-test.sh, task slot, COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start): first full run 16/18 (varmf: a VAR LONG VARRAW group takes no Value::Bytes, "needs a text", with answers too); varmf switched to a PIC X(10) LONG VARRAW host, rerun: description lib 52/52 (new raw_columns_into_raw_host_variables_are_bytes_table_4_9 ok), oracle 18/18 (incl. refused_with_the_database with the 4 new raw-* programs in run/compiled/Java, varmf run/compiled/answers/Java), oracle_sjis 8/8; manual_pages 3/3. Committed 4dbbc1ad6.

- 2026-12-25 14:09 merge agent: merged in batch 260 (merge-20261225i, with T0455 5b9352de1, T0501 4dbbc1ad6, T0500 3a66fa704; merge fix 3721bd05d for the raws parameter in T0455's InSet test database); full-merge4 green (259 binaries 3503/0, golden 3/3, NIST Java/compiled unchanged, oracle 106, mq 21); main dc4fe1c8c pushed.

## Result

Commit 4dbbc1ad6 on t0501-raw-fetch-varraw.

- Done: with a database, host variables of EXEC SQL VAR RAW/VARRAW/LONG RAW/LONG VARRAW get a RAW or LONG RAW column as its bytes (SELECT INTO, cursor FETCH, cursor variable first FETCH) and are bound as RAW (DUMP type 23), per Pro*COBOL Programmer's Guide 10.2 Table 4-9 on 4-31 (note 3 = hex only for character types) and 23 4.1.2.15/4.1.2.22. Design like PIC N: `Cursor::raws` (IR) → `Database::open(.., raws)`, `Database::nationals(.., raws)` for cursor variables; oracle.rs `column_define` keeps RAW/LONG RAW, `cell` gives `Value::Bytes`; Java: forRows skips the define, row() getBytes, Logged logs raws as Rust. Character host variables still get hex as before.
- Refusals (each tested at its place, run/compiled/Java, tests/oracle-refused): raw-fetch-mixed (cursor column into VARRAW by one FETCH, PIC X by another), raw-variable-mixed and raw-variable-later (cursor variable, both directions), raw-descriptor-mixed (ANSI descriptor FETCH from such a cursor; the SQLDA shares the same condition, no separate program).
- Tests: check --workspace --tests 0 warnings (with and without feature oracle); description/ir/runtime ok; interp --test sql 161/161; java --test sql 189/189, --test unspecified 2/2; Oracle: description lib 52/52, oracle 18/18, oracle_sjis 8/8; rules manual_pages 3/3.
- Docs en/zh/ja: using/input/sql.md (new paragraph under EXEC SQL VAR), using/input/databases.md (send as RAW, replaces the old "hex characters" claim), translation/java.md, dialects/compatibility/README.md (note 17 bullet, Java row). No evidence/README change (no web search; local manuals only).
- Open (pre-existing, same with the answers): a VAR VARRAW/LONG VARRAW group (length item + data) takes no bytes ("needs a text"); a RAW of another length than a fixed VAR RAW item, or longer than VARRAW data, is refused (what Oracle does not looked into). Cross-program cursors (OPEN in one program, FETCH in another) use the FETCH program's Cursor::raws, as nationals do. RETURNING of a RAW into VARRAW still goes as text (Returning has no Raw kind).

## Notes for others
- 2026-12-25 12:56 pm: dispatched (deps merged in batch 257, main d2e1916dd).
- 2026-12-25 13:25 procobol-engineer: touched crates/cobaltite-ir/src/sql.rs only in cursor_locators (3 lines, Cursor::raws) and the Cursor literal of declared cursors (1 line); not the ANSI dynamic path of T0500. Also Database::open/nationals got a 7th/3rd parameter `raws` (all callers updated, incl. apps/cobaltite-cli/src/schema.rs).
- 2026-12-25 13:36 pm: 4dbbc1ad6 verified; review dispatched. Follow-ups T0516 (RETURNING RAW hex), T0517 (VARRAW group bytes), T0518 (RAW length mismatch).
- 2026-12-25 13:36 pm: reviewer a24b6294e819b0168; author af8bf45222a65210a.
- 2026-12-25 13:40 pm: review PASS (a24b6294e819b0168) on 4dbbc1ad6. ready-to-merge (batch 260). Doubts: stale comment oracle.rs ~510 and PL/SQL block IN OUT VAR RAW untested -> T0516; ANSI descriptor TYPE 23/15 fetch likely hex -> T0519.
- 2026-12-25 14:09 pm: merged in batch 260 (main dc4fe1c8c), closed.
