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
actual_min: 25
progress: 10
updated: 2026-12-31 07:45
---

## Brief

Cause E of studies/T1108.md (DAT-152, 153).

## Log
- 2026-12-31 07:19 task-investigator: started loop 0; read T1108 cause E, task file, pages HRLHLHPDF40G/40R/A02/60H/90C/C04, existing binary tried on DAT-152/153, NUM-096/097.
- 2026-12-31 07:30 task-investigator: studies/T1146.md written (121 lines); gate study submitted to feasibility-checker; progress 10% = loop 0 of 4 (study file and gate).
- 2026-12-31 07:32 task-investigator: PM decisions applied to studies/T1146.md (120 lines): 40R later wins VALUE allowed; unsettled stays refused "not yet" (guide); MF-only gate; JUSTIFIED refused; distinct ItemKind external float; cut slice 1 core 4 h M only, slice 2 separate; row ids MFL 035-055; gate resubmitted.
- 2026-12-31 07:45 feasibility-checker: study RETURNED; Checked in studies/T1146.md §9: A1/A3/A4/A6/A7 proved, A8 proved for valid used items; A2 refuted as stated (151 Kind::Floating lines in 49 files/9 crates incl. 35 in cobaltite-description unnamed; wildcard arms not found by compiler; Java second implementation; missing kind_by_picture callers ir/reports.rs:832, prototypes.rs:199,310, screens.rs:1032); A5 refuted as stated (Pairs 13x13; files.rs:673 requires IBM/GC pairs Some; probe.rs picture; options dump hashes); A9 open (evidence search not done; every unsettled/unhandled statement needs a refusal place); A02 move-table merged header question; 4 h M too low, split 1a/1b or L 6-8 h.

## Time
- 2026-12-31 07:19 → 07:32 task-investigator (13 min)
- 2026-12-31 07:33 → 07:45 feasibility-checker (12 min)

## Result
Loop 0 study: `studies/T1146.md`. No commits, no product code. Pages: HRLHLHPDF40G/401IMG, 40R (contradicts 40G on VALUE), A02, 60H, 90C, C04, A01, C01, 801, 80D, 45F005, 40M, 40Q, C0G, CLANU036/034; old HP MPE/iX 5.0 INITIALIZE and Object COBOL 4.1 prwrit. Today: one refusal at `crates/cobaltite-ir/src/lower.rs:3412` ("not supported: A has the picture …"), tried run/java/compile/ir/check --json --for on DAT-152/153, NUM-096/097, DAT-151, LENGTH, JUSTIFIED, redefines and unused; layout/flow/uses/lint/analyze accept. PM decisions recorded in section 8: 40R later wins (VALUE allowed for MF); unsettled cases stay refused as "not yet" (unregistered, guide); MF-only gate; JUSTIFIED refused; distinct ItemKind for check/lint; cut slice 1 core only (4 h, M), slice 2 separate later; row ids MFL 035-055.

## Notes for others
- Claims left empty for the study; slice 1 owner to claim the touched paths (running tasks T1145/T1202, T1268, T1188/T0007 touch some of them).
