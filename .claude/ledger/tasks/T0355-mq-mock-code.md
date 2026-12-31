---
id: T0355
title: "MQ mock mode: the 12 calls by the IBM MQ 9.4 pages (code part of T0345)"
owner: runtime-engineer
priority: low
size: L
estimate_h: 6.0
actual_min: 0
progress: 0
state: todo
worktree: ../koopa-rs-t0355-mq-mock-code
branch: t0355-mq-mock-code
depends: T0345
claims: MQ runtime and its tests (see T0151 for the files)
kind: code
phases: [study, design, code, unit]
---

## Brief

Implement the mock as T0345's Result specifies (tasks/done/T0345-mq-mock-mode.md once merged; evidence in docs/evidence.md#ibm-mq-mock-pages), with the 17 tests named there after their page IDs.

PM decision 2026-12-24: what no page settles is refused with a message naming what was searched, not measured on a queue manager:
- MQCMIT/MQBACK with no unit of work in progress;
- MQBEGIN;
- the order of reasons when several apply (refuse, or report only cases where one applies);
- the context fields the queue manager takes from the environment (must come from the description file, else refused).

Generated MsgId/CorrelId: tests check only uniqueness and the documented prefix.

## Time

## Log

- 2026-12-24 pm: split from T0345.

## Result

## Notes for others
- 2026-12-30 04:24 pm: takes over T0369 (tasks/done/T0369-ub-mq.md): The points are met only when the mock is built.
