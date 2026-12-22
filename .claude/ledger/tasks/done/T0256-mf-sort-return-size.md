---
id: T0256
title: "MF SORT-RETURN as S9(4) COMP (HRLHLHCLANU020), independent of RTNCODE-SIZE"
owner: runtime-engineer
priority: high (Pro*COBOL/MF; raised 2026-12-23 after the user asked to raise similar tasks)
size: S
estimate_h: 0.5
actual_min: 14
progress: 100
state: merged
worktree: ../koopa-rs-t0256-mf-sort-return
branch: t0256-mf-sort-return
depends: [T0246]
claims: [crates/cobaltite-ir/src/rules.rs (sort_return), crates/cobaltite-rules/rules/MF-run.toml, interp/Java SORT-RETURN tests]
evidence: [HRLHLHCLANU020 (special registers: SORT-RETURN PIC S9(4) COMP; note 5 is about RETURN-CODE only)]
commits: [6a86d738e]
updated: 2026-12-23 07:02
finished: 2026-12-23 07:02
---

## Brief

From the T0246 pre-review (tasks/T0246-…, Result > Review, item 3): HRLHLHCLANU020 lists SORT-RETURN as S9(4) COMP; Cobaltite gives it the 4-byte size of RETURN-CODE (MF-run.toml:23, ir rules.rs sort_return), and the note it cites (note 5) speaks only of RETURN-CODE. Check the page and its versions (VC/ED, SE 4.0, OC 4.1), set SORT-RETURN's size and picture per the manual in interpreter, native and Java, with tests citing the page; docs en/zh/ja.

## Time
- 2026-12-23 06:48 → 07:02 runtime-engineer (14 min)

## Log

- 2026-12-23 pm: created from the T0246 pre-review.
- 2026-12-23 06:48 runtime-engineer: started.
- 2026-12-23 06:53 runtime-engineer: HRLHLHCLANU020 in all 25 copies (VC 3.0-11.0, ED 2.1-11.0, SEE 6.0) and lrclan of NX 3.0-4.0, MFE 2.5/3.0, OC 4.1: SORT-RETURN S9(4) COMP; note 5 only on RETURN-CODE. Added ir rules.rs sort_return (MF: S9(4) COMP, Binary with TRUNC, WholeBinary without; others as RETURN-CODE). Call site is lower.rs `register` (T0276 claims lower.rs; its hunks are at 60/90/350/377/2168, mine at 921 only: 1 line, no overlap). Java already refuses SORT-RETURN (crates/cobaltite-java/tests/programs.rs:495). Tests: interp sort_return_is_s9_4_comp_hrlhlhclanu020, compile/sort-return-mf. Docs compatibility en/zh/ja. Progress 60% (code+tests+docs written, not run).

- 2026-12-23 07:00 runtime-engineer: unknown_rules refused DISPLAY SORT-RETURN only because SORT-RETURN was an Integer (COMP-5-like) register, whose DISPLAY run.display-numbers does not know (ir statements.rs:1117); as S9(4) COMP it is shown as COMP, so that line now checks "+0000". The nested-program refusal (run.sort.sort-return) stays covered by PROBE29.
- 2026-12-23 07:02 runtime-engineer: EC2 green (below); commit 6a86d738e. Progress 100% (brief steps done, tests green).

## Result

Commit 6a86d738e in t0256-mf-sort-return.
- Code: ir rules.rs `sort_return` (MF: S9(4) COMP; Binary with TRUNC, WholeBinary without; other dialects unchanged, as RETURN-CODE); ir lower.rs `register` picks it for SORT-RETURN (2 lines at 920-923; T0276 claims lower.rs, its hunks are far from there, merge should be clean).
- Native: same Place, so compiled = run; new apps/cobaltite-cli/tests/compile/sort-return-mf (+2346 / +000012346 / +0016 after 16 stops the SORT). Java: refuses SORT-RETURN already (cobaltite-java tests/programs.rs:495), unchanged.
- Tests (EC2): cobaltite-interp micro_focus 163/163 (4 ignored), micro_focus_probes 74/74, programs 2/2, gnucobol 68/68; cobaltite-rules manual_pages 15/15, files 2/2; cobaltite-cli compile compiled_programs_do_what_run_does 1/1 (not skipped); cargo check --workspace --tests: 0 warnings.
- Docs: compatibility.md en/zh/ja (bullet after RTNCODE-TYPE); MF-run.toml comment at return-code. No support level changed in the version tables.
- Behaviour change: DISPLAY SORT-RETURN for MF was refused (unknown display of the Integer register), now shows +0000 (unknown_rules updated).

## Notes for others
- 2026-12-23 06:48 pm: dispatched from main 626fdc19d.
- 2026-12-23 06:54 pm: raised to high.
- 2026-12-23 07:02 runtime-engineer: to PM: I edited crates/cobaltite-ir/src/lower.rs (2 lines in `register`, ~l.920), which T0276 claims; the call site of SORT-RETURN's size is only there. T0276's hunks are elsewhere (60/90/350/377/2168). Please check at merge.
- 2026-12-23 07:03 pm: verified 6a86d738e (all trailers); lower.rs ~920 edit accepted, check at merge with T0276; ready-to-merge.
- 2026-12-23 07:28 pm: merged in batch 214 (main d8963a744, pushed).
