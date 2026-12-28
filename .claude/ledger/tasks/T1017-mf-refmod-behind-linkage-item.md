---
id: T1017
title: Micro Focus: reference modification behind the end of a LINKAGE item, inside its memory, is refused
short: MF：LINKAGE 项之后的部分引用被拒绝
state: planned
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree:
branch:
depends: []
claims: [crates/cobaltite-interp, crates/cobaltite-llvm, crates/cobaltite-java]
progress: 0
batch: 294
---

## Brief

Vendor examples use the bytes behind a PIC X of LINKAGE, as in call-area(1:64), without any directive; we stop (L(1:64) is not within its 1 characters). By default Micro Focus does not check (HRLHLHCLANU045F005: the result is undefined); SSRANGE 2 and 3 check it (HRCDRHCDIR6Q). Decision of the PM: a part of a LINKAGE item runs by default when it stays inside the memory at that address (the item passed with its whole level 01, or a block of CBL_ALLOC_MEM); with SSRANGE 2 or 3 it stops; what leaves that memory, or a WORKING-STORAGE item, stays refused as today. The data flow (graph) counts the bytes really touched or says unknown. Evidence: c801085f7, docs/evidence/micro-focus.md#mf-refmod-beyond. Case table first, in run, compiled and Java; Affected.

## Log

## Time

## Result

## Notes for others

- 2026-12-29 (manual-researcher): cases ready in `design/cases/mf-linkage-parts.tsv` (40), page `design/mf-linkage-parts.md`, evidence `#mf-refmod-beyond`; commit 514711675 in `t0997-mf-research`. New: a literal length on a LINKAGE item is a warning of the vendor (COBCH1111, "Processed as written"), so our refusal before the run has to go too. In Java the parameter has to be a `Cobol.Area`.
