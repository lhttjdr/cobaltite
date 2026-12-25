---
id: T0548
title: "Core: keywords in scope keyed by rule, with the grammar fixes it needs"
owner: grammar-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0548-keywords-by-rule
branch: t0548-keywords-by-rule
depends: T0530 T0505 T0536
claims: crates/cobaltite-core/src/grammar.rs (keywords in scope), crates/cobaltite-grammars/kg/Cobol.kg (ACU DISPLAY format 4, SCREEN phrases, CLASS-CONTROL marking)
---

## Brief

Item (1) of T0530. Key the keywords in scope by rule, not by name. The two-hunk patch for grammar.rs is in the Result of tasks/T0530-core-keywords-in-scope.md.

Applying it breaks four things, each of which must be fixed at its source:
- 20 ACUCOBOL diagram sentences: DISPLAY SCREEN 80/SIZE and WINDOW SCREEN LINE/COLUMN. They need ACU DISPLAY format 4 (ACUCOBOL-GT 8.1.3 manual p. 6-152) and the SCREEN phrases.
- dialects test words_which_are_names_elsewhere: CLASS-CONTROL needs dialect marking.
- issues test accept_and_display #29.
- golden SM103A without preprocessing: the error place moves from 484:20 to 48:62, because COPY is no longer taken as a computer name. Find out which place is right per Koopa's rule (an error points at the word that is not the keyword). Report the finding to the PM before changing the expectation.

Done means:
- -p cobaltite-core, grammars, kg, parser, semantics and interp tests pass.
- COBALTITE_GOLDEN=full golden passes, plus NIST samples.
- 0 warnings.
- Docs in en/zh/ja if behaviour changes; overview regenerated if a diagram spec changes.
- T0485's workarounds removed if they are no longer needed.

Estimate: raw 4 h × factor about 0.37 ≈ 1.5 h.

## Time

## Log

- 2026-12-25 17:30 pm: created from T0530's report (item 1 held back for Cobol.kg, owned by T0505/T0536).

## Result

## Notes for others
- 2026-12-25 17:35 pm: T0505/T0536 ready-to-merge; still waits for T0530 and the batch.
- 2026-12-25 18:15 pm: note from T0530 review: move the reach_furthest doc line back (parse.rs:2300, now on seen_from_here).
- 2026-12-25 19:12 pm: dispatched from main 9aeef6825 (T0530 merged). T0540 claims the EXEC SQL part of kg; keep to the ACU/SCREEN/CLASS-CONTROL rules.
