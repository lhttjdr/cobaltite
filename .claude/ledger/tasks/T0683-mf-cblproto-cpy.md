---
id: T0683
title: Micro Focus - cblproto.cpy (piece H)
short: cblproto.cpy
state: review
priority: high
owner: internal-designer
size: S
estimate_h: 0.5
actual_min: 22
progress: 100
depends: [T0679]
worktree: /home/demo/Workspaces/koopa-rs-t0683
branch: t0683
commits: [58efbbff6, 1bd2ed0a3, a9bada057]
updated: 2026-12-31 07:38
---

## Brief

Piece H, not sized yet: programs that COPY cblproto.cpy. Look first at what may be shipped (licence) and what the pages list.

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-31 07:16 → 07:38 internal-designer (22 min)

## Log

- 2026-12-26 12:42 pm: created from the split of T0657.
- 2026-12-31 07:16 internal-designer: started; read study studies/T0683.md (cut A to E, M not S), T0657 Result, evidence ecfaad248; probe today with target/debug/cobaltite: MLF-123 still reproduces (check problem PROGRAM-ID. MYMAIN. is not known in the INPUT-OUTPUT SECTION), MLF-122 message already names --preprocess; design is slice A (MLF-120 to 123), B to E stay rows.
- 2026-12-31 07:30 internal-designer: scope settled: first standalone slice A of the cut (grammar only); bring the research rows MLF-120 to 139 and the cblproto evidence from ecfaad248; docs en, zh, ja; progress 30% (scope and probes).
- 2026-12-31 07:34 internal-designer: wrote design/program-structure.md section and design/rules-to-code.md cut and types, appended MLF-120 to 139 in design/cases/rules-to-code.tsv, evidence section in docs/evidence/micro-focus.md, guides copybooks/source-units/compatibility README in en, zh, ja; docs tests 5/5, 3/3, 3/3 green.
- 2026-12-31 07:36 internal-designer: logs selfcheck/T0683-logs/today.log (25 probes, debug binary of 2026-12-30 12:41) and rule-against-rows.log (rows MLF-120 to 123; after-change results modelled by preprocessed-empty and mymain_withid, named there); matrix 25 cells; points draft authored because T0683-points.md absent; proof whole.
- 2026-12-31 07:38 internal-designer: committed 58efbbff6 and 1bd2ed0a3 on t0683; gate design submit; state review. progress 100% = design loop handed over.

## Result

Design loop handed over for slice A of piece H only. Piece H is M (5-6 h) per studies/T0683.md, cut into A to E; slice A is standalone and grammar only (size S): `(copyStatement)*` at the start of the `identificationDivision` group in `programDefinition` (Cobol.kg), so a COPY before the program which is not read gives a program whose PROGRAM-ID is its name, no skipped problem in check/lint, and only the missing COPY refusal in run/compile/java.

- Design: `design/program-structure.md` (new section "A COPY before the program which was not read"), `design/rules-to-code.md` (cut A to E, licence decision, 22 types, 21 groups), `design/cases/rules-to-code.tsv` (MLF-120 to MLF-123 designed for slice A; MLF-124 to MLF-139 staged for B to E).
- Evidence: `docs/evidence/micro-focus.md#mf-cblproto-copybook`.
- Guides en, zh, ja: `docs/using/copybooks.md`, `docs/using/source-units.md`, `docs/dialects/compatibility/README.md`.
- Docs tests: `tools/dev/local-run.sh /home/demo/Workspaces/koopa-rs-t0683 docs`: design_cases 5/5, docs_contents 3/3, manual_pages 3/3.
- Commits: 58efbbff6, 1bd2ed0a3, a9bada057 in `t0683`. No product code, no tests (design loop).
- Affected: no program stops or changes result. A program with a COPY not read before a program's PROGRAM-ID stops being reported by check/lint as a syntax problem (status 1 to 0) and takes its PROGRAM-ID as its name in analyze/graph/export; run/compile/java keep refusing it at the COPY.
- Open: reviewer points file selfcheck/T0683-points.md was absent; a draft derived from the study is there and needs the reviewer. Slices B to E need their own tasks (2+2+0.5+0.5 h per the study); `studies/T0683.md` already holds the cut.

## Where it stands

- Committed in t0683: 58efbbff6 (design pages, rows, evidence, guides en/zh/ja), 1bd2ed0a3 (row MLF-121 facts, design table), a9bada057 (lowering paths named). Working tree clean.
- Ledger: matrix, points draft, design proof and logs under `.claude/ledger/selfcheck/T0683-*` (not committed by this task). Gate: design submitted, state review.
- Next: design-reviewer. If returned, correct design/rows/guides; code loop then writes the grammar change and tests for MLF-120 to MLF-123.

## Notes for others

- 2026-12-29 11:23 manual-researcher: research done, no code. Rows MLF-120 to 139 in `design/cases/rules-to-code.tsv`, types in `design/rules-to-code.md`, evidence `micro-focus.md#mf-cblproto-copybook`, commit ecfaad248 on t0997-mf-research. Neither the files of Micro Focus nor those of GCC may be shipped; an own copybook is written from the pages (22 elementary types, 21 groups). Defect seen on the way with the debug build of 2026-12-29 00:53: COPY "cblproto.cpy" before a program without preprocessing gives "1:8: not supported:  is not a program" (MLF-122), and check misreads the PROGRAM-ID behind it (MLF-123). Size: M, not S.
