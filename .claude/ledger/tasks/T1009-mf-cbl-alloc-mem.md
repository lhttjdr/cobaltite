---
id: T1009
title: Micro Focus - CBL_ALLOC_MEM and CBL_FREE_MEM
short: MF：内存分配库例程
state: planned
priority: high
size: S
estimate_h: 4
owner: runtime-engineer
worktree:
branch:
depends: [T0988]
claims: [library routines of cobaltite-interp, native, Java]
progress: 0
batch: 294
---

## Brief

HRLHLHEXAM04 (EXIT PROGRAM RETURNING a pointer) needs CBL_ALLOC_MEM, which run and compiled do not have; Java also refuses its LINKAGE records. Pages of the call-by-name routines, flags, status, sizes; memory reached by SET ADDRESS OF; CBL_FREE_MEM; then see which other CBL_ routines the examples in ~/.cobaltite/patches/examples/micro-focus.tsv use and which of them are missing, as a list with estimates.

## Log

## Time

## Result

## Notes for others

- 2026-12-29 07:22 manual-researcher: evidence is in commit c801085f7 in t0997-mf-research (worktree koopa-rs-t0997-mf-research), docs/evidence/micro-focus.md#mf-alloc-mem and #mf-refmod-beyond.
  Cases to pin:
  - HRLHLHEXAM04 (ED 11.0 ja, with link-size): "Contents of new area: Hello!" and 58 spaces (worked out, the page shows no output).
  - status 0 in RETURNING and in RETURN-CODE; 157 when there is no memory; 181 for bit 1 with bit 2 or 3 (prcblr of Server Express 2.0).
  - memory freed by CANCEL without bit 2, kept with bit 2; CBL_FREE_MEM by value.
  - not told: size 0; CBL_FREE_MEM of a null, freed or foreign pointer.
  - reference modification behind a LINKAGE item: with NOSSRANGE (default) and SSRANGE"1" the bytes at the address, inside the memory (HRLHLHCLANU045F005, HRCDRHCDIR6Q); with SSRANGE"2" and "3" an error (COBRT232); NOBOUND and NOCHECK do not matter for it (HRCDRHCDIR1H, HRCDRHCDIR8E); leaving the memory, or an item of WORKING-STORAGE: undefined.

### PM, 2026-12-29

Research accepted (c801085f7). Size 0 and the freeing of a null, freed or foreign pointer are registered points, refused by default. The rule on reference modification is T1017. The list of other missing CBL_ routines is still to be made.
