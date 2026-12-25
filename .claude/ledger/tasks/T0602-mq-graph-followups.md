---
id: T0602
title: "MQ graph: MQOD fields from ObjectRecPtr on; option structures of the 7 added calls"
owner: runtime-engineer
priority: high
size: M
estimate_h: 3
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0602-mq-graph-followups
branch: t0602-mq-graph-followups
depends: T0588
claims: graph export MQ (crates/cobaltite-graph MQ tables), crates/cobaltite-description/src/mq.rs
---

## Brief

Follow-ups from T0588 (tasks/T0588-mq-graph-export.md, Result):
1. The MQOD fields from ObjectRecPtr onward: their offsets depend on the POINTER size, which q098100_ does not give. Search the manual (MQOD version 2+, platform notes, the COBOL copybook pages) and settle it, or emit the whole-argument edge only and say why in docs/ai.
2. The option structures of MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ: read their pages and add per-field edges as for MQOD.
Tests name the q-page IDs; docs en/zh/ja.

3. From the T0588 review: per-field USES edges have `implicit: false` though the CALL does not name those items (decide and document); fields from RecsPresent on exist only in MQOD version 2 (emit them only when the Version field can be 2, or say so); `CALL 'MQCTL'` changed from program-not-found to routine:MQCTL under the same FORMAT 14: decide whether FORMAT must rise (T0138 precedent), per docs/ai/ai-loop.md.

## Time

## Log

- 2026-12-26 pm: created from T0588's Open.

## Result

## Notes for others
- 2026-12-26 01:06 pm: dispatched from origin/main a480da89b.
