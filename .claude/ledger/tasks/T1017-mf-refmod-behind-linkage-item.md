---
id: T1017
title: Micro Focus: reference modification behind the end of a LINKAGE item, inside its memory, is refused
short: MF：LINKAGE 项之后的部分引用被拒绝
state: running
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: ../koopa-rs-t1017-on-296
branch: t1017-on-296
depends: []
claims: [crates/cobaltite-interp, crates/cobaltite-llvm, crates/cobaltite-java]
progress: 70
batch: 297
---

## Brief

Vendor examples use the bytes behind a PIC X of LINKAGE, as in call-area(1:64), without any directive; we stop (L(1:64) is not within its 1 characters). By default Micro Focus does not check (HRLHLHCLANU045F005: the result is undefined); SSRANGE 2 and 3 check it (HRCDRHCDIR6Q). Decision of the PM: a part of a LINKAGE item runs by default when it stays inside the memory at that address (the item passed with its whole level 01, or a block of CBL_ALLOC_MEM); with SSRANGE 2 or 3 it stops; what leaves that memory, or a WORKING-STORAGE item, stays refused as today. The data flow (graph) counts the bytes really touched or says unknown. Evidence: c801085f7, docs/evidence/micro-focus.md#mf-refmod-beyond. Case table first, in run, compiled and Java; Affected.

## Log

- 2026-12-29 22:18 pm: moved onto main 6ca964923 tonight without a machine.
- 2026-12-29 08:55 grammar-engineer: paused for T0968. Code of run, compiled, Java, graph and lint written, never compiled; case file, table, design page and guide not yet; ~/.cobaltite/patches/batch294/t1017-wip.patch.
- 2026-12-29 09:52 grammar-engineer: table corrected by all points of the review, code of run, compiled, Java, graph and lint, tests, guide (#ssrange with "who is affected", 3 languages) and design page written; nothing compiled or tested. ~/.cobaltite/patches/batch294/t1017.patch on 6392beb6e. At a machine: hashes.tsv, then call_cases, java, llvm, interp, guide tests. At the merge: `part_checks` of T1017 and `checks_bounds` of T1049 are both set by SSRANGE, keep both; graph FORMAT 23 is also set by other trees of the batch; the evidence #mf-refmod-beyond is in t0997-mf-research.

- 2026-12-29 21:12 pm: not in batch 296 (its patch batch294/t1017.patch was never joined). Batch 297: bring it onto main 6ca964923, renumber the rows, compile.

## Time
- 2026-12-29 08:27 → 08:55 grammar-engineer (writing, 28 min, no machine)
- 2026-12-29 09:39 → 09:52 grammar-engineer (docs, tests, patch, 13 min, no machine)
- 2026-12-29 22:15 → (open) runtime-engineer (onto main 6ca964923, no machine)

## Result

## Notes for others

- 2026-12-29 (manual-researcher): cases ready in `design/cases/mf-linkage-parts.tsv` (40), page `design/mf-linkage-parts.md`, evidence `#mf-refmod-beyond`; commit 514711675 in `t0997-mf-research`. New: a literal length on a LINKAGE item is a warning of the vendor (COBCH1111, "Processed as written"), so our refusal before the run has to go too. In Java the parameter has to be a `Cobol.Area`.

## Review 1 (RETURN)

**T1017 case table (514711675): RETURN.** The direction is right and the pages support the decision. Nothing was built. I read pages and code, and ran the older main binary and cobc 3.2 on scratch programs.

1. **LKP-029 is wrong by release.** `SSRANGE` without a number means `"2"` only on pages that list 1 to 3 (VC 3.0; ED 3.0 and 4.0 for VS 2017; all from 5.0). HRCDRHCDIR6Q of 2.1 to 2.3 U2, of ED 3.0 and 4.0 for Eclipse, and rhcdir6q of 5.1 list only 1, "negative or zero". Split into: plain `SSRANGE` at 2.3 U2 and at 3.0; `"2"` before 3.0 (UDI073, refused by default and at `unguaranteed`); `"3"` before 3.0 (refused).
2. **LKP-028 and 030 are half rows.** Add `"1"` with 0 or a negative length (error 153 on the 2.x pages). In 030, Java refuses some `"3"` parts as not yet: name its message. The settings keep only `allows_empty_parts`, so levels 1 and 2 cannot be told apart today; put this in the design.
3. **LKP-032:** BOUND and CHECK are right. Add NOBOUND after `SSRANGE"2"`, LINKCHECK (set by CHECK; error 203 for a missing LINKAGE item, touches LKP-020) and CHECKNUM (numeric contents only, no effect).
4. **LKP-025 rests on the forum post alone.** COBCH1111 speaks only of "an item beyond the end of a table". Say so in the source. Add literals with `"2"` and `"3"` (error), a literal start `L(5:2)`, and a literal that leaves the memory (stops in the run).
5. **LKP-035 is wrong for GnuCOBOL.** cobc without `-debug` prints all ten bytes for `L(1:N)`, with a warning; we stop. With `-debug` it stops, and it refuses the literal forms `L(1:10)` and `L(3:2)`. Make GC a row of its own, as a defect or a new task. All dialects share `reference_part`: IBM and ISO 1985 stop today too; add rows for them, Fujitsu, Hitachi and RM.
6. **End of the memory, run and compiled: sound.** `argument_range` already gives the end of the level 01, and a pointer gives the end of its piece or block. BY CONTENT and BY VALUE copies are exactly as long as the argument (HRLHLHDPF602). Only the check against the item has to go.
7. **Java needs rows of its own.** Parameter as `String` and as `Cobol.Area`; caller and called program translated separately; CALL of a name in an item; copies; an argument shorter than the parameter. `shifted` and `within` work on the root area, so the limit must be the level 01, not the root. Give the message where the translation refuses.
8. **Behind the end:** LKP-007, 008, 018 and 065-byte cases need the exact message, and proof that nothing was changed or shown before the stop. Add N = 999999999999999999, so that no addition overflows in compiled code or Java.
9. **Graph, LKP-038 and 039, name no output.** Today: `CALL "s" USING B N`, where `s` moves to `L(N:2)`, then `DISPLAY C` (C stands behind B). The graph has no edge from the CALL to C and no `unknown`. Expect: the statement names L, never a neighbour as a fact; in the caller, C and the other items of that level 01 are `unknown`. Add an exact literal part, and check and lint (unset, never used) in the caller.
10. **Missing places:** BASED items outside LINKAGE (same `Area::Based`; LKP-033 seems to exclude them), GLOBAL LINKAGE items in a contained program, ENTRY, method parameters, RETURNING items, REDEFINES in LINKAGE, OMITTED, STICKY-LINKAGE, parameters of the first program, DFHCOMMAREA, an argument with OCCURS DEPENDING ON, and one item passed twice.
11. **"As today" is no expected result** (LKP-019, 020, 026, 027, 033 to 036): write the message or output. LKP-036 has none at all. LKP-037 has eight uses in one row and LKP-012 three storages: split them. In LKP-005, N = 2 today shows a length of 0 or less in the message.
12. **LKP-001:** cite an edition that already has `link-size` (ED 10.0 ja) and use its program unchanged. In `run`, `no` means "refused as not yet"; rows not tried are `read` or `not looked at`.
13. **Guide:** programs that stopped now run, and literals change from error to warning. Name the page in docs/using and its tested example.
14. **For cases.md:** "A directive given without its value: what does it mean in each release?" and "A message page cited for a rule: is it about this construct, or about a neighbour (table, reference modification)?"
