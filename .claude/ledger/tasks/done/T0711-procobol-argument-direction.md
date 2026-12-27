---
id: T0711
title: Pro*COBOL Java - ask the data dictionary for the direction of an argument where compiling the block does not tell
state: merged
priority: high
owner: procobol-engineer
size: S
estimate_h: 0.8
actual_min: 0
progress: 100
depends: [T0686]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0686-given-tables
branch: t0752-java-block-tables
claims:
  - crates/cobaltite-java/src/{CobolDatabase,CobolSql}.java, sql.rs, lib.rs, plsql.rs (deleted), tests/sql.rs
  - apps/cobaltite-cli/tests/oracle.rs, oracle_sjis.rs, oracle/, oracle-sjis/
  - docs (en, zh, ja): translation/java.md, evidence/sql.md, unspecified-behaviour.md, using/input/procobol-options.md, dialects/compatibility/README.md
  - reference/README.md, reference/SHA256SUMS
commits: []
updated: 2026-12-26 20:17
---

## Brief

After T0686 Java refuses a block that ran right on main: an empty OUT or IN OUT element in the same call as a whole table of a package type, `P(:E(1), :T)`. One query of ALL_ARGUMENTS.IN_OUT or DBMS_DESCRIBE.DESCRIBE_PROCEDURE would tell the direction (it may also remove refusals of T0656). Only stored routines; overloads, synonyms and P@LINK are resolved or stay refused. No page for either is in reference/oracle: fetch the Database Reference and the PL/SQL Packages Reference pages first. See "### Second review" in tasks/T0686-*.md.

## Time

- see T0752: worked on together from 2026-12-26 19:52 to 20:17 (minutes counted in T0752)

## Log

- 2026-12-26 18:02 pm: created from the second review of T0686.
- 2026-12-26 20:17 procobol-engineer: code, tests and docs written, nothing compiled; blocked: needs EC2.

- 2026-12-27 02:55 pm: reviewed PASS and joined in branch batch283 (44211597d); Spot took the box 4 minutes into the full test. Waits for the full test of the next round (batch 284).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Reworked with T0752 after the review; see the Result of T0752. Not compiled yet.

The mode of a parameter comes from the declaration in the block or ALL_ARGUMENTS, also for synonyms and overloads which agree; `P(:E(1), :T)` is no longer refused. Database links and overloads which do not agree stay refused. Patch, tests to run and what is to be measured: Result of T0752.
- 2026-12-26 20:17 pm: written, not compiled; review of the patch started; tests in the next EC2 round (batch 283).

### Review

2026-12-26 20:25 cobaltite-reviewer, by reading the patch only: nothing compiled, nothing run. **RETURN**. Lines are those of the patched CobolDatabase.java.

1. **A wrong direction can be taken silently: number tables in `onlyIn`** (2326-2331). It puts the literal `0`, a PLS_INTEGER, in the place of a NUMBER element, so the compiler can choose another overloaded subprogram than the block does. `PROCEDURE P(X IN PLS_INTEGER); PROCEDURE P(X OUT NUMBER);` in a package and `K.P(:T(1))`: ALL_ARGUMENTS does not agree, so `told` gives nothing; `K.P(0)` compiles by the first, so the table counts as only read and never comes back, and the value of the OUT parameter is lost. PL/SQL looks for PLS_INTEGER first, then NUMBER, and says to use TO_NUMBER to make the type clear (PL/SQL Language Reference 19, chapter 8, "Overloaded Subprograms"). Which one the real block takes was not run. Use an expression of the type NUMBER, `TO_NUMBER('0')`, and test this pair. New with this patch: before, `onlyIn` was not asked for numbers.
2. **A refusal after the block which can come before it** (`onlyReadTable`, 2355; places 2752-2768). That the mode is not known (PERHAPS and not FALSE in `in`, a table as a whole) is known after `directions`, before `statement.execute()`. Now `K.W(:X, :N)` with overloads which do not agree changes the database and is then refused. The rule is to execute nothing. What a refusal before the block would stop in addition: programs whose table comes back as it was. The message does say "refused after the block ran", but not what becomes of the changes.
   The refusals of single elements after the block (`emptyArgument`, `refuseTableArguments`) depend on the values which come back, so they cannot all move.
3. **Cost**: `directions` asks for each execution and each place, without a cache (`told`, `storedMode`): one round trip with NAME_RESOLVE and ALL_ARGUMENTS for each argument, and one more to compile where that does not tell. A block with 3 table elements in a loop of 10,000 executions makes 30,000 extra calls. Keep the answer per connection and text of the block, or say why not (a routine replaced while the program runs).
4. Not pinned: a quoted name by NAME_RESOLVE. In "quoted" and "out" of `the_mode_of_a_parameter_by_the_data_dictionary_guid_1f535054` compiling the block tells enough, so they pass when NAME_RESOLVE fails. Put a table as a whole of a package type into the same block. The top-level name is pinned by "element-in-whole" of T0662; package, synonym and schema only if "overloaded" is refused as expected.

Right as read: remote routines and synonyms for them (DBLINK) give no mode; a missing privilege or object gives none and falls to compiling; overloads count only where they agree; named notation, schema, nested calls, names which the block declares itself. The note of T0686 and `plsql.rs` are gone with their test, and docs in three languages follow.
- 2026-12-26 20:23 pm: review RETURN; decisions sent (refuse an unknown mode before the block, block as a local procedure because of RETURN, no cache, one query per block).
- 2026-12-26 20:43 pm: review started; tests in the next EC2 round (batch 283).

### Review, second round

2026-12-26 20:46 cobaltite-reviewer, by reading; nothing compiled or run. **PASS**, on condition of the runs in Result of T0752. `TO_NUMBER('0')` with a test of the pair PLS_INTEGER and NUMBER; a whole table of an unknown mode is refused before `execute()`, and the test proves by a row of an autonomous transaction that nothing ran; one question per execution for all arguments, asked by names (test on DBMS_OUTPUT); a quoted name with a whole table is pinned.
- 2026-12-26 20:47 pm: review PASS; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
