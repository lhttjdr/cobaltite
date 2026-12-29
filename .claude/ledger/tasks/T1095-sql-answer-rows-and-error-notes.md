---
id: T1095
title: Description answers with rows and an error: case row, sentence in the guide, statements with INTO a table that are let through
short: SQL 应答：带错误的多行应答的补充
state: blocked
priority: medium
size: S
estimate_h: 0.5
owner: procobol-engineer
worktree: ../koopa-rs-join-sql-294-pre
branch:
depends: [T0909]
claims: [design/cases/procobol-runtime.tsv, crates/cobaltite-description]
progress: 80
actual_min: 1
updated: 2026-12-29
batch: 295
---

## Brief

Four notes of the review of 09e9ae845 (T0909): PCR-090 has only the accepted case; docs/using/input/sql.md:221 should say it is only for host tables; DELETE ... RETURNING ... INTO :TABLE and CALL with INTO a table are let through without a test though the message says only SELECT INTO and FETCH; FETCH into a descriptor with FOR :n has no test.

## Log

- 2026-12-29 11:00 procobol-engineer: commit 2da77fd2a on no branch, within the time of T1088. Not compiled and not run in Rust (javac of the runtime is without errors, precheck text ok): waits for a machine. Patch `~/.cobaltite/patches/batch294/join-sql/t1088-t1095-on-e75cb6586.patch`.

## Time

- 2026-12-29 11:00 → 2026-12-29 11:00 procobol-engineer

## Result

PCR-104 has the refused cases; sql.md (en, zh, ja) says which answers can have rows and an error; FETCH into a descriptor with FOR :n is refused, tested in `ansi_arrays`. DELETE ... RETURNING INTO a table and CALL INTO a table are not let through: both are refused before the run (`returning_of_pro_cobol`, `call_into_of_pro_cobol`), so no code changed.

## Notes for others
