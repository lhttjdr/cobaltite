---
id: T0151
title: "IBM MQ: native same-or-refuse, Java refusal, mock mode with two-way tests"
owner: runtime-engineer
priority: 3
size: L
estimate_h: 2
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0151-mq-native-java-mock
branch: t0151-mq-native-java-mock
depends: [T0150]
claims: [native MQ calls, Java MQ refusal, MQ mock mode and tests]
evidence: [T0140 Result parts D-F]
commits: []
updated: 2026-12-22
---
## Brief

Parts D-F of T0140's split: native does the same as the interpreter or refuses; Java refuses MQ calls with a clear message first; a mock mode (description file) and tests that run the same programs against mock and real queue manager. Split further when started.

## Time
- 2026-12-23 15:18 → (open) runtime-engineer

## Log
- 2026-12-23 15:22 runtime-engineer: started; read T0150 Result, T0140 split. Plan: D native via cbl_mq_call (like cbl_oracle_call) sharing cobaltite_description::mq::execute, pre-run refusals from the compiler; E Java refusal test; F mock likely split off (1-2 d).

## Result

## Notes for others
- 2026-12-23 15:18 pm: dispatched from t0150-mq-client (main c775b65f1); refill parallel slots.
