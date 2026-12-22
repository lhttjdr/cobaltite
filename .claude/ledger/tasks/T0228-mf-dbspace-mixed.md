---
id: T0228
title: MF DBSPACE"MIXED" (HRCDRHCDIR2J): SPACE comparisons in interp, LLVM and Java
owner: runtime-engineer
priority: 1
size: S
estimate_h: 1.0
actual_min: 0
progress: 45
started: 2026-12-22 23:07
state: running
worktree: ../koopa-rs-t0228-mf-dbspace-mixed
branch: t0228-mf-dbspace-mixed
depends: [T0217]
claims: [interp/llvm/java comparison of SPACE figurative]
evidence: [tasks/T0217-mf-directives-b3-late-initial.md Result (what is left and why); tasks/done/T0198-*.md, T0199-*.md audit rows]
commits: []
updated: 2026-12-22 23:23
---

## Brief

Left over from T0217. New SPACE comparisons in all three back ends (Java by its own implementation, cross-checked); EBCDIC stays refused.

## Time
- 2026-12-22 23:07 → (open) runtime-engineer

## Log

- 2026-12-22 pm: created from T0217 Open.
- 2026-12-22 23:07 runtime-engineer: started; read HRCDRHCDIR2J (VC 11.0 ja), T0217 Result, T0199 audit row.
- 2026-12-22 23:23 runtime-engineer: design: runtime `compare_mixed` (Mixed{space, defined}); IR `Condition::MixedTexts` from `Lowerer::texts`, defined only for =/NOT = in IF/EVALUATE/PERFORM UNTIL of data items (alnum, PIC G/N) with SPACE or each other; elsewhere (literals, SEARCH, level 88, ordering) a result that differs from the general rule is a run-time fault (Fault::MixedSpaces); CHARSET"EBCDIC" and DBSPACE-setting directives after MIXED refused in options.rs. Runtime, IR, interp, LLVM (`cbl_compare_mixed`), Java (`Cobol.compareMixed`) written. Progress 45 (code of 5 parts done; tests, docs left). Size: S looks like M; remaining ~1.5 h.

## Result

## Notes for others
- 2026-12-22 pm: also add a Java and LLVM test of the MF RWHARDPAGE output (T0217 delta review: only interp hard_pages_of_micro_focus covers it).
- 2026-12-22 23:07 pm: dispatched (box down). Shares options.rs with the other task only by separate entries.
