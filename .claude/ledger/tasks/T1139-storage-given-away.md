---
id: T1139
title: Lint and graph follow storage given away (CALL, PERFORM, INVOKE, ADDRESS OF) exactly
short: 分析：交出去的存储跟踪到底
state: review
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1139
branch: t1139
depends: [T1017, T1268]
claims: []
progress: 20
actual_min: 3
commits: []
started: 2026-12-31 08:09
updated: 2026-12-31 08:12
---

## Brief

Taken out of T1017. Lint (DAT001 to 003, DAT010) and the graph shall know exactly which items a program can reach behind an item that is given away: by CALL, PERFORM of a section with parameters, INVOKE and ADDRESS OF, each following each other, in all descriptions of the same storage, GLOBAL items, incremental analysis. Start: ~/.cobaltite/patches/batch297/t1017/design-on-join3.patch (rules 1 to 5, rows LKP-114 to 124, DFL-800 to 809) and the last review in tasks/T1017 (five points, INVOKE of an unknown class). T1017 has a careful simple rule in the meantime: remarks there say what is not known. Root task: one walk used by lint and graph. Loops of README, Stages.

A LINKAGE item longer than the one whose address it has reaches the neighbours without any part: belongs here too (from T1017, "not yet" in its design).

## Log
- 2026-12-31 08:11 task-investigator: PM decisions D1-D5 applied to studies/T1139.md: D1 analysis only per page; D2 evidence-search first, CAL002 stays if no page (S3 later); D3 T1139 = S1 only (4 h), S2/S3 separate tasks, depends T1268; D4 accept removal of hedges; D5 page needed. Gate study resubmitted.
- 2026-12-31 08:11 task-investigator: study gate submitted (gate.py submit T1139 study task-investigator); awaits feasibility-checker and selfcheck/T1139-points.md.
- 2026-12-31 08:09 task-investigator: loop 0 study `studies/T1139.md`: 4 programs tried with the 12-30 12:41 binary; simple rule over-hedges (p1, p5), misses CALLs in sections and the longer LINKAGE item (p1, p4); exact design in design-on-join3.patch + reviews 5-6; 10 assumptions A1-A10; 10 h, size L, 3 slices, 5 decisions D1-D5. 15% (study written).

## Time
- 2026-12-31 08:09 → 2026-12-31 08:12 task-investigator (3 min)

## Result
Loop 0 study: studies/T1139.md (77 lines), after PM decisions. T1139 = S1 (walk + lint words, 4 h, size S); S2 (graph + incremental, 4 h) and S3 (longer LINKAGE item, 2 h) are separate tasks later; depends T1268. D1 analysis only per page; D2 evidence-search first (no browser/WebSearch in this session), CAL002 stays if no page; D4 hedges removed; D5 INVOKE unknown class page needed. Study resubmitted 2026-12-31 08:14. Gate study submitted 2026-12-31 08:11. No product code, no commit.


## Notes for others
- 2026-12-30 04:28 pm: takes over a line of found.md: B | 2026-12-29 | lint DAT001 and graph, SET ADDRESS OF L TO ADDRESS OF A | `DISPLAY L(1:N)` which reads into the neighbour B of A: false "B is given a value, but it is never used"; the graph does not name the neighbour either | HRLHLHCLANU045F005 | review T1017 | 2 | 44 points
- 2026-12-30 04:28 pm: takes over a line of found.md: B | 2026-12-29 | lint DAT001 to 003, dialects other than Micro Focus | storage given away by a CALL whose program is not among the files: the remark has no words of doubt (LKP-136) | by reading | review T1017 | 1 | 29.5 points; with T1139
