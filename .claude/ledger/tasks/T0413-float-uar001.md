---
id: T0413
title: "MF: COMP-1/COMP-2 arithmetic and comparison as registered unspecified point UAR001"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 85
updated: 2026-12-25 02:57
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0413-float-uar001
branch: t0413-float-uar001
depends: none
claims: crates/cobaltite-ir/src/operands.rs (~979), crates/cobaltite-rules/unspecified/arithmetic.toml, generated Unspecified.java, interp/java tests, docs unspecified-behaviour + evidence (en/zh/ja)
---

## Brief

Today any computation with or comparison of COMP-1/COMP-2 is refused under MF (operands.rs:979) whatever NATIVE-FLOATING-POINT / MAINFRAME_FLOATING_POINT say, and the refusal is not in the unspecified registry. HRLHLPDF603 (ED 2.3) says floating-point results are by nature undefined (その性質上不定); NATIVE-FLOATING-POINT HRCDRHCDIRBD. Register UAR001: refuse (default, message with the code and pages); measured: GnuCOBOL for GC dialects only; unguaranteed: compute in IEEE binary64 (COMP-2) / binary32 (COMP-1, rounding to single after each operation) with a WARN naming the code; MAINFRAME_FLOATING_POINT (hex float) stays refused unless a page settles it. Tests: programs reaching the point at default and at unguaranteed (values and WARN), naming pages; Java the same or 'not yet' with reason. Regenerate Unspecified.java with COBALTITE_WRITE_UNSPECIFIED=1.

## Time

- 2026-12-25 02:18 → (open) runtime-engineer

## Log

- 2026-12-25 pm: created from T0409 audit (tasks/done/T0409-mf-23u2-directive-set-audit.md, Result and Notes for others).

- 2026-12-25 02:18 runtime-engineer: started; reading operands.rs, unspecified registry, MF float pages.
- 2026-12-25 02:30 runtime-engineer: pages re-read (HRLHLPDF603S005 ED 2.1, HRLHLPDF603 ED 2.3U2, HRLHLHCLANU941, HRLHLHPDF60S/HRLHLHDPF60R, HRCDRHCDIR8R, HRCDRHCDIRBD, HRLHLHCLANU038). Finding: ARITHMETIC"MF" puts every intermediate result in the 40-digit register; floating-point evaluation is told only for OSVS/VSC2. So unguaranteed = the 40-digit register (existing Forty path), NOT IEEE binary64 as the brief proposed: binary64 would contradict HRLHLPDF603S005. Float receivers rounded to nearest (HRLHLHDPF60R "always rounded"), not toward zero as MOVE.
- 2026-12-25 02:45 runtime-engineer: UAR001 in arithmetic.toml; ir can_compute_with decides (refusal text keeps old place + code; notice via Lowerer.floats_notice like UDI007); FP-ROUNDING with a float sending item rounds receivers (HRCDRHCDIR8R); HOSTARITHMETIC does not cut with a float source (HRCDRHCDIR8C); functions with COMP-1/2 args refused (HRLHLHCLANU038); runtime Floating::put_nearest; Java: float compare now follows ir ordered_with (was GC compareFloating for MF too: a defect the new path exposed), nearestDouble/nearestFloat; compile harness tolerates accepted-point warnings (run and compile tell them). Tests: interp micro_focus 170/170, java micro_focus+gnucobol+hexadecimal ok, cli unspecified+compile 5+14 ok, rules unspecified 19 ok (before last edits).

## Result

## Notes for others

- T0410 (conditions.rs): T0413 changes one line there (`number_of(rules, lowerer.floats(), a, node)`, the relation of two numbers, ~586): the free `number_of` now takes the UAR001 policy and notice sink; merge keeps both.
- Outside the first claims, needed by the point: ir statements.rs (round, compute_for, is_host_arithmetic), functions.rs, lower.rs; runtime floating.rs (put_nearest) and statements.rs (put_number); java numbers.rs, texts.rs, Cobol.java; cli tests compile.rs (accepted-point warnings) and unspecified.rs; docs compatibility README, option-effects, semantic-rules, evidence/micro-focus (en/zh/ja); rules MF-run.toml comment.
