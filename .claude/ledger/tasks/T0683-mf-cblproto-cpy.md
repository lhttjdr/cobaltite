---
id: T0683
title: Micro Focus - cblproto.cpy (piece H)
short: cblproto.cpy
state: running
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.5
actual_min: 50
progress: 100
depends: [T0679]
worktree: /home/demo/Workspaces/koopa-rs-t0683
branch: t0683
commits: [58efbbff6, 1bd2ed0a3, a9bada057, 19f76ff38, 6daf7ac44, 3b2ecb369]
updated: 2026-12-31 08:19
---

## Brief

Piece H, not sized yet: programs that COPY cblproto.cpy. Look first at what may be shipped (licence) and what the pages list.

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-31 08:19 → (open) grammar-engineer (code loop, slice A)
- 2026-12-31 07:16 → 07:38 internal-designer (22 min)
- 2026-12-31 07:48 → 08:00 internal-designer (12 min, design return 1)
- 2026-12-31 08:01 → 08:09 internal-designer (9 min, design return 2)
- 2026-12-31 08:11 → 08:16 internal-designer (7 min, design return 3)

## Log

- 2026-12-26 12:42 pm: created from the split of T0657.
- 2026-12-31 07:16 internal-designer: started; read study studies/T0683.md (cut A to E, M not S), T0657 Result, evidence ecfaad248; probe today with target/debug/cobaltite: MLF-123 still reproduces (check problem PROGRAM-ID. MYMAIN. is not known in the INPUT-OUTPUT SECTION), MLF-122 message already names --preprocess; design is slice A (MLF-120 to 123), B to E stay rows.
- 2026-12-31 07:30 internal-designer: scope settled: first standalone slice A of the cut (grammar only); bring the research rows MLF-120 to 139 and the cblproto evidence from ecfaad248; docs en, zh, ja; progress 30% (scope and probes).
- 2026-12-31 07:34 internal-designer: wrote design/program-structure.md section and design/rules-to-code.md cut and types, appended MLF-120 to 139 in design/cases/rules-to-code.tsv, evidence section in docs/evidence/micro-focus.md, guides copybooks/source-units/compatibility README in en, zh, ja; docs tests 5/5, 3/3, 3/3 green.
- 2026-12-31 07:36 internal-designer: logs selfcheck/T0683-logs/today.log (25 probes, debug binary of 2026-12-30 12:41) and rule-against-rows.log (rows MLF-120 to 123; after-change results modelled by preprocessed-empty and mymain_withid, named there); matrix 25 cells; points draft authored because T0683-points.md absent; proof whole.
- 2026-12-31 07:38 internal-designer: committed 58efbbff6 and 1bd2ed0a3 on t0683; gate design submit; state review. progress 100% = design loop handed over.

