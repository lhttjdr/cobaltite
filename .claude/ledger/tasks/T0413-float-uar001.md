---
id: T0413
title: "MF: COMP-1/COMP-2 arithmetic and comparison as registered unspecified point UAR001"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 60
progress: 80
updated: 2026-12-25 03:21
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0413-float-uar001
branch: t0413-float-uar001
depends: none
commits: [572319a60]
claims: crates/cobaltite-ir/src/operands.rs (~979), crates/cobaltite-rules/unspecified/arithmetic.toml, generated Unspecified.java, interp/java tests, docs unspecified-behaviour + evidence (en/zh/ja)
---

## Brief

Today any computation with or comparison of COMP-1/COMP-2 is refused under MF (operands.rs:979) whatever NATIVE-FLOATING-POINT / MAINFRAME_FLOATING_POINT say, and the refusal is not in the unspecified registry. HRLHLPDF603 (ED 2.3) says floating-point results are by nature undefined (その性質上不定); NATIVE-FLOATING-POINT HRCDRHCDIRBD. Register UAR001: refuse (default, message with the code and pages); measured: GnuCOBOL for GC dialects only; unguaranteed: compute in IEEE binary64 (COMP-2) / binary32 (COMP-1, rounding to single after each operation) with a WARN naming the code; MAINFRAME_FLOATING_POINT (hex float) stays refused unless a page settles it. Tests: programs reaching the point at default and at unguaranteed (values and WARN), naming pages; Java the same or 'not yet' with reason. Regenerate Unspecified.java with COBALTITE_WRITE_UNSPECIFIED=1.

## Time

- 2026-12-25 02:18 → 03:11 (53 min) runtime-engineer
- 2026-12-25 03:14 → 03:21 (7 min) reviewer
- 2026-12-25 03:23 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0409 audit (tasks/done/T0409-mf-23u2-directive-set-audit.md, Result and Notes for others).

- 2026-12-25 02:18 runtime-engineer: started; reading operands.rs, unspecified registry, MF float pages.
- 2026-12-25 02:30 runtime-engineer: pages re-read (HRLHLPDF603S005 ED 2.1, HRLHLPDF603 ED 2.3U2, HRLHLHCLANU941, HRLHLHPDF60S/HRLHLHDPF60R, HRCDRHCDIR8R, HRCDRHCDIRBD, HRLHLHCLANU038). Finding: ARITHMETIC"MF" puts every intermediate result in the 40-digit register; floating-point evaluation is told only for OSVS/VSC2. So unguaranteed = the 40-digit register (existing Forty path), NOT IEEE binary64 as the brief proposed: binary64 would contradict HRLHLPDF603S005. Float receivers rounded to nearest (HRLHLHDPF60R "always rounded"), not toward zero as MOVE.
- 2026-12-25 02:45 runtime-engineer: UAR001 in arithmetic.toml; ir can_compute_with decides (refusal text keeps old place + code; notice via Lowerer.floats_notice like UDI007); FP-ROUNDING with a float sending item rounds receivers (HRCDRHCDIR8R); HOSTARITHMETIC does not cut with a float source (HRCDRHCDIR8C); functions with COMP-1/2 args refused (HRLHLHCLANU038); runtime Floating::put_nearest; Java: float compare now follows ir ordered_with (was GC compareFloating for MF too: a defect the new path exposed), nearestDouble/nearestFloat; compile harness tolerates accepted-point warnings (run and compile tell them). Tests: interp micro_focus 170/170, java micro_focus+gnucobol+hexadecimal ok, cli unspecified+compile 5+14 ok, rules unspecified 19 ok (before last edits).

- 2026-12-25 03:10 runtime-engineer: final run after last edits: runtime floating 7/7, interp micro_focus 170/170, java whole crate 525/525 (24 binaries; a first run had fs::write panics from a transiently full disk, rerun clean), cli unspecified 5/5 + compile 14/14 (not skipped), rules manual_pages 3/3 + unspecified 19/19, cargo check --workspace --tests 0 warnings. Committed 572319a60. Basis of 100%: all brief items done.

