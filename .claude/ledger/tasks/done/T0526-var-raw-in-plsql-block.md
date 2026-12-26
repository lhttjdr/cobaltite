---
id: T0526
title: "VAR RAW host variable in a PL/SQL block is refused (valid code)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 2
actual_min: 27
progress: 100
state: merged
worktree: ../koopa-rs-t0526-plsql-binds
branch: t0526-plsql-binds
depends: T0533 T0535 T0541
claims: description sql/to_database.rs block binds (~277), Java CobolSql (~6841)
started: 2026-12-26 11:16
updated: 2026-12-26 16:12
commits: e91c17a99
---

## Brief

Valid code refused: any EXEC SQL VAR ... IS RAW/VARRAW host variable used in a PL/SQL block is refused (now tested by tests/oracle-refused/raw-block). Support IN and IN OUT as a RAW bind with the item's size (Pro*COBOL 10.2 Table 4-9, 4.1.2.15/4.1.2.22; the PL/SQL chapter on host variables in blocks); measure on Oracle Free what comes back for a shorter/longer value and register a point where no page settles it.

Source: tasks/T0519-ansi-descriptor-raw-fetch.md and T0516-returning-raw-varraw.md (Result, Open). Done: code checklist of the ledger README (refusals at their place, Java same or refused before running, docs en/zh/ja, compatibility table, Oracle Free on the task slot).

## Time

- 2026-12-26 10:59 → 2026-12-26 11:09 procobol-engineer (11 min)

- 2026-12-26 11:10 → 2026-12-26 11:15 reviewer (2 min of a review of four tasks)
- 2026-12-26 11:16 → 2026-12-26 11:28 procobol-engineer (13 min)

- 2026-12-26 11:40 → 2026-12-26 11:43 reviewer (1 min of a re-review of five tasks)

## Log

- 2026-12-25 pm: created from the T0516/T0517/T0519 report.
- 2026-12-26 10:59 procobol-engineer: start; reading T0516, T0519, T0533, T0541 and the block binds
- 2026-12-26 11:09 procobol-engineer: written: RAW binds of blocks and CALL in run, compiled and Java, size 32767; host tables of RAW stay refused; CALL gave hexadecimal characters into a RAW host variable, fixed; tests, docs en/zh/ja, compatibility table; T0526.patch; nothing compiled
- 2026-12-26 11:16 procobol-engineer: review fixes started
- 2026-12-26 11:28 procobol-engineer: review fixes 1 to 3 written, not compiled: T0526-review.patch
- 2026-12-26 16:12 procobol-engineer: EC2 round done, all related tests green (Oracle AL32UTF8 and JA16SJIS too), committed e91c17a99; behaviour changes since the review in Result, to be reviewed again

## Result

Written, not compiled, uncommitted: `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/T0526.patch` (on T0569.patch).

- RAW, LONG RAW, VARRAW and LONG VARRAW host variables go into blocks (static, dynamic, repeated) and CALL as a RAW, IN, OUT and IN OUT, and get bytes back (`Back::value`; Java `valueOf`, local `RAW(32767)` in `wrapped`). Bind size 32767, not the item's size as the brief has it: a longer value then comes back whole and is refused, where a bind of the item's size gives ORA-06502 or a silent cut. The PL/SQL interpreter has the same size.
- Wrong result fixed on the way: CALL (also INTO) with a RAW host variable was never refused and gave hexadecimal characters.
- After the block, before any host variable gets a value: too long (existing refusal of a cut, no point), USQ070, USQ078, USQ096. No new point: registry still 383, inventory 637.
- A RAW which the block only reads gets nothing (`raw_kept`); else a short VARRAW IN would be USQ078.
- Still refused before the block: host tables of RAW (Table 6-1 on 6-11 allows them; needs a task). Java alone refuses more than 32767 bytes, "not yet".

