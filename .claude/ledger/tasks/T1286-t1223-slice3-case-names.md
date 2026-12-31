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
progress: 100
updated: 2026-12-31 13:06
batch: 306
actual_min: 20
commits: [1cafaca6b, b396df470, f9eb9279c]
---

## Brief

Third slice of T1223 (CASE-aware names): with CASE a program named in another case must be found; on main with CASE an unquoted PROGRAM-ID sub stops UCA082 for CALL "sub" and "SUB" with ON EXCEPTION, CANCEL, SET TO ENTRY, ADDRESS OF PROGRAM (tries in studies/T1150.md Checked R1); design slices for call/on exception/cancel/set/address of; base on the tree after batch 304; rows of design/cases/calls.tsv (use CALLS 1656-1662 of T1223's range).

## Log
- 2026-12-31 13:06 runtime-engineer: started code loop; merged origin/main (118f80ca7, batch 305) into t1286 as 391cfe293, keeping design page and calls rows (resolved CALLS-1333/1334, GRF-111, added 1785-1792); 5%: tree ready
- 2026-12-31 07:18 internal-designer: round 2 return (4 lines) fixed in f9eb9279c: guide file-name wording (SUB exact on UNIX and Windows; CALL "sub" fails both), CALLS-1310 status 3, log lines 333/338 Java condition yes and line 309 measured output, matrix rows 263/265 today calls sub (settles capitals), prototype wording referenced==defined for MF; docs 5/5+3/3+3/3; proof whole; resubmitted
- 2026-12-31 07:12 internal-designer: round 2 done, commit b396df470: 13 points fixed (row ids 1785-1792, PGA-071/076/077/102/107, PHC-091 + post-304 DLI-213, prototype names via ProgramNames::defined, item letters via names-in-items slice, compat README 174, matrix 277 lines with platform/file-fallback/policy/prototype FOLD, proof reader lines, log outputs). docs tests 5/5+3/3+3/3 green; gate proof whole; gate submit design (small:) returns 1.
- 2026-12-31 07:06 internal-designer: design RETURNED round 1 (13 points, gates.tsv); reopened; fixing rows ids 1785-1792, address old-state/condition/NameOfSet levels, DLI/PHC, prototype defined, item letters, matrix gaps, proof, docs list, log evidence
- 2026-12-31 06:34 internal-designer: started; read task, studies/T1150.md Checked R1, T1223 study/points/design page and post-304 branch t1223-files, selfcheck/T1223 matrix/design; no selfcheck/T1286-points.md exists (written from T1223 P1-P5/P14, reported). 10%: evidence and scope read
- 2026-12-31 06:40 internal-designer: 60%: core rule, 5 forms, prototypes, check/lint/graph, Java narrowing, rows and docs list designed; probes today/rule-against-rows/today logs run; matrix 199 lines; T1286-design.tsv and points written.
- 2026-12-31 06:46 internal-designer: 100%: design commit 1cafaca6b on t1286; docs tests local-run.sh docs green (design_cases 5, docs_contents 3, manual_pages 3); gate proof whole; gate submit T1286 design internal-designer (small:), returns 0. Handed to design-reviewer.

## Time
- 2026-12-31 13:06 → (open) runtime-engineer
- 2026-12-31 06:34 → 2026-12-31 06:46 internal-designer (12 min)
- 2026-12-31 07:06 → 2026-12-31 07:12 internal-designer (6 min)
- 2026-12-31 07:17 → 2026-12-31 07:18 internal-designer (2 min)

## Result
Design loop handed at the gate (round 1 return 0; round 2 submit returns 1).

- Commits 1cafaca6b and b396df470 in t1286: design/mf-names-of-programs.md and design/mf-program-address.md rewritten for CASE name as written; design/cases/calls.tsv rows 1280-1404 corrected and CALLS-1785 to 1792 added (round 2); address PGA-071, 073 to 077, 102, 107, 110, GRF-111, PRT-052, PHC-091 corrected; post-304 rows named in the design page (CALLS-1334, 1412, 1413, 1432, 1640, 1564, DLI-213, GRF-117, 120, PGA-158, 175, item rows).
- Rule: open_capitals returns None for every program; name as written (HRCDRHCDIR1R; user-guide-24; article 480 statement); UCA082 remains only NameOfSet (NOCASE + FOLD-CALL-NAME LOWER + capital in SET/ADDRESS), registry/inventory/Unspecified.java updated; check warning only NameOfSet; Java refuses accepted level only where NameOfSet exists.
- Evidence: selfcheck/T1286-matrix.tsv (277 lines), selfcheck/T1286-design.tsv (proof whole, P1-P8), selfcheck/T1286-logs/today.log and rule-against-rows.log (quoted-name equivalents and new rows 1785-1792 run with main binary; Java on quoted equivalents; compiled read: no native binary on devbox).
- Docs tests: tools/dev/local-run.sh <worktree> docs -> design_cases 5 passed, docs_contents 3 passed, manual_pages 3 passed.
- Open: selfcheck/T1286-points.md was absent; written from T1223-points P1-P5/P14 and brief for gate; PM to confirm. Round 2 fixed the 13 review points: row ids 1785-1792 (1656-1662 belong to post-304 T1223 slice 2), DLI-213/post-304 rows and PHC-091, prototype name ProgramNames::defined, address NameOfSet levels and condition Java, item letters known via names-in-items slice, compatibility README 174, matrix platform/file-fallback/policy/prototype FOLD, proof reader lines, log output. No product code or docs changed in this loop (docs/ list in design page).

## Notes for others