- 2026-12-31 07:48 internal-designer: design return 1 (9 findings): restricted rule with prototype %not guards and inner %notempty; trialed with patched kg via --grammars on mymain, ID division, ENV-DIV+PID, prototypes (call/program/function, with and without ID division), COPY alone, class, nested; corrected MLF-121/122/123, design table, guides (qualifiers), matrix 30 cells, points P1-P12, logs (today.log + rule-against-rows.log with fixed rule); docs tests 5/5, 3/3, 3/3.
- 2026-12-31 08:00 internal-designer: committed 19f76ff38 on t0683; proof whole; design resubmitted at gate; state review. progress 100%.
- 2026-12-31 08:09 internal-designer: design return 2 (4 findings): corrected prototype results (no-ID skipped problem; ID-DIV/FUNCTION-ID today's Copybook fallback, unchanged), added COPY before IDENTIFICATION DIVISION without PROGRAM-ID to MLF-122/matrix/guides, trialed GC --rules MF, fixed matrix cells 12 and prototypes, points P2/P4/P5/P6/P9/P12, logs with copyidproto/copyidprogt/p_id_only/funcproto/id_nopid_copy; docs 5/5 3/3 3/3; committed 6daf7ac44; proof whole; resubmitted.
- 2026-12-31 08:16 internal-designer: design return 3 (2 findings): FUNCTION-ID prototypes (with and without IDENTIFICATION DIVISION) stay compilationGroup and give the function-prototype uncertain check exit 0 / run exit 1 (not Copybook fallback); corrected design page bullet/table, MLF-123 row, matrix split cells (33 cells), P2/P5/P6/P12 and two cause lines; trialed funcproto and funcproto_noid today/fixed; docs 5/5 3/3 3/3; committed 3b2ecb369; proof whole; resubmitted.

## Result

Design loop, return 1 addressed: slice A of piece H only. Piece H is M (5-6 h) per studies/T0683.md, cut into A to E; slice A is grammar only: inside `programDefinition` the `identificationDivision` group gets a leading-COPY branch `(copyStatement)+` with `%not` guards for the call, program and function prototype paragraphs and an inner `%notempty` around the existing items; the old alternative is unchanged. So `COPY ... PROGRAM-ID. MYMAIN.` (without IDENTIFICATION DIVISION) reads MYMAIN as the program, check/lint tell only the preprocessing warning, and run/compile/java only the missing COPY text; prototypes, `COPY ... ENVIRONMENT DIVISION. PROGRAM-ID. M.`, COPY alone, a class and nested programs keep today's results (trialed with `--grammars` on a patched kg; the parser Copybook fallback is not reached).

- Design: `design/program-structure.md` (rewritten section "A COPY before the program which was not read" with the restricted rule and trials), `design/rules-to-code.md` (cut A to E, re-cut explained, MLF-139 slice filled, licence decision, 22 types, 21 groups), `design/cases/rules-to-code.tsv` (MLF-120 to MLF-123 designed for slice A; MLF-124 to MLF-139 staged).
- Evidence: `docs/evidence/micro-focus.md#mf-cblproto-copybook`.
- Guides en, zh, ja: `docs/using/copybooks.md`, `docs/using/source-units.md`, `docs/dialects/compatibility/README.md`, qualified: directly behind COPY, not after another division, not prototypes.
- Docs tests: `tools/dev/local-run.sh /home/demo/Workspaces/koopa-rs-t0683 docs`: design_cases 5/5, docs_contents 3/3, manual_pages 3/3.
- Commits: 58efbbff6, 1bd2ed0a3, a9bada057, 19f76ff38, 6daf7ac44, 3b2ecb369 in `t0683`. No product code, no tests (design loop).
- Affected: no program stops or changes result. MYMAIN shape: check/lint false problem removed (status 1 to 0), name from PROGRAM-ID; COPY before IDENTIFICATION DIVISION with or without PROGRAM-ID: one program (MYMAIN or file name), no COPY unit/SCP002/DAT010/HRLHLHPDFX01; ENV-DIV without PROGRAM-ID, ENV-DIV+PID, call/program prototypes (skipped problem without ID division; today's Copybook fallback behind ID division), FUNCTION-ID prototypes (compilationGroup, function-prototype message, with or without ID division), COPY alone, class, nested unchanged.
- Open: reviewer points file selfcheck/T0683-points.md was absent; author's corrected draft is there. Slices B to E need their own tasks (2+2+0.5+0.5 h per the study).

## Where it stands

- Committed in t0683: 58efbbff6, 1bd2ed0a3, a9bada057, 19f76ff38, 6daf7ac44, 3b2ecb369. Working tree clean.
- Ledger: matrix 30 cells, corrected points draft, design proof whole, logs today.log and rule-against-rows.log (fixed rule trialed via --grammars). Gate: design resubmitted, state review.
- Next: design-reviewer; code loop then writes the restricted grammar rule and tests for MLF-120 to MLF-123.

## Notes for others

- 2026-12-29 11:23 manual-researcher: research done, no code. Rows MLF-120 to 139 in `design/cases/rules-to-code.tsv`, types in `design/rules-to-code.md`, evidence `micro-focus.md#mf-cblproto-copybook`, commit ecfaad248 on t0997-mf-research. Neither the files of Micro Focus nor those of GCC may be shipped; an own copybook is written from the pages (22 elementary types, 21 groups). Defect seen on the way with the debug build of 2026-12-29 00:53: COPY "cblproto.cpy" before a program without preprocessing gives "1:8: not supported:  is not a program" (MLF-122), and check misreads the PROGRAM-ID behind it (MLF-123). Size: M, not S.
