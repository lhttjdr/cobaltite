---
id: T0183
title: "IBM rest of area: short READ of a parent's GLOBAL file by a nested program, or of an EXTERNAL file, leaves no marks (unchecked later use)"
owner: runtime-engineer
priority: 2
size: S
estimate_h: 0.5
actual_min: 0
progress: 0
state: planned
worktree:
branch:
depends: [T0181]
claims: [crates/cobaltite-ir/src/undefined.rs tracks/Own area, interp/native/java undefined checks]
evidence: [tasks/T0181-undefined-reads-through-pointer-global.md Log 10:44 review: pre-existing; tracks requires file.outer None; EXTERNAL records not in the Own area]
commits: []
updated: 2026-12-22
---

## Brief

Found in the T0181 review (pre-existing): a nested program doing a short READ of its parent's GLOBAL file, and any short READ of an EXTERNAL file, produce no marks, so a later use of the rest of the record is not checked in any back end (silent acceptance of undefined bytes). Fix: mark in the owner's storage area, or refuse such READs under rest-of-area = undefined, with tests citing the IBM pages of T0110/T0134; interp, native, Java equal; 79 NIST programs unchanged.

## Time

## Log

## Result

## Notes for others
