---
id: T0155
title: "IBM rest of area: undefined bytes passed by CALL USING, unchecked after CALL, RELEASE FROM (holes since T0110)"
owner: runtime-engineer
priority: 2
size: M
estimate_h: 0.8
actual_min: 0
progress: 0
state: running
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0155-ibm-area-holes
branch: t0155-ibm-area-holes
depends: [T0134]
claims: [crates/cobaltite-ir/src/undefined.rs, interp/native/java undefined checks at CALL and RELEASE]
evidence: [T0134 review Log 03:31 (tasks/T0134-undefined-marks-follow-move.md); Enterprise COBOL 6.4 LR p.426/429 (rest of area undefined); user decision 2026-12-22: keep refusing]
commits: []
updated: 2026-12-22
---
## Brief

Holes found in the T0134 review, there since T0110: (1) CALL USING R passes undefined bytes of a short record to the called program without a check; (2) after any CALL a later DISPLAY R is not checked (the CALL forgets all marks); (3) likely RELEASE SR FROM R in Java and native: the implied MOVE sits at a statement whose checks are skipped. Close each so undefined bytes are refused where used (a BY REFERENCE/CONTENT/VALUE argument with marks is refused at the CALL unless the callee is known to carry marks), in interpreter, native and Java; tests for each; IX217A/SQ224A and the 16 NIST programs unchanged. Branch from T0134's final tip.

## Time

## Log

## Result

## Notes for others
