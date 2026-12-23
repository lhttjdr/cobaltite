---
id: T0345
title: "MQ mode mock: execute MQ calls without a queue manager, from the IBM MQ pages"
owner: manual-researcher, then runtime-engineer
priority: low
size: L
estimate_h: 6.0
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0345-mq-mock
branch: t0345-mq-mock
depends: [T0151]
claims: [crates/cobaltite-description/src/mq*, reference/ibm-mq]
evidence: see T0151 "Notes for others" (design and page list)
updated: 2026-12-23
---

## Brief

Part F of T0151. First fetch the IBM MQ pages into reference/ibm-mq (MQMD fields incl. MsgId, PutDate/PutTime, context; MQGMO match options; MQPMO/MQOO options; reason codes per call; MQINQ/MQSET selectors; units of work), with README rows and SHA256SUMS. Then build `mode = "mock"` on the shared `mq::execute`, refusing what the pages do not settle. Split research and code before dispatch.

## Time

## Log

- 2026-12-23 pm: created from T0151 Open (part F).

## Result

## Notes for others
- 2026-12-24 04:25 pm: dispatched from main 84d7f25b8 (user asked for more parallel work; box up).
