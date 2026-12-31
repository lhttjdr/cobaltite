---
id: T0683
title: Micro Focus - cblproto.cpy (piece H)
short: cblproto.cpy
state: merged
priority: high
owner: grammar-engineer
size: S
estimate_h: 0.5
actual_min: 121
progress: 100
batch: 306
depends: [T0679]
worktree: /home/demo/Workspaces/koopa-rs-t0683
branch: t0683
commits: [58efbbff6, 1bd2ed0a3, a9bada057, 19f76ff38, 6daf7ac44, 3b2ecb369, 684db70a3, 2279cec3b]
updated: 2026-12-31 18:02
kind: code
phases: [study, design, code, unit]
---

## Brief

Piece H, not sized yet: programs that COPY cblproto.cpy. Look first at what may be shipped (licence) and what the pages list.

Evidence, files and page IDs: tasks/T0657-mf-program-prototypes-callconv.md, Result. Points P1 to P8 are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-31 08:19 → 09:13 grammar-engineer (54 min, code loop slice A)
- 2026-12-31 09:16 → 09:33 grammar-engineer (17 min, unit loop slice A)
- 2026-12-31 07:16 → 07:38 internal-designer (22 min)
- 2026-12-31 07:48 → 08:00 internal-designer (12 min, design return 1)
- 2026-12-31 08:01 → 08:09 internal-designer (9 min, design return 2)
- 2026-12-31 08:11 → 08:16 internal-designer (7 min, design return 3)

## Log

- 2026-12-31 18:02 pushed with delivery 306 (main 73113778d).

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
- 2026-12-31 08:22 grammar-engineer: code loop started; Cobol.kg programDefinition leading-COPY branch with %not guards (call/program/function prototype) and inner %notempty; copy_before_program.rs with one test per row MLF-120..123; 4/4 green; suites grammars/parser/semantics/interp/guide_copybooks/guide_source_units/rules docs tests green (docs 5/5, 3/3, 3/3); rows moved from rules-to-code.tsv to program-structure.tsv; design pages updated.
- 2026-12-31 08:54 grammar-engineer: committed 684db70a3 on t0683.
- 2026-12-31 09:12 grammar-engineer: golden full green (koopa 1/1, koopa_free 1/1, cobol85 510/510, cobol85_pp 459/459, 0 differ, no Skipped); precheck of 684db70a3 against 3355bb4ed ok 491 s (commit, text, check, clippy, rules 46 passed, results 52374 programs no change by this branch, tests copy_before_program 4 passed); logs installed in selfcheck/T0683-logs/{tests,suites,unit,golden,precheck}.log; proof whole; progress 100%.
- 2026-12-31 09:16 grammar-engineer: code passed (684db70a3); addressed nit MLF-121 row duplicate check --json in 2279cec3b.
- 2026-12-31 09:33 grammar-engineer: unit loop on final commit 2279cec3b in pool: copy_before_program 4/4 + guide_copybooks 8/8 + guide_source_units 4/4; cobaltite-grammars/parser/semantics/interp 113 test binaries 0 failed; golden full 3/3 (koopa 1/1, koopa_free 1/1, cobol85 510/510, cobol85_pp 459/459, 0 differ, no Skipped); precheck 2279cec3b vs 3355bb4ed ok 404 s (commit/text/check/clippy/rules/results/tests ok, copy_before_program 4 passed). Distinct logs installed: tests.log, suites.log, unit.log, golden.log, precheck.log; code-loop logs preserved as code-*.log. gate unit submit; state review; progress 100%.

## Result

Slice A code loop, from the passed design 3b2ecb369: `crates/cobaltite-grammars/kg/Cobol.kg`, `programDefinition`, `identificationDivision` group gets the leading-COPY branch `(copyStatement)+` with `%not` guards for `callPrototypeIdParagraph`, `programPrototypeIdParagraph`, `functionPrototypeIdParagraph` (optional `[(ID | IDENTIFICATION) DIVISION .]` header) and an inner `%notempty` around the existing items; the old `%notempty ( <items> )` alternative is unchanged; no dialect mark. The rule is exactly the design's, comment names HHCLCHCALL17 and HRLHLHPDFX01. Product code changed: only that grammar rule.

