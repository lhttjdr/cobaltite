---
id: T0065
title: "IBM MQ: execute MQI calls"
owner: manual-researcher
state: dropped
priority: medium
size: M
estimate_h: 2
actual_min: 0
progress: 0
started:
finished:
worktree:
branch:
depends: []
claims:
  - docs/evidence.md
  - docs/input.md
evidence: []
commits: []
updated: 2026-12-21 23:21
---

## Brief

IBM MQ appears only in the copybook table of docs/compatibility.md. Plan: MQCONN/MQOPEN/MQPUT/MQGET/MQCLOSE/MQDISC (CALL 'MQ…' with CMQV copybooks), queues and messages answered by the input description first, a real queue manager later; as far as the IBM MQ manuals and Micro Focus Enterprise Developer tell.

Step 1 (this task): research only. Find what the manuals say and record the page IDs; write the search record to docs/evidence.md and the conclusion to docs/input.md (en/zh/ja). Then propose to the PM how to split the implementation (owner, sizes, what is refused). Done: the conclusion is in the docs and the cited pages pass `cargo test -p cobaltite-rules --test manual_pages` (or are listed for the implementing task). Never compare with vendor compilers.

## Time

## Log

- 2026-12-21 23:21 PM: entered on the user's request of 2026-12-21 ("都是要做的"): planned subsystems and databases, drawn in grey in docs/architecture.svg; see docs/todo.md "Subsystems and databases still to come"

## Result

## Notes for others

- 2026-12-22 06:20 pm: dropped: superseded by T0149-T0151 (MQ structures, client + interpreter mode, mock and two-way tests).
