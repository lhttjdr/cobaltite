---
id: T0774
title: Micro Focus - USAGE BIT and boolean data at level 14 (REUZE 6.0d); compatibility rows out of date
state: blocked
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.6
progress: 0
depends: [T0762, T0763]
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0721-printer-unix
branch: t0755-assign-names
claims: []
commits: []
---

## Brief

REUZE Developer 6.0d Language Reference: USAGE BIT (lhpdf40q), PICTURE 1 up to 64 bits and B"..." (lhpdf40g), GROUP-USAGE (lhpdf40v), COMPUTE (lhpdf809), EVALUATE (lhpdf903), INITIALIZE (lhpdf90b), INSPECT (lhpdf90c), MOVE (lhpdfa02), BOOLEAN-OF-INTEGER (lhpdf910), INTEGER-OF-BOOLEAN (lhpdf911). compatibility/README.md has USAGE BIT as x for Micro Focus. First find out what check and run do with it at levels 14 to 22 and whether later versions still have it; split if larger. Also there: the 6.5 row still says "not the English language reference".

## Time

- 2026-12-26 21:14 → 2026-12-26 21:21 runtime-engineer (with the comment and the levels 13 and 14 of T0762)

## Log

- 2026-12-26 21:09 pm: created from T0763.
- 2026-12-26 21:14 pm: sent to the author of T0762.

## Result

Read so far, no code written (no T0774.patch; the worktree has only T0755 and T0762):

- Today for MF, by reading: BIT, PIC 1 and GROUP-USAGE BIT parse at every level, strict mode has no bound at 14. USAGE BIT has no `storage.bit` in MF.toml, so its length is not known; GROUP-USAGE on a group is ignored. In the lowering a PIC 1 item used is refused ("has the picture 1(4)", `kind_by_picture` of cobaltite-ir), and B"..." as an operand is unsupported. Not read yet: an item nobody uses inside a group, B"..." in VALUE, and the two functions in run and Java.
- Pages: level 14 has them (REUZE lhpdf40q, 40g, 40v; Studio 6.0 HRLHLHPDF40Q); Net Express and Server Express 5.x do not (only CONDITION-VALUE). USAGE BIT, GROUP-USAGE BIT and 64 positions stay in 2.1 to 12.0.
- Layout: "Aligning Bit Data Items", HHPFCHPERF1K of 4.0 to 11.0 Japanese (missing for 2.1 to 3.0 and REUZE): bits follow each other at the same level, also bit groups; level 1 and 77 start at a byte; fillers to the byte before other items. It does not mention OCCURS.
- Split: 1 strict mode, layout, refusals before the run; 2 MOVE, comparison, VALUE, INITIALIZE, DISPLAY in run and compiled; 3 boolean expressions, COMPUTE, EVALUATE, INSPECT, functions; 4 Java.

## Notes for others
- 2026-12-26 21:21 pm: paused by the user (token limit); agent stopped, work uncommitted in the worktree, may be ahead of the saved patch. Resume here.
- 2026-12-27 00:32 pm: on hold, to save tokens; resume after batch 283.
