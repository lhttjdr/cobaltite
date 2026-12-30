---
id: T1286
title: T1223 slice 3: CASE-aware program names
short: MF CASE：程序名大小写余下部分
state: running
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1286
branch: t1286
depends: [T1223]
claims: []
progress: 60
updated: 2026-12-31 07:06
batch: 305
actual_min: 12
commits: [1cafaca6b]
---

## Brief

Third slice of T1223 (CASE-aware names): with CASE a program named in another case must be found; on main with CASE an unquoted PROGRAM-ID sub stops UCA082 for CALL "sub" and "SUB" with ON EXCEPTION, CANCEL, SET TO ENTRY, ADDRESS OF PROGRAM (tries in studies/T1150.md Checked R1); design slices for call/on exception/cancel/set/address of; base on the tree after batch 304; rows of design/cases/calls.tsv (use CALLS 1656-1662 of T1223's range).

## Log
- 2026-12-31 07:06 internal-designer: design RETURNED round 1 (13 points, gates.tsv); reopened; fixing rows ids 1785-1792, address old-state/condition/NameOfSet levels, DLI/PHC, prototype defined, item letters, matrix gaps, proof, docs list, log evidence
- 2026-12-31 06:34 internal-designer: started; read task, studies/T1150.md Checked R1, T1223 study/points/design page and post-304 branch t1223-files, selfcheck/T1223 matrix/design; no selfcheck/T1286-points.md exists (written from T1223 P1-P5/P14, reported). 10%: evidence and scope read
- 2026-12-31 06:40 internal-designer: 60%: core rule, 5 forms, prototypes, check/lint/graph, Java narrowing, rows and docs list designed; probes today/rule-against-rows/today logs run; matrix 199 lines; T1286-design.tsv and points written.
- 2026-12-31 06:46 internal-designer: 100%: design commit 1cafaca6b on t1286; docs tests local-run.sh docs green (design_cases 5, docs_contents 3, manual_pages 3); gate proof whole; gate submit T1286 design internal-designer (small:), returns 0. Handed to design-reviewer.

## Time
- 2026-12-31 06:34 → 2026-12-31 06:46 internal-designer (12 min)
- 2026-12-31 07:06 → (open) internal-designer

## Result
Design loop handed at the gate (return 0).

- Commit 1cafaca6b in t1286: design/mf-names-of-programs.md and design/mf-program-address.md rewritten for CASE name as written; design/cases/calls.tsv rows 1280-1404 corrected and CALLS-1656 to 1662 added; address PGA-073 to 076, 110, GRF-111, PRT-052 corrected; post-304 rows named in the design page (CALLS-1334, 1412, 1413, 1432, 1640, 1564, GRF-117, 120, PGA-158, 175).
- Rule: open_capitals returns None for every program; name as written (HRCDRHCDIR1R; user-guide-24; article 480 statement); UCA082 remains only NameOfSet (NOCASE + FOLD-CALL-NAME LOWER + capital in SET/ADDRESS), registry/inventory/Unspecified.java updated; check warning only NameOfSet; Java refuses accepted level only where NameOfSet exists.
- Evidence: selfcheck/T1286-matrix.tsv (199 lines), selfcheck/T1286-design.tsv (proof whole, P1-P8), selfcheck/T1286-logs/today.log and rule-against-rows.log (quoted-name equivalents and new rows 1656-1662 run with main binary; Java on quoted equivalents; compiled read: no native binary on devbox).
- Docs tests: tools/dev/local-run.sh <worktree> docs -> design_cases 5 passed, docs_contents 3 passed, manual_pages 3 passed.
- Open: selfcheck/T1286-points.md was absent; written from T1223-points P1-P5/P14 and brief for gate; PM to confirm. Rows 1412, 1413, 1432, 1640, 1564, GRF-117, 120, PGA-158, 175 and mf-file-names-of-programs.md changes apply on the tree after batch 304. No product code or docs changed in this loop (docs/ list in design page).

## Notes for others
