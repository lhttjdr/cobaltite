---
id: T0064
title: "IMS TM: message queues and MFS for programs that use DL/I"
owner: manual-researcher
state: todo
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
  - docs/cics.md
evidence: []
commits: []
updated: 2026-12-21 23:21
kind: docs
phases: [research, write, review]
---

## Brief

Only DL/I of IMS DB is executed (EXEC DLI, CALL 'CBLTDLI'). Plan: IMS TM: GU/GN/ISRT/PURG/CHNG on the I/O PCB and alternate PCBs, messages answered by the input description, MFS formats as BMS maps are; as far as Micro Focus Enterprise Developer (IMS TM support) and IBM IMS manuals tell.

Step 1 (this task): research only. Find what the manuals say and record the page IDs; write the search record to docs/evidence.md and the conclusion to docs/compatibility.md and the doc that describes DL/I (en/zh/ja). Then propose to the PM how to split the implementation (owner, sizes, what is refused). Done: the conclusion is in the docs and the cited pages pass `cargo test -p cobaltite-rules --test manual_pages` (or are listed for the implementing task). Never compare with vendor compilers.

## Time

## Log

- 2026-12-21 23:21 PM: entered on the user's request of 2026-12-21 ("都是要做的"): planned subsystems and databases, drawn in grey in docs/architecture.svg; see docs/todo.md "Subsystems and databases still to come"

## Result

## Notes for others
