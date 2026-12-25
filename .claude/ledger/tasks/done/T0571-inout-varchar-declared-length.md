---
id: T0571
title: "Bind a PIC X (PICX=VARCHAR2) of a PL/SQL block or CALL by its declared length (Pro*COBOL 10.2 4-8, 4-23); a VARCHAR stays sized by its length field (4-21, 6-2, 6-8)"
owner: procobol-engineer
priority: high
size: M
estimate_h: 0.7
actual_min: 48
progress: 100
state: merged
worktree: ../koopa-rs-t0623-java-clob-1489
branch: t0623-java-clob-1489
depends: T0551
claims: database::Bind (declared length) and every builder: crates/cobaltite-interp, crates/cobaltite-plsql-base, crates/cobaltite-description/src/sql (oracle.rs, interpreted.rs), Java Jdbc/CobolDatabase
---

## Brief

From the T0551 review doubt 1 (tasks/T0551-size-text-bind-to-value.md, reviewer line 20:36 and author Log). Pro*COBOL binds a VARCHAR by its declared length (Programmer's Guide 10.2 p. 4-21); T0551 sizes each text bind by its current value, so an IN OUT bind in a PL/SQL block whose current value is over 8191 characters and that the block lengthens is too small. Add the declared length to database::Bind and size IN OUT/OUT binds by max(declared, value). Oracle test with COBALTITE_ORACLE_KEEP=1 in the task slot; Java equal to run; docs en/zh/ja (USQ056 paragraph). Coordinate with T0569/T0570 (same files): do T0571 first.

## Time
- 2026-12-26 03:38 → 2026-12-26 03:42 procobol-engineer (4 min)
- 2026-12-26 03:46 → 2026-12-26 03:52 procobol-engineer (6 min)
- 2026-12-26 04:19 → 2026-12-26 04:57 procobol-engineer (38 min, with T0623)

## Log

- 2026-12-25 pm: created from the T0551 review.
- 2026-12-26 03:27 procobol-engineer: not started (box stopped), only read. Plan: declared size in bytes on database::Bind, set in to_database.rs for BindKind::Text from the host item (Java Bind.size exists); in blocks and CALL only, size by max(value, min(declared, 32767 bytes)), the same in sizes()/cut_given/failed_block (USQ056) and Java sizes/textType/cutGiven; SQL stays by value. Check `:1 := SYSDATE` with a declared 32767 bind (PLS-00382). PIC N out of scope; T0569 and T0570 untouched.
- 2026-12-26 03:42 procobol-engineer: the brief's reason does not hold. p. 4-21 (10.2) does not say that a VARCHAR is bound by its declared length: Pro*COBOL "reads the value of the length field and uses that many characters". For a block the program "must initialize the length field" to "the declared (maximum) length" (6-2, 6-8), so sizing by value is right for a VARCHAR. The declared length counts for a PIC X with PICX=VARCHAR2 (VARCHAR2 on output, 4-8), whose trailing blanks do not go in (4-23).
- 2026-12-26 03:42 procobol-engineer: code written on that basis, in run and Java: Bind.declared / Bind.size, given_chars / givenChars, blocks and CALL only, at most 32767 bytes; also the host variable of CALL ... INTO. VARCHAR stays by its length field, PIC N and the interpreter unchanged. Tests and docs en/zh/ja written. Nothing compiled or run. Progress 60%: code, tests and docs written, no test run.
- 2026-12-26 03:42 procobol-engineer: one line outside the claims: apps/cobaltite-cli/src/schema.rs:68 (the new field of Bind).
- 2026-12-26 03:52 procobol-engineer: both review items done, plus the doubts. Docs en/zh/ja: the three outcomes of a VARCHAR whose length field is not the declared length (only what happens now, T0634), the exception CALL ... INTO, EXEC SQL VAR VARCHAR2 and STRING, the maxima 32766 and 32764, page 6-1. Tests: refusal of -1 and 21 for a block and CALL in cases.rs (interpreter and Java, VARCHAR and VAR VARCHAR, two levels) and with the database (run and Java, two levels, the procedure not called); CALL ... INTO a VARCHAR with length field 1; VAR VARCHAR2 and STRING, also X'82A0' at JA16SJIS. Comment of T0551 corrected. No code changed but comments. cases.rs is now touched too (crates/cobaltite-interp, in the claims). Nothing compiled or run. Progress 65%: all written, no test run.
- 2026-12-26 04:45 procobol-engineer: for the pm: cargo check 0 warnings, description/java/interp/manual_pages green. Left: the Oracle run (task slot, both tasks) is still going; failing so far a_text_bind_of_a_block_has_the_declared_length_t0571 (run right at the default level, so Java or measured) and the_declared_size_of_a_text_bind_t0623. If T0571 needs more than 15 min, T0623 is committed alone.
- 2026-12-26 04:42 procobol-engineer: measured: CALL ... INTO gives at most 4000 bytes, ORA-06502 for 4001 whatever the bind and the host variable (run, Java and sqlplus; MAX_STRING_SIZE=STANDARD). So the exception for CALL ... INTO (review item 2) had no effect: its code is removed (to_database.rs `returned`, Java `returnedBind`), docs and tests say 4000 and 4001 instead, for PIC X and a VARCHAR with length field 1. With MAX_STRING_SIZE=EXTENDED not measured. The other cases of the new tests were right in the first run.
- 2026-12-26 04:57 procobol-engineer: committed as 8abb6a23a, one commit for both tasks, as T0623 alone was never tested. Progress 95%: review of what changed and the batch are left.

## Result

Commit 8abb6a23a (T0623 and T0571) in t0623-java-clob-1489. cargo check 0 warnings; cobaltite-java --test sql 253, cobaltite-description 64, cobaltite-rules 80 + manual_pages 3; interp --test sql 224, cases.rs unchanged since; tools/oracle-test.sh, task slot, both databases: description 81 + 13, oracle 41/41, oracle_sjis 8/8, nothing skipped. A VARCHAR stays by its length field; CALL ... INTO at most 4000 bytes (measured). Not measured: MAX_STRING_SIZE=EXTENDED.

## Notes for others
- 2026-12-26 02:55 pm: dispatched from e6e325617 (T0605) in t0623-java-clob-1489; estimate 0.7 h.
- 2026-12-26 03:27 pm: not started; design in the Log. Goes on after T0623 is committed, same worktree.
- 2026-12-26 03:32 pm: write it code first on top of T0623 in the same worktree; tests in the next round.
- 2026-12-26 03:43 pm: scope changed by the author on the evidence of the guide's pages; the reviewer checks the pages independently. Review of T0623 + T0571 dispatched.

## Review

- 2026-12-26 03:46 rules-reviewer: uncommitted work on top of T0623, by reading only: MUST-FIX (2, docs and tests; no code defect found).
  Scope: the change is right. Read in the PDFs: 10.2 p. 4-21 (input: "reads the value of the length field and uses that many characters"), 6-1/6-2 and 6-8 (output VARCHAR in a block: the program must set the length field to the declared maximum), 4-7/4-8 (VARCHAR2 output up to the declared length), 4-23 (PICX=VARCHAR2 strips trailing blanks on input). 9.2, 19, 23 and 26 (6.1.2, 6.4.3, 4.5.1) say the same. No page says a VARCHAR is bound by its declared length. The rule begins on 6-1: cite it too.
  1. docs/using/input/interpreters.md:286-288 (zh, ja): "With a shorter one the bind above, of at least 8191 characters, holds what the block gives" is false above that bind: a longer value is USQ056 with NLS_LANG in another set (T0506 test) and ORA-06502 in the same set (T0534 test). A length field outside 0 to the declared length is refused before the block (sql.rs host_sent, "the length of V is not from 0 to n"); not in the docs, and tested only for EXECUTE IMMEDIATE (cobaltite-interp cases.rs:405), not for a bind of a block. State the three outcomes with their tests, add the block case.
  2. CALL ... INTO a VARCHAR is sized by its string field (to_database.rs "returned", CobolSql.java returnedBind), the one exception to the VARCHAR rule: the test has only a PIC X there. Add a VARCHAR case with the length field unset or short, and say it in the docs.
  Doubts: tests/oracle.rs:1884 (comment of T0551) still says that a VARCHAR goes by the length of its host variable, 4-21. Texts of EXEC SQL VAR without a length field (VARCHAR2, STRING) are sized by the declared length too: neither in the docs nor tested. "At most 32767 bytes" is 32766 in JA16SJIS and UTF8, 32764 in AL32UTF8. A VARCHAR whose length field is short gets a value longer than the field whole (since before T0571); no page says what Oracle does then: PM, perhaps a point of the policy.
- 2026-12-26 03:46 pm: scope change confirmed by the reviewer; two docs/test fixes sent back; short length field on output -> T0634.
- 2026-12-26 03:50 pm: fixes and new tests seen in the tree; ready for the EC2 round of batch 279.
- 2026-12-26 04:58 pm: 8abb6a23a verified; joins batch 279, short review of the last changes beside the merge test.
- 2026-12-26 04:58 rules-reviewer: commit 8abb6a23a, what changed since the last review, by reading: PASS. Both MUST-FIX done: the outcomes of a length field which is not the declared length are in en/zh/ja with tests (T0506, T0534, a_length_field_out_of_range_before_a_block_t0571 and _6_1); the CALL ... INTO exception is gone from run and Java, no leftover; docs and tests say 4000 bytes and ORA-06502 for 4001, PIC X and VARCHAR. Not blocking: the docs name MAX_STRING_SIZE=STANDARD as what was measured, but do not say that EXTENDED is not measured (there a function could return more than the bind holds). One sentence in en/zh/ja with the next change.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