What only Oracle can tell:
| Answer | Then |
| --- | --- |
| `a_raw_in_a_block_or_call_t0526` and `rawblock` pass at both databases | done |
| `a_raw_bind_of_a_block_t0526` prints ORA-06502, a cut or the whole for RAW(4) := 5 bytes (needs --nocapture) | record it in docs/evidence/sql.md; no code follows |
| run: an error for the NULL or 32767-byte case of that probe | bind by the value's size for IN only, 32767 for what `given_values` tells |
| Java: an error or a cut for 32767 bytes IN | lower the limit in `sendable` to what the driver takes, and the texts of the docs |
| Java CALL: ORA-17xxx for a RAW IN OUT | refuse RAW in CALL in Java, "not yet" |
| run with 32768 bytes IN (printed) | pin it in the test |

EC2 (needs EC2):
1. `ec2.sh t0526-plsql-binds 'cargo check --locked --workspace --tests'`
2. `ec2.sh t0526-plsql-binds 'cargo test --locked --no-fail-fast -p cobaltite-java --test sql'`, the same with `-p cobaltite-interp --test sql`, `-p cobaltite-plsql`, `-p cobaltite-description --lib`, `-p cobaltite-rules --test manual_pages`
3. `ec2.sh t0526-plsql-binds 'export COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start; tools/oracle-test.sh t0526'`
4. The whole `tools/oracle-test.sh` once, for T0626, T0569 and T0526 (rawblock and tests/oracle-refused run only there)
After the review (not compiled), in `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/T0526-review.patch` (on T0526.patch; the fixes of all four tasks):
1. A VARRAW IN of length 0 is kept in Java as in run (`raw_kept`, `rawKept`: no bytes and NULL are the same). In rawblock.cbl.
2. The rest of a short VARRAW which is only an IN argument stays, also for procedures of the user:
   - All functions of UTL_RAW are in both lists.
   - For another procedure the database is asked before the block: DBMS_SQL.PARSE compiles the block, without executing it, with HEXTORAW('00') in place of the variable; only IN takes an expression (`raw_reads`, `compiled_only`; Java `rawReads`). Only where the length field is less than the data.
   - Not asked, so still USQ078 after the block: a block with a host table or a cursor variable, the interpreter. IN OUT and OUT are USQ078 by right.
   - Java refuses an IN argument of CALL after the call, as before for every kind (`calledBack`).
3. No point. The probe reads `:1` back in the block with 4 and 32767 bytes (RAW) and 4 and 8191 characters (text); the gap is in sql.md and evidence/sql.md (en/zh/ja). This replaces the row "record it; no code follows" above.

What only Oracle can tell:
| Answer | Then |
| --- | --- |
| the probe prints ORA-06502, a cut, or 5 bytes read back with the size of the item | T0659 decides the size |
| `a_raw_in_a_block_or_call_t0526`: an argument R is USQ078 | PARSE failed: run the text of `compiled_only` by hand; the case then stays refused after the block |
| rawblock: SQLCODE -1405 with length 0 | `raw_kept` sees another value than "" or NULL |

EC2: as above; the unit tests are `-p cobaltite-description --lib guid_` and `-p cobaltite-java --test sql binds_a_block`.
### EC2 round of batch 281 (2026-12-26)