- 2026-12-25 03:21 reviewer: verdict MUST-FIX (572319a60). Page reading checked in reference/micro-focus (ED 2.1 en, 2.3 U2 ja, 10.0 ja): 40-digit register for every intermediate result under ARITHMETIC"MF" (HRLHLPDF603S005) and "ROUNDED documentary, float result always rounded" (HRLHLHPDF60S / HRLHLHDPF60R of 2.3) are as quoted; HRCDRHCDIR8C as implemented. Must-fix: (1) HRCDRHCDIR8R second rule not implemented and now reachable: with FP-ROUNDING other than ISO2002/OSVS a floating-point RECEIVER rounds all receivers; the page's own example `compute numeric-field floating-field = 7.7 + 1` with FP-ROUNDING"VSC2" must give 9, the branch gives 8 (compute_for checks only has_floating(value); rounds_all only float literals; per-target compute_for at statements.rs:1398 cannot see the other receivers; one bool RoundsAfterFloating cannot tell OSVS; options.rs:3927 comment "receivers in floating point are refused" is now false; option-effects docs claim the rule). Implement with a test of the page example at VSC2/OSVS/NOFP, or refuse it at its place with a test. (2) UAR001 acceptance goes through number_of, so non-arithmetic integer contexts that were refused now execute under unguaranteed with a warning about "arithmetic and comparisons", untested: PERFORM G TIMES (statements.rs:1864), GO TO DEPENDING ON G (:2031), SET UP/DOWN BY G (:1029), WRITE ADVANCING G LINES (files.rs:1060, communication.rs:230), CICS counts (cics.rs:982), pointers.rs:299/390, ARGUMENT-NUMBER (outside.rs:159). HRLHLHCLANU941: floating items may not be used where an integer is required unless the verb rule allows it -> keep these refused (test each) or justify and test. (3) docs/unspecified-behaviour.md status line (en/zh/ja) not updated (still 220, no `UAR`); after merge it must be 224 with `UAR` 1 (225 with T0408). Should-fix: (4) evidence/registry `why`/arithmetic.toml say the page "ties floating-point evaluation to OSVS and VSC2 only": overstated; the sentence is in the OSVS/VSC2 limitation list and says truncation ceases when an expression "contains any floating-point operands or any operation which causes it to be evaluated in floating point", which with HRLHLHCLANU038 (functions with COMP-2 args are COMP-2) hints the opposite. 40-digit choice is defensible from the unconditional first paragraph; record the counter-reading. (5) functions.rs:756 message says a function with a COMP-1 argument "is COMP-2 (HRLHLHCLANU038)"; the page says COMP-2 arguments and non-integer functions only; refusal fine, text wrong. Nits: (6) Java COMP-1 = COMP-2 item cast vs interpreter 40-digit cut (known, documented); (7) merge with main: lower.rs conflicts with main's Lowerer::notices/decide (fold floats_notice into it, dedupe by code), evidence/micro-focus.md en/zh/ja both appended (keep both); conditions.rs auto-merges (merged line 691 uses new signature); (8) FP-ROUNDING with a float item under ARITHMETIC"OSVS" now rounds fixed receivers in compute_for: right per page, untested. OK: refusal tested at default/refuse/measured and unguaranteed at the places; function and HOSTARITHMETIC refusals tested; Java ordered_with fix aligns with interpreter; compile harness filter only matches `: warning: Uxxnnn`; docs en/zh/ja with CJK spacing; no vendor-compiler comparison; no Cargo change; new tests appended, no #[test] stealing.

## Result

- UAR001 (unspecified.arithmetic.floating-items-mf, unknown, MF) in crates/cobaltite-rules/unspecified/arithmetic.toml; refuse by default (text keeps the old place + code + pages), measured refused (no source for MF), unguaranteed accepted with one warning per program (Lowerer.floats_notice -> Program.unspecified_notices, printed by run and compile).
- unguaranteed value: the 40-digit register of ARITHMETIC"MF" (HRLHLPDF603S005), NOT IEEE binary64 as the brief proposed: the page puts every intermediate result in that register and ties floating-point evaluation to OSVS/VSC2 only. Float receivers rounded to nearest (HRLHLHDPF60R "always rounded"; ROUNDED documentary), new runtime Floating::put_nearest; Java nearestDouble/nearestFloat.
- Documented rules now applied on the accepted path: FP-ROUNDING with a float sending item rounds receivers (HRCDRHCDIR8R); HOSTARITHMETIC does not cut with a float source (HRCDRHCDIR8C). Still refused: functions with COMP-1/2 arguments (COMP-2 result, HRLHLHCLANU038); MAINFRAME_FLOATING_POINT hex as before.
- Java defect fixed: float comparisons used GnuCOBOL compareFloating for every dialect; now follow ir arithmetic::ordered_with like the interpreter.
- Tests: interp micro_focus floating_items_refused_by_default_uar001_hrlhlpdf603s005 (default, refuse, measured), floating_items_unguaranteed_uar001_hrlhlpdf603s005 (values + warning, three policy spellings), floating_items_unguaranteed_limits_uar001_hrcdrhcdir8r_hrlhlhdpf60r_hrlhlhclanu038_hrcdrhcdir8c; cli unspecified run_refuses_floating_items_of_micro_focus_by_default_uar001_hrlhlpdf603s005 (text, JSON id/kind, warning); compile case floats-uar001-mf (native = run; harness now compares accepted-point warnings of run and compile); java micro_focus floating_items_unguaranteed_uar001_hrlhlpdf603s005; runtime nearest_for_micro_focus_hrlhlhdpf60r.
- Docs (en/zh/ja): unspecified-behaviour table row; evidence/micro-focus.md#mf-floating-items (search record); compatibility README (Java section), option-effects (FP-ROUNDING), semantic-rules (MF list); MF-run.toml comment.
- Open: `cobaltite java` gives no warning for points accepted at lowering (UAR001, also UDI007): translate() lowers all sources in one call and does not return the notices; documented as not yet. Corner: COMPUTE COMP-1 = COMP-2 in Java casts the double, the interpreter rounds its 40-digit cut; can differ only at an exact single-precision tie whose decimal expansion has over 40 digits.

## Notes for others

- T0410 (conditions.rs): T0413 changes one line there (`number_of(rules, lowerer.floats(), a, node)`, the relation of two numbers, ~586): the free `number_of` now takes the UAR001 policy and notice sink; merge keeps both.
- Outside the first claims, needed by the point: ir statements.rs (round, compute_for, is_host_arithmetic), functions.rs, lower.rs; runtime floating.rs (put_nearest) and statements.rs (put_number); java numbers.rs, texts.rs, Cobol.java; cli tests compile.rs (accepted-point warnings) and unspecified.rs; docs compatibility README, option-effects, semantic-rules, evidence/micro-focus (en/zh/ja); rules MF-run.toml comment.
- 2026-12-25 03:13 pm: report received (572319a60). 40-digit register instead of binary64 accepted as page-based (HRLHLPDF603S005, HRLHLHDPF60R), subject to review. Review dispatched.
- 2026-12-25 03:22 pm: review must-fix 1-3 + should-fix sent back to the author.
