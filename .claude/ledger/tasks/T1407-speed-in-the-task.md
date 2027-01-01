---
id: T1407
title: "Tool: speed is measured in the task, by instruction counts, not first in the delivery"
short: "工具：速度在任务里就测，不等到交付才发现变慢"
state: running
updated: 2027-01-01 11:14
priority: high
size: S
estimate_h: 2
owner: -
depends: []
after: []
claims: []
kind: tool
batch: -
phases: [tool]
sprint: 2027-01-01
---

## Brief

- Retrospective of 2026-12-31, improvement 1 (sprints/2026-12-31-retro.md): 308 and 309 were held for hours by a slowdown which a task had brought in.
- `tools/dev/speed.sh <worktree> [<base>]` from time308.py and bisect-check.sh: instructions of `check`, `run`, compiled, Java and `analyze` against the base, both built at paths of one length; at most 10 minutes; `speed.log` into the selfcheck folder. Named in tests-for.tsv for the paths of the operations (ir, interp, llvm, Java runtime) and of the analysis of names (semantics). `gate.py submit ... unit` refuses such a task without its speed.log. Bound 5 % for the delivery, 2 % for a task.
- Dropped if it finds nothing in five deliveries.

## Log

## Time

## Result

## Notes for others
