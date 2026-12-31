---
id: T0136
title: CICS LINK SYSID as a DPL server (program runs on a described remote system)
owner: runtime-engineer
priority: low
size: M
estimate_h: 0.8
actual_min: 0
progress: 0
state: todo
worktree:
branch:
depends: [T0060]
claims: [CICS runtime LINK handling, docs/{,zh/,ja/}cics.md function-shipping section]
evidence: [ISC guide SC34-7415-00 (DPL chapter); tasks/done/T0054-*.md Notes item 1b]
commits: []
updated: 2026-12-22 02:01
kind: code
phases: [study, design, code, unit]
---

## Brief

From T0060 (Open). LINK with SYSID of a described system is refused today. Implement distributed program link: the linked program runs with the remote system's resources, COMMAREA/channel passed and returned, SYNCONRETURN, the conditions of the DPL chapter; what the manual leaves open stays refused. Tests naming the pages; native equal to run. Estimate raw 3 h × 0.26.

Added 2026-12-22 02:10 from the T0060 review: (1) START with SYSID to an in-service system without NOCHECK always ends NORMAL, while ISC p.259 says the remote system's conditions apply (e.g. TRANSIDERR); decide with the DPL work. (2) Rollback of remote resources cites p.28 (APPC synclevels) for every connection type; find the page for other connection types.

## Time

## Log

- 2026-12-22 02:01 pm: created from T0060

## Result

## Notes for others
