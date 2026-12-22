---
id: T0284
title: "MCS names follow-up: --started-by / COBALTITE_STARTED_BY counted in the source encoding; Java CD names"
owner: runtime-engineer
priority: medium
size: S
estimate_h: 1.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0284-mcs-followup
branch: t0284-mcs-followup
depends: [T0267, T0268]
claims: [crates/cobaltite-mcs/src/lib.rs queue_names, cobaltite-java communication]
evidence: [tasks/T0267-mcs-names-encoding.md Result/Open; atcomm (SE 4.0 SP2)]
updated: 2026-12-23
---

## Brief

From T0267 Open: (1) mcs lib.rs queue_names (--started-by, COBALTITE_STARTED_BY) counts 12 bytes of UTF-8, so a 5-6 kanji name that fits 12 bytes of Shift_JIS is falsely refused: count in the source encoding. (2) Java translation of CD names in the source encoding, equal to the interpreter (cross-check), or refuse with a reason if Java has no MCS.

## Time

## Log

- 2026-12-23 pm: created from T0267 Open.

## Result

## Notes for others
- 2026-12-23 06:55 pm: dispatched from main 4bef3684a.
