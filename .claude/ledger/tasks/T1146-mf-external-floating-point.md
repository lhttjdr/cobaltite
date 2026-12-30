---
id: T1146
title: Micro Focus: external floating-point items (valid, refused today)
short: MF：外部浮点数据
state: review
priority: high
size: S
estimate_h: 6
owner: task-investigator
worktree: /home/demo/Workspaces/koopa-rs-t1146
branch: t1146
started: 2026-12-31 07:19
finished:
depends: []
claims: []
actual_min: 39
progress: 10
updated: 2026-12-31 07:59
---

## Brief

Cause E of studies/T1108.md (DAT-152, 153).

## Log
- 2026-12-31 07:19 task-investigator: started loop 0; read T1108 cause E, task file, pages HRLHLHPDF40G/40R/A02/60H/90C/C04, existing binary tried on DAT-152/153, NUM-096/097.
- 2026-12-31 07:30 task-investigator: studies/T1146.md written (121 lines); gate study submitted to feasibility-checker; progress 10% = loop 0 of 4 (study file and gate).
- 2026-12-31 07:32 task-investigator: PM decisions applied to studies/T1146.md (120 lines): 40R later wins VALUE allowed; unsettled stays refused "not yet" (guide); MF-only gate; JUSTIFIED refused; distinct ItemKind external float; cut slice 1 core 4 h M only, slice 2 separate; row ids MFL 035-055; gate resubmitted.
- 2026-12-31 07:45 feasibility-checker: study RETURNED; Checked in studies/T1146.md §9: A1/A3/A4/A6/A7 proved, A8 proved for valid used items; A2 refuted as stated (151 Kind::Floating lines in 49 files/9 crates incl. 35 in cobaltite-description unnamed; wildcard arms not found by compiler; Java second implementation; missing kind_by_picture callers ir/reports.rs:832, prototypes.rs:199,310, screens.rs:1032); A5 refuted as stated (Pairs 13x13; files.rs:673 requires IBM/GC pairs Some; probe.rs picture; options dump hashes); A9 open (evidence search not done; every unsettled/unhandled statement needs a refusal place); A02 move-table merged header question; 4 h M too low, split 1a/1b or L 6-8 h.
- 2026-12-31 08:01 feasibility-checker: round 2 study PASSED (studies/T1146.md §10): return points fixed - A2 site map/audit table, A5 moved to 1b (1a keeps floating-point mapping, check/lint unchanged), A9 evidence search recorded (c5925f95b, docs/evidence/README.md#mf-external-floating-point), A02 merged column -> elementary alphanumeric/edited <-> external float refused not yet in 1a, cut 1a core 4-5 h M / 1b / slice 2 separate; minor design notes: CALL BY CONTENT page, Today DAT-152 place 6:8 vs binary 6:1. selfcheck/T1146-points.md P1-P15 for slice 1a design.
- 2026-12-31 07:59 task-investigator: study revised on return (145 lines incl. §9): split 1a (this task, 4-5 h M) / 1b (INSPECT, SORT/MERGE, ItemKind, 2-3 h) / 2; A2 site map 151 lines/49 files/9 crates + callers + description; A5 Pairs 13x13/files.rs:673/14th kind/options hashes for 1b; A9 evidence search done and recorded in docs/evidence/README.md (commit c5925f95b in t1146); A02 merged column -> elementary MOVE alphanumeric<->external refused not yet, group runs bytes; audit table of every statement/condition in 1a; messages COBCH0635/0636 found; gate resubmitted.

## Time
- 2026-12-31 07:19 → 07:32 task-investigator (13 min)
- 2026-12-31 07:33 → 07:45 feasibility-checker (12 min)
- 2026-12-31 07:59 → 08:01 feasibility-checker (2 min)
- 2026-12-31 07:45 → 07:59 task-investigator (14 min)

## Result
Loop 0 study revised after return: `studies/T1146.md` (145 lines incl. §9 feasibility record); evidence search recorded in `docs/evidence/README.md#mf-external-floating-point`, committed `c5925f95b` in t1146 (docs only, no product code). Slice 1a is this task (core data item, layout, MOVE between external float and its alphanumeric/numeric formats per pages, run/compiled/Java parity; rows DAT-151/152/153, NUM-096/097, MFL-022; 4-5 h M); slice 1b (INSPECT 90C, SORT/MERGE keys C04/A01, distinct ItemKind with rule tables, ~2-3 h) is a separate task later; slice 2 numeric use later. Site map: 151 Kind::Floating lines in 49 files of 9 crates (ir 81, description 35, runtime 15, java 12, rules 3, native 2, semantics/llvm/interp 1 each) plus kind_by_picture callers (lower.rs:3302,3324,3357, prototypes.rs:199,310, reports.rs:832, screens.rs:1032); audit table of every statement/condition in 1a. A5: 14th ItemKind forces IBM/GC pairs in rules/tests/files.rs:673 or rule work and options-dump hashes, for 1b. Evidence search found no MF page for the unsettled cases; COBCH0635/0636 (VC 11/12 messages) conflict with 40R and are noted; 40R wins per PM. Rows MFL 035-055.

## Notes for others
- Claims left empty for the study; slice 1 owner to claim the touched paths (running tasks T1145/T1202, T1268, T1188/T0007 touch some of them).
