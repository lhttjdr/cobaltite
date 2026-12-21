---
id: T0138
title: IBM MQ calls: parameter lists and directions from the 9.4.x pages, MQOD ObjectName
owner: runtime-engineer
priority: 2
size: M
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0138-mq-call-parameters
branch: t0138-mq-call-parameters
depends: [T0137]
claims: [crates/**/mq*.rs (MQ call table and its tests), docs/{,zh/,ja/}compatibility.md MQ rows]
evidence: [IBM MQ 9.4.x Function calls q101640_ (children q101690_ … q101930_), MQOD q098100_ q098105_, docs/evidence.md#ibm-mq-calls (T0137, 8c20dbdfa)]
commits: []
updated: 2026-12-22 02:17
---
## Brief

Goal: the MQ call table (the one T0114 added; 12 calls had no parameter list) gets every call's parameters in order with in / out / in-out, from docs/evidence.md#ibm-mq-calls (branch t0137-mq-pages, 8c20dbdfa). MQOD-OBJECTNAME PIC X(48) at offset 12 (derived from the COBOL declaration; input, input/output only when MQOPEN names a model queue, q098105_).

- Worktree: `git worktree add ../koopa-rs-t0138-mq-call-parameters -b t0138-mq-call-parameters 8c20dbdfa`.
- Extracts of the pages: reference/ibm-mq/mq-9.4-*.md (main checkout, not committed).
- Ruled out: MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT, MQSUBRQ, MQCB_FUNCTION and MQMD/MQPMO/MQGMO/MQCNO/MQSD were not read: leave them as they are (refused/unknown), do not guess.
- Done: one test per call naming its page ID, one for MQOD ObjectName (q098105_); compatibility rows in en/zh/ja if support changes; `cargo check --locked --tests` 0 new warnings and the related tests green on EC2 (start approved for this round; register in ec2.md); manual_pages passes; committed, not red.

## Time
- 2026-12-22 02:17 → (open) runtime-engineer

## Log
- 2026-12-22 02:17 runtime-engineer: started; creating worktree from 8c20dbdfa

## Result

## Notes for others
