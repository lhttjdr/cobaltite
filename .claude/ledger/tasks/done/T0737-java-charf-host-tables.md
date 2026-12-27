---
id: T0737
title: Java - host tables of CHARF (the default PICX) and CHARF scalars set by a PL/SQL block
state: merged
priority: high
owner: java-engineer
size: S
estimate_h: 0.7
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

run does both, Java refuses (`docs/translation/java.md` 236 to 275, `blocktable-charf.java.out`; origin `done/T0387-*.md` lines 80 and 87). With Oracle tests.

## Time

- see T0752: worked on together from 2026-12-26 19:52 to 20:17 (minutes counted in T0752)

## Log

- 2026-12-26 18:40 pm: created from the pass of T0724.
- 2026-12-26 20:17 procobol-engineer: code, tests and docs written, nothing compiled; blocked: needs EC2.

- 2026-12-27 02:55 pm: reviewed PASS and joined in branch batch283 (44211597d); Spot took the box 4 minutes into the full test. Waits for the full test of the next round (batch 284).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

Reworked with T0752 after the review; see the Result of T0752. Not compiled yet.

CHARF scalars and host tables of CHARF in a block are written for Java, with Oracle tests; still refused: CALL with a CHARF OUT, and another NLS_LANG set where the block may give a value. Patch, tests to run and what is to be measured: Result of T0752.
- 2026-12-26 20:17 pm: written, not compiled; review of the patch started; tests in the next EC2 round (batch 283).

### Review

2026-12-26 20:25 cobaltite-reviewer, by reading the patch only: nothing compiled, nothing run. **RETURN**, for one defect.

1. **RETURN in the block loses the value** (`wrapped`, CobolDatabase.java 4477-4530; see T0752, Review 1). `BEGIN :NM := 'X'; RETURN; END;` with the default PICX: run gives `X`, Java gets NULL, as `:o1 := Q1` does not run. On main this was refused before the block; the patch makes it a wrong result. The same for a table of CHARF.
2. Doubt: `check_java` runs USQ051 only at the AL32UTF8 database. At JA16SJIS, where a CHARF table goes as hexadecimal characters (`CharTable`), no Java test has a longer value, at the default or `measured`.

Right as read: USQ051 in Java has the texts, the order and the two levels of to_database.rs, and is tested at both levels in the set of the database and in another one; STRING and CHARZ tables, whole tables and elements of different bytes are refused before the block, with tests; CALL is refused before it runs. Compatibility tables and docs changed in the three languages.
- 2026-12-26 20:23 pm: review RETURN; decisions sent (refuse an unknown mode before the block, block as a local procedure because of RETURN, no cache, one query per block).
- 2026-12-26 20:43 pm: review started; tests in the next EC2 round (batch 283).

### Review, second round

2026-12-26 20:46 cobaltite-reviewer, by reading; nothing compiled or run. **PASS**, on condition of the runs in Result of T0752. RETURN gives the values back (`a_block_which_ends_by_return_gives_its_values_back`, PICX=CHARF too), and USQ051 has a Java test at JA16SJIS at both levels.
- 2026-12-26 20:47 pm: review PASS; waits for the EC2 round.
- 2026-12-27 00:45 pm: box up; compile, test, commit.
