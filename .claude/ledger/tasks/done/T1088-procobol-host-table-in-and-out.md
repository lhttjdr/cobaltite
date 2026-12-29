---
id: T1088
title: EXECUTE IMMEDIATE of a block with one host table for a parameter IN and one OUT is refused with a false message
short: Pro*COBOL：数组同时作 IN/OUT 参数被拒绝
state: merged
priority: high
size: S
estimate_h: 1.5
owner: procobol-engineer
worktree: ../koopa-rs-join-sql-294-pre
branch:
depends: [T0934]
claims: [crates/cobaltite-description/src/sql.rs]
progress: 100
actual_min: 16
updated: 2026-12-29
batch: 296
---

## Brief

PST-274: the scalar form runs, the table form is refused, and the message says the block gave two values, which is not so there. Ask the database for the modes of tables or word the refusal truly; row and Oracle test.

## Log

- 2026-12-29 11:00 procobol-engineer: commit 007c8e91f on no branch. Not compiled and not run in Rust (javac of the runtime is without errors, precheck text ok): waits for a machine. Patch `~/.cobaltite/patches/batch294/join-sql/t1088-t1095-on-e75cb6586.patch`.
- 2026-12-29 11:22 procobol-engineer: review 1 answered in 1700184de on 2da77fd2a (detached). (a) autonomous: the question goes without the pragma, also the scalar one; PST-279. (b) a cursor variable cannot be there: USING with one is refused before the run (6-27, crates/cobaltite-ir/src/sql.rs), so the early return is removed and the guide needs nothing. Only ORA-06550 is "not IN", Rust and Java, with tests; Java test of `notReached`. Run: cobaltite-description --lib 96 of 96, the Java test of the questions; 2da77fd2a: rules, description, interp sql 363, Java sql 396, 0 failed. Not run: 1700184de with interp and Java sql, and Oracle (PST-264, 274, 277 to 279).

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 10:55 → 2026-12-29 11:00 procobol-engineer
- 2026-12-29 11:10 → 2026-12-29 11:22 procobol-engineer (with the runs of T0910, T0935, T1095)

## Result

Asked, not only worded: with host tables the database gets the same bind variables and the block in a branch which is not taken, with the bind variable in parentheses (`table_reads`, `not_reached`; Java `tableReads`, `notReached`). Assumption to measure: Oracle refuses `(:1)` for an OUT parameter (Table 8-2 says it must be a variable); PST-277 and PST-278 show it. Where it cannot tell, the message says that the block may have given the value which came back as sent. PST-274 is ok now, PST-264 uses the program of PST-277.

## Commands for the Oracle run

Worktree /home/demo/Workspaces/koopa-rs-join-sql-294-pre at 1700184de; `M` is a machine of the pool. In this order:

```
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-join-sql-294-pre 'cargo check --locked --workspace --tests && cargo test --locked --no-fail-fast -p cobaltite-interp --test sql; cargo test --locked --no-fail-fast -p cobaltite-java --test sql'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-join-sql-294-pre 'until [ -e /run/oracle-ready ]; do sleep 2; done; export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_SUITES=oracle COBALTITE_STATEMENTS=PST2 bash tools/oracle-test.sh statements_of_pro_cobol'
/home/demo/Workspaces/koopa-rs/tools/dev/pool-run.sh M /home/demo/Workspaces/koopa-rs-join-sql-294-pre 'export LD_LIBRARY_PATH=$HOME/oracle/instantclient; COBALTITE_ORACLE_KEEP=1 COBALTITE_ORACLE_JA16SJIS=start COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh a_raw_in_a_block_or_call_t0526'
```

Expected: PST-264, 274, 277, 278 and 279 as in the table, in run, compiled and Java. If the batch runs the whole suite `oracle`, the last two are in it.

## Notes for others

## Review 1 (RETURN)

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
