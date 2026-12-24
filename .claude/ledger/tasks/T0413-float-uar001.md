---
id: T0413
title: "MF: COMP-1/COMP-2 arithmetic and comparison as registered unspecified point UAR001"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0413-float-uar001
branch: t0413-float-uar001
depends: none
claims: crates/cobaltite-ir/src/operands.rs (~979), crates/cobaltite-rules/unspecified/arithmetic.toml, generated Unspecified.java, interp/java tests, docs unspecified-behaviour + evidence (en/zh/ja)
---

## Brief

Today any computation with or comparison of COMP-1/COMP-2 is refused under MF (operands.rs:979) whatever NATIVE-FLOATING-POINT / MAINFRAME_FLOATING_POINT say, and the refusal is not in the unspecified registry. HRLHLPDF603 (ED 2.3) says floating-point results are by nature undefined (その性質上不定); NATIVE-FLOATING-POINT HRCDRHCDIRBD. Register UAR001: refuse (default, message with the code and pages); measured: GnuCOBOL for GC dialects only; unguaranteed: compute in IEEE binary64 (COMP-2) / binary32 (COMP-1, rounding to single after each operation) with a WARN naming the code; MAINFRAME_FLOATING_POINT (hex float) stays refused unless a page settles it. Tests: programs reaching the point at default and at unguaranteed (values and WARN), naming pages; Java the same or 'not yet' with reason. Regenerate Unspecified.java with COBALTITE_WRITE_UNSPECIFIED=1.

## Time

## Log

- 2026-12-25 pm: created from T0409 audit (tasks/done/T0409-mf-23u2-directive-set-audit.md, Result and Notes for others).

## Result

## Notes for others
