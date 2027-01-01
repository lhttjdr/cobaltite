---
id: T1139
title: Lint and graph follow storage given away (CALL, PERFORM, INVOKE, ADDRESS OF) exactly
short: 分析：交出去的存储跟踪到底
state: blocked
wait_reason: "309 已推送；排在 T1285、T1262 之后，由同一人写代码"
priority: high
size: M
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1139
branch: t1139
sprint: 306
depends: [T1017, T1268]
claims: []
progress: 32
actual_min: 38
commits: [6f592a8d1, 06c392011, 706362118]
started: 2026-12-31 08:09
updated: 2026-12-31 13:05
parent: T1017
kind: code
phases: [study, design, code, unit]
---

## Brief

Taken out of T1017. Lint (DAT001 to 003, DAT010) and the graph shall know exactly which items a program can reach behind an item that is given away: by CALL, PERFORM of a section with parameters, INVOKE and ADDRESS OF, each following each other, in all descriptions of the same storage, GLOBAL items, incremental analysis. Start: ~/.cobaltite/patches/batch297/t1017/design-on-join3.patch (rules 1 to 5, rows LKP-114 to 124, DFL-800 to 809) and the last review in tasks/T1017 (five points, INVOKE of an unknown class). T1017 has a careful simple rule in the meantime: remarks there say what is not known. Root task: one walk used by lint and graph. Loops of README, Stages.

A LINKAGE item longer than the one whose address it has reaches the neighbours without any part: belongs here too (from T1017, "not yet" in its design).

- 2026-12-31 08:48 internal-designer: loop 1 design for S1 written on t1139 at 6f592a8d1: design/mf-linkage-parts.md exact walk and rules 1-5, rows LKP-114-136 and 137-204 changed where the receiver is known, new rows LKP-209-221 (defect, planned tests named), D5 pages recorded in docs/evidence/micro-focus.md:2346 and README; docs tests 5+3+3 pass; model rule-against-rows all matched; selfcheck matrix/design proof whole. Gate design submitted. 30% (study + design).
- 2026-12-31 08:40 internal-designer: loop 1 design for S1 started; read study, points P1-P13, design-on-join3 + simple rule page, given.rs/uses.rs/calls.rs/registers.rs/libraries/graph/ir/reach readers, rows LKP-114-204.
- 2026-12-31 08:24 feasibility-checker: study PASSED with corrections (studies/T1139.md §9 Checked; selfcheck/T1139-points.md P1-P13): A1/A2/A4/A5 proved, A8 refuted only on "SQLLIB entries missing" (7 in ANSWERED, Pro*COBOL gate); A4 missing reader ir/reach.rs kept_in_family/passes_on; A10 search record exists at docs/evidence/micro-focus.md:2305, D5 page candidate HRLHLHCPRO01U925/HRLHLHPDF90D/HRLHLHCLANU911; pool i-07b1f5893076ae67f: given_away 31/31, uses storage_given_away 1/1, ir shared 1/1; S1 stands alone after T1268, estimate 5-6 h M. Gate study passed.
- 2026-12-31 08:11 task-investigator: PM decisions D1-D5 applied to studies/T1139.md: D1 analysis only per page; D2 evidence-search first, CAL002 stays if no page (S3 later); D3 T1139 = S1 only (4 h), S2/S3 separate tasks, depends T1268; D4 accept removal of hedges; D5 page needed. Gate study resubmitted.
- 2026-12-31 08:11 task-investigator: study gate submitted (gate.py submit T1139 study task-investigator); awaits feasibility-checker and selfcheck/T1139-points.md.
- 2026-12-31 08:09 task-investigator: loop 0 study `studies/T1139.md`: 4 programs tried with the 12-30 12:41 binary; simple rule over-hedges (p1, p5), misses CALLs in sections and the longer LINKAGE item (p1, p4); exact design in design-on-join3.patch + reviews 5-6; 10 assumptions A1-A10; 10 h, size L, 3 slices, 5 decisions D1-D5. 15% (study written).

## Time
- 2026-12-31 09:02 → 2026-12-31 09:05 internal-designer (3 min, return 2 corrections)
- 2026-12-31 08:48 → 2026-12-31 09:02 internal-designer (14 min, return 1 corrections)
- 2026-12-31 08:40 → 2026-12-31 08:48 internal-designer (8 min)
- 2026-12-31 08:14 → 2026-12-31 08:24 feasibility-checker (10 min)
- 2026-12-31 08:09 → 2026-12-31 08:12 task-investigator (3 min)

## Where it stands
- Committed on t1139 at 706362118 (base d1f24ca23); commits 6f592a8d1, 06c392011: design/mf-linkage-parts.md, design/cases/mf-linkage-parts.tsv, docs/evidence/micro-focus.md, docs/evidence/README.md.
- Uncommitted: none in worktree. Ledger selfcheck: T1139-design.tsv, T1139-matrix.tsv, T1139-logs/rule-against-rows.log, rule-model.py, model-out.txt.
- Next: design review; after the graph-open-places task lands, code loop S1 (files in design page "Files this slice claims").
- Blocked: none; depends on graph-open-places task (uses.rs, resolve.rs, lib.rs).
- Row id range LKP-209..221 used for new rows; PM to record it in row-ids.md.

## Result
Loop 0 study: studies/T1139.md (77 lines), after PM decisions. T1139 = S1 (walk + lint words, 4 h, size S); S2 (graph + incremental, 4 h) and S3 (longer LINKAGE item, 2 h) are separate tasks later; depends T1268. D1 analysis only per page; D2 evidence-search first (no browser/WebSearch in this session), CAL002 stays if no page; D4 hedges removed; D5 INVOKE unknown class page needed. Study resubmitted 2026-12-31 08:14. Gate study submitted 2026-12-31 08:11. No product code, no commit.


## Notes for others
- 2026-12-31 08:48: new rows use LKP-209..221; please record the range in row-ids.md (LKP-205..208 belong to T1135).
- 2026-12-30 04:28 pm: takes over a line of found.md: B | 2026-12-29 | lint DAT001 and graph, SET ADDRESS OF L TO ADDRESS OF A | `DISPLAY L(1:N)` which reads into the neighbour B of A: false "B is given a value, but it is never used"; the graph does not name the neighbour either | HRLHLHCLANU045F005 | review T1017 | 2 | 44 points
- 2026-12-30 04:28 pm: takes over a line of found.md: B | 2026-12-29 | lint DAT001 to 003, dialects other than Micro Focus | storage given away by a CALL whose program is not among the files: the remark has no words of doubt (LKP-136) | by reading | review T1017 | 1 | 29.5 points; with T1139
- 2026-12-31 08:25 PM: study passed with corrections; S1 accepted as M 5-6 h (Unit must carry class/method, section PERFORMs, per-parameter leave/behind across files; rows LKP-137..204 checked); D5 unknown class stays in S1; graph output unchanged until S2; S1 starts after T1268 merges (claims uses.rs, resolve.rs, lib.rs, design/cases, docs, graph data/lib, graph_cases.rs).
- 2026-12-31 08:48 loop 1 design submitted: exact walk + lint words for S1; 5-6 h M; graph/run unchanged; rows LKP-114-221; gate design submitted.
- 2026-12-31 09:02 loop 1 design resubmitted after return 1 (10 points fixed); commit 06c392011.
- 2026-12-31 09:05 loop 1 design resubmitted after return 2; commit 706362118.
- 2026-12-31 13:05 pm: wake.py: design passed; code waits for T1268 to merge into next (claims overlap on uses.rs/resolve.rs).
