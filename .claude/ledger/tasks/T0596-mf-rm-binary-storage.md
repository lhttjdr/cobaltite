---
id: T0596
title: "RM binary storage, BINARY(n), SYNC (R3)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 37
started: 2026-12-26 02:42
finished: 2026-12-26 03:19
progress: 100
state: review
worktree: ../koopa-rs-t0596-mf-rm-binary
branch: t0596-mf-rm-binary
commits: [70579e4d1]
depends: T0594
claims: cobaltite-rules options.rs (RM storage), cobaltite-semantics storage/types, cobaltite-ir/src/screens.rs, interp micro_focus_* tests, docs options/option-effects/evidence micro-focus
---

## Brief

Binary items 2/4/8 bytes without raising explicit BINARY(n) (sjz1742952238557, RM User Guide 12 p.315); SYNC per RM/COBOL Language Reference 12 p.139. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time
- 2026-12-26 02:42 → 03:19 runtime-engineer (37 min)

## Log

- 2026-12-26 pm: created from T0592's split.
- 2026-12-26 02:47 runtime-engineer: started; read brief, T0592 Result, evidence section.
- 2026-12-26 03:12 runtime-engineer: code, tests and docs written (uncommitted). New rule storage.sync.boundaries = "even" (RM/COBOL LR 12 pp. 139-140), given-bytes "next-word" for plain IBMCOMP (HRLHLHPDF40Q; Cobaltite kept n bytes: wrong result, fixed), point UDT050. Also BINARY(n) SYNC under IBMCOMP was not aligned: fixed. Progress basis: final test runs and commit left.
- 2026-12-26 03:12 runtime-engineer: note of 02:18 checked: DISPLAY U(1:3) AT of a COMP"UNPACKED" item is refused in operands.rs ("has no characters to take a part of") before screens.rs is reached; no code change, test added.
- 2026-12-26 03:18 runtime-engineer: committed 70579e4d1 (not pushed). Tests on EC2: rules 196, semantics all, ir and interp all, java micro_focus/rm_cobol/unspecified 86, cli compile 20 (native, not skipped), rules, semantics, unspecified: 0 failed. cargo check --workspace --tests: 0 warnings after touching every source. Not run: golden, NIST, full suite.

## Result

- DIALECT"RM": its IBMCOMP gives the storage of RM/COBOL (2, 4, 8, 16 bytes; BINARY(n) of n bytes; SYNC on even bytes, FILLER byte for odd lengths). The dialect stays refused by ASSIGN-PRINTER"", DEFAULTCALLS"1024", FILETYPE"21"; its exact refusal messages are unchanged. So programs are tested through the rule file apps/cobaltite-cli/tests/compile/rules/dialect-rm-storage-mf.toml, which options.rs `micro_focus_dialect_rm_by_version` compares with the list.
- Two wrong results of plain IBMCOMP fixed: BINARY(n) was not raised to the next word (HRLHLHPDF40Q), and its SYNC did not align.
- `--dialect RM` lays out SYNCHRONIZED too (same rule); before it was refused.
- New point UDT050 (refused at every level): the FILLER byte for the first item of a group after an odd number of bytes, for occurrences of an odd length, for a redefinition at an odd address. Search record: docs/evidence/README.md#mf-dialect-rm-storage-t0596.
- Note of 02:18 (U(1:3) on the screen): already refused in cobaltite-ir/src/operands.rs, "U has no characters to take a part of", on the screen and the console; pinned by a test, screens.rs unchanged. A part of a GROUP holding such an item, `G(1:4)`, still shows the characters of the group; not tested.
- Touched outside the claims (no running task claims them): cobaltite-ir/src/lower.rs, java and cli tests, unspecified/data.toml, docs of the registry.

## Notes for others
- 2026-12-26 03:19 runtime-engineer: open for the PM: (1) OCCURS with SYNC on an item of an odd length (RM/COBOL LR 12 pp. 139-140 tell it) is refused, as a layout has no stride apart from its length; (2) the internal CALL flag for GIVING/RETURNING of DIALECT"RM" is still not done; (3) BINARY(n) with too few bytes stays UDT046 under RM too.
- 2026-12-26 00:46 pm: note (T0594 review): the RM tests pin exact refusal messages; when you clear a refused directive of the list, do not just update the expected text: implement or refuse the IBMCOMP subset / CALL flag effects first.
- 2026-12-26 02:18 pm: from the T0603 review: DISPLAY U(1:3) AT 0101 of a COMP"UNPACKED" item (reference modification) skips the refusal of cobaltite-ir/src/screens.rs (shown_pieces) and shows raw bytes or USC039; fix with a test here (HRLHLHPDF80D, format 3).
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0596-mf-rm-binary); estimate now 1.5 h.
- 2026-12-26 03:19 pm: 70579e4d1 verified; review dispatched. OCCURS + SYNC -> T0625; CALL flag for GIVING/RETURNING belongs to T0595.
