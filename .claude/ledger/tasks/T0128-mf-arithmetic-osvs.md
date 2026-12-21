---
id: T0128
title: MF directive ARITHMETIC"OSVS" — implement from GC26-3857-3 Appendix D, or correct the refusal
owner: runtime-engineer
priority: 2
size: M
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: ../koopa-rs-t0128-mf-arithmetic-osvs
branch: t0128-mf-arithmetic-osvs
depends: [T0106]
claims: [crates/cobaltite-rules/src/options.rs (ARITHMETIC OSVS), MF arithmetic rules, docs/{,zh/,ja/}compatibility.md ARITHMETIC"OSVS" paragraph]
evidence: [HRLHLPDF603S005, GC26-3857-3 Appendix D "Intermediate Results" pp. 419-421, Figure 105 (30 digits; read from the page image, the scan text is garbled)]
commits: []
updated: 2026-12-22 01:30
---

## Brief

Found by T0106 (tasks/T0106-reference-registration.md, Result). ARITHMETIC"OSVS" is refused with "the rules are not in the manuals here" (crates/cobaltite-rules/src/options.rs:2558-2562). That is now untrue: HRLHLPDF603S005 points to the appendices of IBM VS COBOL for OS/VS, and GC26-3857-3 (reference/ibm, 1983) gives them in Appendix D. Implement it the way "VSC2" is implemented, with the same 18-digit and floating-point refusals from HRLHLPDF603S005, and tests naming the pages. If an exact implementation is not possible, refuse with a correct message ("not implemented", naming what is missing). Update the compatibility.md paragraph in en/zh/ja. Estimate = raw 3 h × runtime factor 0.26.

Added 2026-12-22 01:27 from the T0106 review: HRLHLPDF603S005 also points to the COBOL for OS/390 & VM V2R2 Programming Guide, now in reference/ibm (igypg205). Branch from the T0106 tip (it changes the same compatibility paragraph), not from main.

## Time

## Log

- 2026-12-22 01:23 pm: created from T0106's note

- 2026-12-22 01:30 pm: dispatched; branched from T0106 tip bd721d119; EC2 approved for the round

## Result

## Notes for others
