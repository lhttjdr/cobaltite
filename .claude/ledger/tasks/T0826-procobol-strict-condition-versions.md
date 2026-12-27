---
id: T0826
title: Pro*COBOL strict mode - no version check for LIKEC, LIKE2, LIKE4, MEMBER, SUBMULTISET and IN (VALUES ...)
state: blocked
priority: medium
owner: procobol-engineer
size: S
estimate_h: 0.4
actual_min: 2
progress: 85
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0805-sql-joins
branch: t0805-sql-joins
depends: [T0818]
claims: [conditions in SQL.kg, strict SQL versions]
commits: []
---

## Brief

Report of T0818. Find the version of the SQL Language Reference each appears in, mark them, add tests at the version before and after. After T0818 is merged.

## Time

- 2026-12-27 11:54 → 11:56 procobol-engineer
## Log

- 2026-12-27 11:58 procobol-engineer: blocked, needs EC2. written, not compiled. C:/Users/lhttjdr/.cobaltite/patches/T0826.patch. Uncommitted in the worktree on 53c050ca5; the patches stack in the order T0812, T0818, T0826, T0820 (each is the difference to the one before; checked with git apply). Decisive test: oracle_sql_of_pro_cobol (dialects). Tests to run (one run for all four, scratchpad run5.sh and ora5.sh have the commands): cargo check --locked --workspace --tests; cargo test --locked --no-fail-fast -p cobaltite-parser -p cobaltite-grammars -p cobaltite-graph -p cobaltite-semantics -p cobaltite-lint -p cobaltite-description -p cobaltite-interp; -p cobaltite-java --test sql; -p cobaltite-cli --test graph --test lint; -p cobaltite-rules --test manual_pages; COBALTITE_GOLDEN=full --release -p cobaltite-cli --test golden.

- 2026-12-27 11:38 pm: created from a report of this round.

## Result

- Strict mode: LIKEC, LIKE2, LIKE4 from 9.0 (5-12); MEMBER, SUBMULTISET, IS A SET, IS EMPTY, IS NAN, IS INFINITE from 10.1 (p. xxxix); the operator COLLATE from 12.2 (4-3); IN with VALUES from 23 (page 39 of chapter 6). Found by the nodes of the grammar (of_condition in forms.rs), so columns with these names are not reported.
- Guide (input/sql.md) and compatibility README, en, zh, ja.

## Notes for others

### Review

- 2026-12-27 13:02 reviewer, the uncommitted patch on 53c050ca5, by reading only; nothing compiled or run: **PASS**. Checked in the manuals: LIKEC is not in 8.1.7 and is on 5-12 of 9.0; MEMBER 6-26, SUBMULTISET 6-29, IS A SET 6-17, IS EMPTY 6-19, INFINITE 6-9 and p. xxxix of 10.1, none of them in 9.2; COLLATE Operator on 4-3 of 12.2, not in 12.1; IN values_clause in in_condition::= of 23 (page 39 of chapter 6), not in that of 21 (6-34). Tests at the release before and at the first one, and of the words as names. en, zh and ja are equal.
