---
id: T0150
title: "IBM MQ: Rust client (feature mq) and interpreter mode \"ibm-mq\" for CALL 'MQ...'"
owner: runtime-engineer
priority: 2
size: L
estimate_h: 2.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0150-mq-client
branch: t0150-mq-client
depends: [T0140, T0149]
claims: [MQ client crate/module behind feature mq, interpreter CALL 'MQ*' dispatch, docs communication.md MQ running, compatibility MQ rows]
evidence: [T0140 07ac14c65 tools/mq-qm.sh; T0138 mq.rs call table; T0149 structures]
commits: []
updated: 2026-12-22
---
## Brief

Parts B+C of T0140's split: a Rust MQ client behind feature mq (C client 9.4.5.1 fetched by tools/mq-qm.sh), and interpreter mode "ibm-mq" running CALL 'MQCONN'… against the queue manager, using the structure layouts from T0149 and the parameter table of T0138. Refuse what the pages do not settle (MQENC_NATIVE mapping per T0149). Tests against the real queue manager on EC2 (tools/mq-test.sh), skipping without it.

## Time

## Log

## Result

## Notes for others

- From T0149 (tasks/T0149-mq-structure-pages.md Result): tests still to write with the implementation: one per call row; MQMD offsets q097390_; refusal of MQCNO v6+ q095410_; MQCSP past Reserved2 q095610_/q095615_; MQSD q100010_ (COBOL declaration unusable); MQENC_NATIVE for MF on Linux/AIX not stated, q091390_ (refuse or find).
- 2026-12-23 14:17 pm: dispatched from main 10d348720 (free slot after T0035).
