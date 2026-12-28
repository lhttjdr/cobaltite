---
id: T1025
title: Micro Focus: INVOKE ... RETURNING of a part, and a part whose length is known only at run time
short: MF：INVOKE RETURNING 部分引用
state: review
priority: high
size: S
estimate_h: 3
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1025-part-after-returning
branch: t1025-part-after-returning
depends: [T0936]
claims: [crates/cobaltite-ir, crates/cobaltite-interp, crates/cobaltite-llvm, crates/cobaltite-java]
progress: 70
actual_min: 17
batch: 294
---

## Brief

INVOKE ... RETURNING T(2:3) is refused, though the class library of Personal COBOL 1.1 uses it 8 times; CALL ... RETURNING T(2:N) with N known only at run time is refused as not yet (GIV-087). Allow both by the pages T0936 found, in run, compiled and Java, with rows for N out of range, N changed by the called program, and objects.

## Log

- 2026-12-29 07:58: written on top of T0884 and T0936, **not compiled, not tested, not committed** (no machine). Patch ~/.cobaltite/patches/batch294/t1025-on-t0936.patch, applies to 6b97c66f2 after t0884-review1.patch and t0936-on-t0884.patch (checked). Only syntax, the shape of the case table and the parsing of the new programs were checked; most expected outputs are worked out by hand from the pages.

## Time

- 2026-12-29 07:41 → 07:58 grammar-engineer (from 07:41 to 07:49 also the second review of T0884)

## Result

- Evidence: docs/evidence/README.md#part-after-returning. MF: the page of INVOKE has no rule against a part (HRLHLHPDF90D, HRLHLHCLANU045F005). IBM: "Must not be reference-modified" (LR 6.4 p. 364), still refused, now with the page.
- A length known only at run time (GIV-087): start and length are evaluated once, before the CALL or INVOKE. Out of the item, longer than the system area (UCA022, CALL only) or another size than what is given back ends the run before the program is entered.
- INVOKE ... RETURNING of a part: methods of the program and of the class library; run, compiled, Java. Rows GIV-095 to GIV-108.
- library-refusals.txt: 89 to 81 lines, by reading; the 8 are "a part of ... cannot be after RETURNING". To be confirmed by the pcw test, which can show other refusals behind them.
- execution.md (en, zh, ja): giving-rm is not executed; RM/COBOL is refused for URR042 and run.pointers.

Affected: none which ran before: every such program was refused.

Open: with the convention 1024 INVOKE with RETURNING stays refused.

## Notes for others
