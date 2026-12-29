---
id: T1095
title: Description answers with rows and an error: case row, sentence in the guide, statements with INTO a table that are let through
short: SQL 应答：带错误的多行应答的补充
state: merged
priority: medium
size: S
estimate_h: 0.5
owner: procobol-engineer
worktree: ../koopa-rs-join-sql-294-pre
branch:
depends: [T0909]
claims: [design/cases/procobol-runtime.tsv, crates/cobaltite-description]
progress: 100
actual_min: 1
updated: 2026-12-29
batch: 296
---

## Brief

Four notes of the review of 09e9ae845 (T0909): PCR-090 has only the accepted case; docs/using/input/sql.md:221 should say it is only for host tables; DELETE ... RETURNING ... INTO :TABLE and CALL with INTO a table are let through without a test though the message says only SELECT INTO and FETCH; FETCH into a descriptor with FOR :n has no test.

## Log

- 2026-12-29 11:00 procobol-engineer: commit 2da77fd2a on no branch, within the time of T1088. Not compiled and not run in Rust (javac of the runtime is without errors, precheck text ok): waits for a machine. Patch `~/.cobaltite/patches/batch294/join-sql/t1088-t1095-on-e75cb6586.patch`.
- 2026-12-29 11:22 procobol-engineer: 2da77fd2a run: check without warnings, interp sql 363 and Java sql 396, 0 failed, with the four tests of PCR-104, whose `yes` is so confirmed.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:00 → 2026-12-29 11:00 procobol-engineer

## Result

PCR-104 has the refused cases; sql.md (en, zh, ja) says which answers can have rows and an error; FETCH into a descriptor with FOR :n is refused, tested in `ansi_arrays`. DELETE ... RETURNING INTO a table and CALL INTO a table are not let through: both are refused before the run (`returning_of_pro_cobol`, `call_into_of_pro_cobol`), so no code changed.

## Notes for others

## Review 1 (PASS)

T1088 (007c8e91f) and T1095 (2da77fd2a) on e75cb6586, by reading. Neither was compiled in Rust and I ran nothing. Build, counts and the Oracle run are needed before the batch.

**T1088: RETURN, small** (/home/demo/Workspaces/koopa-rs-join-sql-294-pre)
1. The guide promises more than the code does. docs/using/input/sql.md (en, zh, ja) says without a condition that a host table for one IN and one OUT "takes the values of the one OUT (PST274)". That holds only where the question compiles. Two valid blocks are still refused, after they were executed:
   - **Autonomous block:** `DECLARE PRAGMA AUTONOMOUS_TRANSACTION; PROCEDURE P(X DBMS_SQL.NUMBER_TABLE, Y OUT DBMS_SQL.NUMBER_TABLE) IS … BEGIN P(:T, :T); COMMIT; END;` with `USING :TAB, :TAB`. `not_reached` (to_database.rs; Java `notReached`) nests the block, but only a "Schema-level (not nested) anonymous PL/SQL block" may be autonomous (PL/SQL Language Reference 19, AUTONOMOUS_TRANSACTION Pragma, PDF page 552). So the question fails, the parameter counts as written, and the program stops with USQ125 after the COMMIT.
   - **A cursor variable in the same block:** it is not asked at all (`table_reads` returns early). design/ says so, the guide does not.
   
   Fix: ask in a way that works for these, or name them in the guide with the remedy (a host table for each place-holder). Either way add a row and an Oracle program for each; neither has one.

Your four questions:
- **Side effects:** I found none in the block itself. Its statements, COMMIT and EXECUTE IMMEDIATE are in the branch which is not taken. Run and Java send copies of the bind values. What the question leaves in the Rust connection (cut text, ROWID, warning) is set again by a real block that succeeds. The cost is one more round trip with all tables per place-holder asked.
- **Privileges:** the same user compiles the same names, so nothing more is needed. This question does not use DBMS_SQL.PARSE, which the one for scalars does.
- **DDL and labels:** DDL can only be in dynamic SQL, which is not executed. A labelled block or GOTO stays valid inside IF. A comment at the end is closed by the line break.
- **When the question fails:** every error counts as "gets a value" (`compiles` is `.is_ok()`, Java catches each `Failed`). The block then runs, and USQ125 stops the program if the values differ. That is on the safe side, and the new message is true ("may have given it").

To measure in the Oracle run:
- The whole change rests on Oracle refusing `(:1)` for OUT and IN OUT and taking it for IN with a table bind. If it takes it for OUT, PST-278 no longer stops, and a value is chosen without a word. If it refuses it for IN, PST-274 fails. PST-274, 277, 278 and 264 must pass in all three ways.
- Java reads `(:1)` as only read, so it binds that table as IN only and does not refuse it as an unknown mode. By reading, PST-274 therefore gives the same as run.

Notes:
- Better to take only a compile error (ORA-06550) as the answer "not IN", and to give any other error to the program. If the session is lost during the question, SQLCODE would have the next error, not the first. ORA-04068 (package state discarded, same manual, PDF pages 428-429) comes at the next invocation, so probably not in the branch not taken; I could not confirm it. The scalar question has the same `.is_ok()`.
- `not_reached` has a unit test in Rust but no equal one for Java `notReached`; the test beside `compiledOnly` in crates/cobaltite-java/tests/sql.rs is the place.
- The autonomous limit probably holds for the scalar question (`compiled_only`) too, as it also nests the block. That is older than this commit.

**T1095: PASS**, once compiled and run
- The guide sentence agrees with the check in sql.rs (`has_tables`) in en, zh and ja.
- FETCH into a descriptor with FOR, FETCH and SELECT INTO without host tables, OPEN and DELETE each have a test that reaches the refusal and shows that nothing was displayed.
- RETURNING INTO a table and CALL INTO a table are refused before the run, with existing tests (`returning_of_pro_cobol`, `call_into_of_pro_cobol`), so PCR-104 is right that they do not come so far.
- Note: PCR-104 has `yes` for run and Java before anything ran; confirm it with the counts.