- Tests: `apps/cobaltite-cli/tests/copy_before_program.rs`, one test per row, named in `design/cases/program-structure.tsv` rows MLF-120 to MLF-123 (moved there from rules-to-code.tsv): `copy_before_program_is_read_mlf_120`, `program_id_behind_unread_copy_mlf_121`, `copy_before_identification_division_mlf_122`, `other_shapes_keep_their_result_mlf_123`; 4 passed. Covers check, lint, check --json, check --for run,compile,java, analyze/graph, export/missing-copybooks.csv, run, compile, java, format, parse root, free format, two COPYs, directive/comment, dialects GC/IBM/--rules MF, --preprocess found/missing, expand=false, prototypes (no ID division, behind ID division, FUNCTION-ID with/without ID division), COPY alone, class, nested, REPLACE, no COPY, COPY inside.
- Suites: `-p cobaltite-grammars -p cobaltite-parser -p cobaltite-semantics -p cobaltite-interp` green (114 test binaries, 0 failed); `-p cobaltite-cli --test copy_before_program --test guide_copybooks --test guide_source_units` green; `-p cobaltite-rules --test docs_contents --test manual_pages --test design_cases` green (46 passed).
- Golden: `COBALTITE_GOLDEN=full cargo test --locked --release --no-fail-fast -p cobaltite-cli --test golden -- --nocapture` -> 3 passed; koopa 1/1, koopa_free 1/1, cobol85 510/510, cobol85_pp 459/459, 0 differ, no Skipped.
- Unit loop (final commit 2279cec3b): `cargo test --locked --no-fail-fast -p cobaltite-cli --test copy_before_program --test guide_copybooks --test guide_source_units` -> copy_before_program 4/4, guide_copybooks 8/8, guide_source_units 4/4; `-p cobaltite-grammars -p cobaltite-parser -p cobaltite-semantics -p cobaltite-interp` -> 113 binaries, 0 failed; golden full release -> 3 passed (koopa 1/1, koopa_free 1/1, cobol85 510/510, cobol85_pp 459/459, 0 differ, no Skipped); `tools/dev/precheck.sh` -> ok 404 s (commit/text/check/clippy/rules/results/tests ok, copy_before_program 4 passed). Nit fixed in 2279cec3b: MLF-121 row lists check --json once.
- Precheck (code commit 684db70a3, base main 3355bb4ed): ok 491 s; commit ok, text ok, check ok, clippy ok, rules ok (46 passed), results ok (52374 programs, none changed by this branch), tests ok (copy_before_program 4 passed).
- Docs: design/program-structure.md section updated (tests link, before/now wording, rows link to cases/program-structure.tsv), design/rules-to-code.md cut table notes slice A rows in program-structure; docs/using/copybooks.md, source-units.md and docs/dialects/compatibility/README.md en/zh/ja from design loop remain accurate and pass guide/docs tests; no task ids or history.
- Affected: MYMAIN shape (COPY then PROGRAM-ID without IDENTIFICATION DIVISION): check/lint skipped problem removed (status 1 to 0), program named MYMAIN in check/analyze/graph/export, format unchanged (0 not formatted), check --for refused 1 withheld 0, run/compile/java only the missing-COPY line. COPY before IDENTIFICATION DIVISION with or without PROGRAM-ID: one program (MYMAIN or file name), check/lint only preprocessing (no SCP002/DAT010/HRLHLHPDFX01), run/compile/java only missing-COPY line. Unchanged: ENV-DIV without PROGRAM-ID, ENV-DIV+PID (HRLHLHPDF101), DATA/SPECIAL-NAMES, call/program prototypes (no-ID skipped problem; behind ID division Copybook fallback/M or HRLHLHPDF601 alone), FUNCTION-ID prototypes (compilationGroup, function-prototype message, with/without ID division), COPY alone (sentences-alone refusal), class (COPY under identificationDivision), nested, REPLACE, no COPY, COPY inside. No program stops or changes result (three_ways results unchanged for this branch). Guide pages docs/using/copybooks.md and docs/using/source-units.md (en/zh/ja) tell who is affected and the message; compatibility README updated.
- Open: slices B to E (rows MLF-124 to MLF-139) need their own tasks; plans are in design/rules-to-code.md.
- Skills: evidence pages cited in tests: HHCLCHCALL17 (ED 7.0 en), HRLHLHPDFX01/HRLHLHPDF101 (ED 2.1 en); no new refusal added.

## Where it stands

- Committed in t0683: 58efbbff6, 1bd2ed0a3, a9bada057, 19f76ff38, 6daf7ac44, 3b2ecb369 (design), 684db70a3 (code, tests, design table and page updates), 2279cec3b (MLF-121 row nit). Working tree clean.
- Ledger: selfcheck/T0683-code.tsv proof whole (P1..P12), selfcheck/T0683-points.md, matrix 33 cells, logs for code loop (code-*.log) and unit loop (tests, suites, unit, golden, precheck.log) in selfcheck/T0683-logs/. Gate: design and code passed, unit submitted.
- Next: unit-reviewer.

## Notes for others

- 2026-12-29 11:23 manual-researcher: research done, no code. Rows MLF-120 to 139 in `design/cases/rules-to-code.tsv`, types in `design/rules-to-code.md`, evidence `micro-focus.md#mf-cblproto-copybook`, commit ecfaad248 on t0997-mf-research. Neither the files of Micro Focus nor those of GCC may be shipped; an own copybook is written from the pages (22 elementary types, 21 groups). Defect seen on the way with the debug build of 2026-12-29 00:53: COPY "cblproto.cpy" before a program without preprocessing gives "1:8: not supported:  is not a program" (MLF-122), and check misreads the PROGRAM-ID behind it (MLF-123). Size: M, not S.
