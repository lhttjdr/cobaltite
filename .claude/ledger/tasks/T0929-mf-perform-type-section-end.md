---
id: T0929
title: Micro Focus - PERFORM-TYPE: the end of a section by release (2.1 to 4.0 against 5.0 and later), and the types without a row
short: MF PERFORM-TYPE 节末尾规则
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0929-perform-type
branch: (detached, on 0e4cf519f)
depends: [T0927]
claims: []
size: S
estimate_h: 3
progress: 70
---

## Brief
"Review 1" of T0899, point 10. For OSVS and those like it the end of a section is "the same point" as the end of its last paragraph in Server Express 4.0 and in ED / VC 2.1 to 4.0, and "a separate point" in Server Express 4.0 SP2 and ED / VC 5.0 to 11.0. We take it as separate everywhere: `perform_type_ends_of_sections_hrcdrhcdir53` (micro_focus_dialects.rs:305) has VC 2.1, 3.0 and 4.0 so, against their Japanese pages. Read the pages of every edition again (a translation may be at fault), then the rule by release; rows for OS390, VSC2 and a third PERFORM with the same end; Java refuses every type but MF.

## Cases

## Time
- 2026-12-29 10:43 → (open) runtime-engineer (compile and test)
- 2026-12-29 10:27 → 10:33 runtime-engineer (code only, no machine until about 11:40)

## Log
- 10:32 research commit taken in (d80541fee, README conflict: only its row), code, tests and docs written, not compiled: COBOL370 from 3.0, OS390 from 2.1; MPT rows as 34 programs in directive_cases.txt (new line `--- release`). The old binary fails exactly the rows of MPT-014 to 017.

## Result

Code, tests and docs are written and not compiled; waits for a machine. Patches: ~/.cobaltite/patches/batch294/t0929-research.patch, then t0929-uncommitted.patch. To run: rules (all, options hashes), interp micro_focus_dialects and micro_focus, cli directive_cases, java micro_focus.

## Research (manual-researcher, 2026-12-29, 09:32 to 10:02 for T1000, T1001, T0929, T0947 and T0945 together)

- design/cases/mf-perform-type.tsv (MPT-001 to 024) and evidence `#mf-perform-type-section-ends`: 23de7b54c, t0997-mf-research.
- The rule of today (separate places from Server Express 4.0 SP2 on) is right by the English pages of 3.0 PU12 and 5.0.
- Defects: COBOL370 and OS390 are refused at 3.0 and 4.0 (MPT-014, 015); OS390 at 2.1 to 2.3, though DIALECT"OS390" sets it (MPT-016). The test perform_type_cob370_up_to_4_0_hrcdrhcdir53 pins the wrong refusal.
