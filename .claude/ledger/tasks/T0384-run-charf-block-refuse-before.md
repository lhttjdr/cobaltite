---
id: T0384
title: "run: refuse a CHARF host table in a PL/SQL block before the block runs (now after, sql.rs:4226)"
owner: procobol-engineer
priority: high
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0384-run-charf-block
branch: t0384-run-charf-block
depends: T0358 (merged in batch 238; adds blocktable-charf)
claims: crates/cobaltite-interp/src/sql.rs (block host-table binding), apps/cobaltite-cli/tests/oracle_sjis programs blocktable-charf
---

## Brief

The Rust interpreter refuses a PIC X host table under the default PICX=CHARF, in a PL/SQL block at JA16SJIS, only after the block has run (sql.rs:4226). The block's effects on the database therefore happen before the refusal. That breaks the rule "refuse, execute nothing". Java already refuses before `statement.execute` (CobolDatabase.java:1359). The finding is from T0358's review: tasks/T0358-java-sjis-block-tables.md, log 2026-12-24 13:46.
Goal:
- Refuse in run before the block executes, with the same message as now.
- Extend `blocktable-charf` (or add a program) so that it shows the block had no effect. For example, the block inserts a row, and the program checks afterwards that the row is absent.
- Run and Java stay equal in all 4 oracle_sjis runs.
Done:
- oracle_sjis green in all 4 runs on EC2;
- no new warnings;
- docs touched in en, zh and ja if they describe the order;
- committed.

## Time

## Log

- 2026-12-24 pm: created from the T0358 review note.

## Result

## Notes for others
- 2026-12-24 22:47 pm: dispatched (user approved). Write code first; the box is down and the PM starts it once the tasks wait on tests.
- 2026-12-24 22:47 pm: T0384 must not edit docs/** (T0343 holds docs); T0383 owns oracle_sjis.rs, T0384 extends the blocktable-charf program without changing PROGRAM_COUNT.
