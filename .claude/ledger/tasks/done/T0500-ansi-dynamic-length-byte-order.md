---
id: T0500
title: "ANSI dynamic SQL DATA length field in machine byte order (TYPE 9/15/94/95); SQLADR COMP refusal as USQ053"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 44
started: 2026-12-25 12:57
updated: 2026-12-25 13:42
finished: 2026-12-25 13:32
commits: [3a66fa704]
progress: 100
state: merged
worktree: ../koopa-rs-t0500-ansi-dynamic-length-order
branch: t0500-ansi-dynamic-length-order
depends: T0445
claims: crates/cobaltite-ir/src/sql.rs ansi_typed, cobaltite-interp sql ANSI dynamic, cobaltite-java ansiTyped, tests, docs
---

## Brief

Wrong data: ANSI dynamic SQL DATA from a PIC X with TYPE 9, 15, 94 or 95 still reads the length field high-order byte first; the run.byte-order rule (T0445) does not reach ansi_typed / ansiTyped at run time. Fix per Pro*COBOL 19c F.1.2 (GUID-5EBBE48C), as T0445 did for VAR. Also make the Method 4 CALL "SQLADR" COMP-buffer refusal the registered point USQ053 instead of a plain error. Delete todo item 41 when done. See tasks/T0445-procobol-varchar-length-byte-order.md Result.
Standard checklist: Java does what run does or refuses before running; refusals tested at their place; docs en/zh/ja; compile before committing; Oracle tests via tools/oracle-test.sh (task slot).

## Time
- 2026-12-25 12:57 → 13:32 procobol-engineer (35 min)
- 2026-12-25 13:33 → 13:42 procobol-engineer (9 min)

## Log

- 2026-12-25 pm: created from T0445 Result (open points).
- 2026-12-25 12:57 procobol-engineer: started; read T0445 Result and diff, F.1.2.
- 2026-12-25 13:27 procobol-engineer: F.1.2 read whole (19c PDF, F.1.1-F.1.4). Code: AnsiDescriptor.is_little (runtime, from rules.is_little_endian in ir ansi_descriptor; run.byte-order is required for every program, so no run-time refusal is reachable), ansi_typed/ansiTyped set little_prefix for 9/15/94/95 (all callers on both sides); sqladr_buffer decides USQ053 (registry what widened, Unspecified.java rows patched). Java: a VARCHAR value of length 0 was refused by bytesPart, fixed. Tests: new ansi_dynamic_length_fields_in_the_order_of_the_machine_guid_5ebbe48c, oracle_method_4_length_fields at 3 levels; interp sql 162/162, java sql 190/190, java unspecified 2/2, rules all ok, check 0 warnings. New oracle program ansivarmf.cbl (answers run ok). Docs en/zh/ja, todo 41 deleted. progress 85 (code, tests, docs done; Oracle run and commit left).

- 2026-12-25 13:32 procobol-engineer: Oracle task slot: tools/oracle-test.sh: description 51+13 ok, cli oracle 17/18 (with_the_database_and_with_the_answers and in_java incl. new ansivarmf ok), oracle_sjis 8/8; the one failure is refused_with_the_database: samecharset-table-interpreter compiled is not refused with "the Oracle client gave a text which is not UTF-8" (charset of the PL/SQL interpreter path, unrelated to this change; not checked against main). Evidence wording corrected (guides give no byte order of the length field; only 19c 4.13 for PIC N). Committed 3a66fa704.

- 2026-12-25 13:42 procobol-engineer: refused_with_the_database settled. Run alone on the task slot it passed 1/1 on origin/main 633b12815 (scratch worktree, own target dir) and 1/1 on the branch at 3a66fa704; the whole cli oracle suite on the branch then gave 18/18 (193 s). The failure in the first run (samecharset-table-interpreter, compiled, not refused) did not come back with the same code and container: it was intermittent, not caused by this change, and not a container difference. Why it failed once is still unknown (the program is in the PL/SQL-interpreter charset area, which T0500 does not touch).

- 2026-12-25 14:09 merge agent: merged in batch 260 (merge-20261225i, with T0455 5b9352de1, T0501 4dbbc1ad6, T0500 3a66fa704; merge fix 3721bd05d for the raws parameter in T0455's InSet test database); full-merge4 green (259 binaries 3503/0, golden 3/3, NIST Java/compiled unchanged, oracle 106, mq 21); main dc4fe1c8c pushed.

## Result

Commit 3a66fa704 on t0500-ansi-dynamic-length-order.

- Done: ANSI dynamic SQL DATA of PIC X with TYPE 9/15/94/95 has its length field in machine byte order (AnsiDescriptor.is_little from run.byte-order, which every program needs, so no extra refusal); Rust ansi_typed and Java ansiTyped alike, for DATA/REF DATA, sent/fetched, GET DESCRIPTOR. CALL "SQLADR" COMP-buffer refusal is now point USQ053 (registry what widened; Unspecified.java rows updated). Java: an empty VARCHAR (length 0) was refused by a zero-length reference modification, fixed.
- Tests: interp sql 162/162, java sql 190/190, java unspecified 2/2, rules manual_pages 3/3, unspecified_sql, description/ir ok, check --workspace --tests 0 warnings; oracle-test.sh: new ansivarmf.cbl (--dialect mf, DYNAMIC=ANSI) run/compiled/Java/answers agree with Oracle Free; refused_with_the_database failed once on samecharset-table-interpreter; on reruns it passed, 18/18 on the branch and 1/1 on origin/main (intermittent, see log).
- Docs en/zh/ja: using/input/sql.md, unspecified-behaviour.md, evidence/sql.md, compatibility note; unspecified-inventory.tsv; todo item 41 deleted.
- Open: the cause of the one-time samecharset-table-interpreter failure is unknown; it did not come back.

## Notes for others
- 2026-12-25 12:56 pm: dispatched (deps merged in batch 257, main d2e1916dd).
- 2026-12-25 13:33 pm: 3a66fa704 verified; asked author to settle refused_with_the_database failure (run on origin/main, task slot) before review. Note for review: USQ053 "refused at every level" vs point levels.
- 2026-12-25 13:42 pm: failure not reproduced (1/1 main, 1/1 branch, cli oracle 18/18); review dispatched. One-off samecharset-table-interpreter compiled not refused -> T0520.
- 2026-12-25 13:45 pm: review PASS (ab0f88562152932e6). Nit: stale doc comment interp tests/sql/cases.rs:4154. ready-to-merge; asked merge-tester to add to batch 260 if not started.
- 2026-12-25 14:09 pm: merged in batch 260 (main dc4fe1c8c), closed.