Changed since the review, patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/plsql-281/EC2-round.patch` (tree 6208c7a4 to the commit). In `crates/cobaltite-java/src/CobolDatabase.java`:
- No code of its own changed; `a_raw_bind_of_a_block_t0526` now asserts the answers of the probe (RAW(4) given 5 bytes is ORA-06502), rawblock.out corrected (block 5 does not set HX).

Tests on EC2: `cargo check --locked --workspace --tests` clean; Oracle suite at AL32UTF8 and JA16SJIS 93/93, 13/13, 53/53, 8/8; without a database java 5/5 and 294/294, description 73/73, plsql 18/18, interp 263, 66, 12, manual_pages 3/3, compile 1/1. Not run: golden, NIST, workspace.

## Notes for others
- 2026-12-25 17:17 pm: now depends on T0533/T0535 (same block-bind code in to_database.rs).
- 2026-12-25 19:43 pm: now also waits for T0541 (RAW/VARRAW binds, Java CobolSql overlap).
- 2026-12-26 10:34 pm: dispatched from main 70a5b4c28 in t0526-plsql-binds, code first without the box (batch 281).
- 2026-12-26 11:10 pm: written; sent to review.

## Review

- 2026-12-26 11:15 reviewer (read-only, not compiled): **MUST-FIX**.
1. Java, wrong result: an empty VARRAW which a block only reads. `MOVE 0 TO RG-LEN. EXEC SQL EXECUTE BEGIN INSERT INTO T VALUES (:RG); END; END-EXEC.` The bind is "" (CobolSql.java, column of Raw), the local RAW is NULL, `:o1` gives null; `rawKept` (CobolSql.java:8517) compares "" with null, so the host variable "gets NULL": SQLCODE -1405 after the row went in, or -1 in its indicator without a word. run gets "" back and keeps it. Treat "" and null as equal there (and in `raw_kept`), and add the case to rawblock. `an_empty_varraw_group_bound_in_a_block_4_8_6_8` does not see it, as it has answers only.
2. Valid code refused, and the docs say otherwise: a VARRAW IN of a procedure, `MOVE 2 TO RG-LEN. ... BEGIN P(:RG); END;` with VARRAW(4). `given_values` is true for each argument of a procedure, so the two bytes which come back unchanged are USQ078: compiled and Java refuse after P ran, run marks the rest as not known. The same for functions which are not in READ_ONLY: UTL_RAW.REVERSE, COMPARE, BIT_AND, CAST_TO_NUMBER. docs/using/input/sql.md:221 (zh, ja) says "A host variable which the block only reads gets nothing". Add those functions to both lists; for procedures say it in the docs and pin it by a test, or make it a task.
3. The size 32767 changes what a block does, and nothing says so. `:RW := HEXTORAW('3132333435'); :N := UTL_RAW.LENGTH(:RW); :RW := HEXTORAW('31323334');` with RAW(4) runs here with N = 5 and no refusal, as only the last value is looked at. With a bind of 4 bytes it may be ORA-06502 (and go to an EXCEPTION handler) or N = 4. No page settles it: 26, 6.1.3.2 speaks of a truncated string assigned to a host variable, not of what the block reads back. So "no code follows" in the Result is not right. Let `a_raw_bind_of_a_block_t0526` read :1 back in the same block with RAW(4), write the gap into sql.md and evidence/sql.md, and let the PM decide on a point; texts bound with 8191 characters or more (T0551, T0571) have the same gap.
4. Minor: no entry in docs/evidence/sql.md for the bind size of a RAW.
Checked: USQ070, USQ078 and USQ096 come before any host variable gets a value, with several OUT binds too; odd digits are an internal error; NULL with and without indicator; CALL ... INTO; places of `raw_kept` with INTO; 32768 bytes IN is noted for pinning.
- 2026-12-26 11:16 pm: review: T0626, T0569 PASS; T0653, T0526 MUST-FIX; sent back together. Bind size 32767 or the item's: probe now, decided in T0659.
- 2026-12-26 11:39 pm: written (fixes, T0656); sent to re-review.

- 2026-12-26 11:43 reviewer, re-review of T0526-review.patch (read, not compiled): **PASS**; the question to the database rests on the Oracle run.
1. Empty VARRAW: "" and NULL are equal in `raw_kept` and `rawKept`, case in rawblock.
2. The question (`compiled_only`): the text is always DECLARE/BEGIN ... END, so PARSE never runs DDL; nothing is executed or committed; the program gets SQLCODE, SQLERRD and the ROWID from the real statement after it. The database may recompile an invalid object which the block names, as the block itself would. Any failure (no privilege, a block with errors, more than 32767 bytes) counts as "gets a value": USQ078 after the block, as before. Asked only for a VARRAW with a length field below its data which is an argument of a call that is not in READ_ONLY, once for each; never for other blocks. A SQL log shows the extra statement.
3. With the interpreter of PL/SQL the question is refused inside (it has no DBMS_SQL.PARSE), so USQ078; the docs say so.
4. Bind size: gap in sql.md and evidence/sql.md (en, zh, ja), probe reads :1 back, T0659 named.
- 2026-12-26 11:44 pm: re-review PASS; ready for the EC2 round (batch 281).
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 16:12 pm: committed e91c17a99, green on EC2; the late Java changes are reviewed again while the full test runs.
- 2026-12-26 16:15 pm: re-review of e91c17a99: nothing against this task; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
