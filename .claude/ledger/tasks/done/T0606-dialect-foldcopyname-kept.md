---
id: T0606
title: "DIALECT list without FOLDCOPYNAME drops an earlier FOLDCOPYNAME (ACU, RM)"
owner: grammar-engineer
priority: high
size: S
estimate_h: 0.4
actual_min: 5
progress: 100
state: merged
worktree: ../koopa-rs-t0606-foldcopyname
branch: t0606-foldcopyname
depends: T0594 T0564
claims: crates/cobaltite-grammars/src/dialects.rs (fold_copy_name)
started: 2026-12-26 03:28
commits: [e173e0a9f]
updated: 2026-12-26 04:36
---

## Brief

From the T0594 review (tasks/T0594-mf-dialect-rm-versions.md, Log 00:45): crates/cobaltite-grammars/src/dialects.rs:637 always sets fold_copy_name from the dialect list. When the list names no FOLDCOPYNAME (DIALECT"ACU" already, RM now), an earlier FOLDCOPYNAME"UPPER" is dropped for COPY lookup, so a valid MF program can miss its copybook. The DIALECT pages name no FOLDCOPYNAME, so the earlier setting should stay. Fix, with a test per dialect citing the DIALECT list page (GUID of DIALECT"ACU") and the FOLDCOPYNAME page. Docs en/zh/ja if behaviour is documented.

## Time

- 2026-12-26 03:28 → 2026-12-26 03:33 grammar-engineer (5 min)


## Log

- 2026-12-26 pm: created from the T0594 review.
- 2026-12-26 03:29 grammar-engineer: started; box off, writing without compiling.
- 2026-12-26 03:33 grammar-engineer: dialects.rs: fold_copy_name is set by DIALECT only if its list names FOLDCOPYNAME or NOFOLDCOPYNAME. Of the lists of the grammars only ACU (GUID-04C1CFF2) and RM (GUID-FFB75D4D) name neither. Test micro_focus_fold_copy_name extended (ACU, RM, MF, OSVS; source and outside). State saved: C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/t0606.patch
- 2026-12-26 03:34 grammar-engineer: self-check of the diff done; nothing compiled. blocked: needs EC2. Progress 70: code, test and docs written; build, tests and commit left.
- 2026-12-26 03:40 grammar-engineer: after the review PASS: micro_focus_fold_copy_name also has DIALECT"OSVS" DIALECT"ACU" (keeps UPPER) and DIALECT"MF" DIALECT"RM" (keeps none, UPPER given outside). Time of this session is in T0620. Current state of both tasks: scratchpad t0606-t0620.patch.
- 2026-12-26 04:36 grammar-engineer: committed e173e0a9f (one commit for T0606, T0620, T0636: shared files, intermediate trees not tested). cargo check --workspace --tests 0 warnings; core, grammars, kg, parser, semantics, interp, java: 2617 passed, 2 failed (micro_focus_library_includes, basis_with_another_preprocessor_usr008: new cases of T0636 without a COPYEXT that finds .cpy; tests corrected, code unchanged), then parser dialects, basis, issues, diagrams 271/271; cli mq_mode, copybooks 13/13; rules manual_pages 3/3; golden full 3/3 (before the test-only correction). NIST not run: left to the batch. Diagram overview regenerated: no difference. Progress 100, state review. Time of this session is in T0636.

## Result

Committed e173e0a9f, tested on EC2 (numbers in the Log). Changed: `crates/cobaltite-grammars/src/dialects.rs`, `crates/cobaltite-parser/tests/issues.rs` (micro_focus_fold_copy_name), `docs/{,zh/,ja/}dialects/compatibility/sources.md`. No cell of the version tables changes.

Left: NIST, in the batch.

## Notes for others
- 2026-12-26 03:34 grammar-engineer: seen, not changed: DIALECT"MF" also drops an earlier COPYSEARCH, TRUNCINC, INC-FORMAT and NOPANVALET-INCLUDES-IN-COMMENTS (WordDirectives::NONE in the MF branch), which our MF list (HRCDRHCDIRB7) does not name. HRCDRHCDIR2P says the MF dialect sets directives to their defaults, so this may be right; to be decided by the PM.
- 2026-12-26 03:28 pm: dispatched (t0606-foldcopyname), code first without the box; estimate 0.4 h.
- 2026-12-26 03:35 pm: review of the uncommitted work dispatched.
- 2026-12-26 03:39 rules-reviewer (logged by pm): uncommitted work PASS. Two DIALECTs in a row untested: sent to the author.
- 2026-12-26 03:40 pm: review points addressed, seen in the tree; ready for the EC2 round of batch 279 (regenerate the overview first).
- 2026-12-26 04:36 pm: e173e0a9f verified; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
