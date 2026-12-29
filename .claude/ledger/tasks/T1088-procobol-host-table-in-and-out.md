---
id: T1088
title: EXECUTE IMMEDIATE of a block with one host table for a parameter IN and one OUT is refused with a false message
short: Pro*COBOL：数组同时作 IN/OUT 参数被拒绝
state: blocked
priority: high
size: S
estimate_h: 1.5
owner: procobol-engineer
worktree: ../koopa-rs-join-sql-294-pre
branch:
depends: [T0934]
claims: [crates/cobaltite-description/src/sql.rs]
progress: 80
actual_min: 4
updated: 2026-12-29
batch: 295
---

## Brief

PST-274: the scalar form runs, the table form is refused, and the message says the block gave two values, which is not so there. Ask the database for the modes of tables or word the refusal truly; row and Oracle test.

## Log

- 2026-12-29 11:00 procobol-engineer: commit 007c8e91f on no branch. Not compiled and not run in Rust (javac of the runtime is without errors, precheck text ok): waits for a machine. Patch `~/.cobaltite/patches/batch294/join-sql/t1088-t1095-on-e75cb6586.patch`.

## Time

- 2026-12-29 10:55 → 2026-12-29 11:00 procobol-engineer


## Result

Asked, not only worded: with host tables the database gets the same bind variables and the block in a branch which is not taken, with the bind variable in parentheses (`table_reads`, `not_reached`; Java `tableReads`, `notReached`). Assumption to measure: Oracle refuses `(:1)` for an OUT parameter (Table 8-2 says it must be a variable); PST-277 and PST-278 show it. Where it cannot tell, the message says that the block may have given the value which came back as sent. PST-274 is ok now, PST-264 uses the program of PST-277.

## Notes for others
