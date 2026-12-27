---
id: T0599
title: "RM syntax and semantics under DIALECT"RM" (R6)"
owner: grammar-engineer
priority: high
size: L
estimate_h: 3.5
actual_min: 209
progress: 80
state: review
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0599-rm-syntax
branch: t0599-rm-syntax
depends: T0594
claims: [crates/cobaltite-grammars/kg, MF rules for DIALECT RM, ir/interp RM semantics, its tests and docs]
updated: 2026-12-28 06:25
---

## Brief

The ~45 behaviours of GUID-DE0AF376 / sjz1742952238557; ACCEPT/DISPLAY as a separate lower task. Split before dispatch. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time
- 2026-12-28 02:50 → 2026-12-28 06:19 grammar-engineer (209 min)

## Log

- 2026-12-26 17:15 pm: order by the user: after T0688 to T0691 and T0692; T0598 also waits for T0687 (file formats).

- 2026-12-26 pm: created from T0592's split.

- 2026-12-28 02:50 pm: batch 290, code first; dispatched, the box is off.

- 2026-12-28 06:19 grammar-engineer: read T0592 Result/evidence, HRLHLHDRMF01 U903-U924 (VC 11.0-ja), sjz1742952238557, RM/COBOL LRM 12 (pp. 69-120, 380, 416, 424) and the three VC 11.0-en key-qualification pages (rdi1742952335634, sxw1742952255288, xha1742952401834), all in reference/ (ignored by git, no new evidence files).
- 2026-12-28 06:19 grammar-engineer: code written, NOT compiled (no cargo, box off): semantics assigned.rs device types SORT-WORK/CARD-PUNCH/CARD-READER/CASSETTE/DISC and PRINTER+1 char for DIALECT"RM" and RM/COBOL (AssignedTo::Internal keeps the SELECT name); resolve.rs implicit qualification of RECORD KEY/ALTERNATE RECORD KEY/READ/START keys by file-name for DIALECT"RM"/"ACU" and RM/COBOL; build.rs assumed W-S items for CRT STATUS, CURSOR, RELATIVE KEY, FILE STATUS, PADDING CHARACTER, LINAGE, RECORD/OCCURS DEPENDING ON, VALUE OF LABEL (and ASSIGN for RM/COBOL) with a remark NAM002 under DIALECT"RM"; layout.rs zero length of an empty group with remark DAT011 under DIALECT"RM" (error without it); IR statements.rs STOP RUN integer/literal sets RETURN-CODE (RM, RM"ANSI", DIALECT"RM" via its list, RM/COBOL); IR files.rs AssignedTo::Internal. No change needed for MOVE characters to numeric (U917, already rm.is_some(), pinned by micro_focus.rs rm), index 4 bytes (U914, T0594 list NOOLDINDEX + rm_cobol pointers_and_indexes), subscript out of range (U913, always ends the program as documented). No options.rs / MF.toml change.
- 2026-12-28 06:19 grammar-engineer: tests written: cobaltite-semantics/src/rm_dialect_tests.rs unit tests (device types, keys, implicit data names, RM language implicit items, empty groups, procedure-name = data-name) by mutating Settings after first pass then layout/resolve (DIALECT"RM" is still refused by FILETYPE"21" on this base, and after T0693 why_not_run refuses lowering); micro_focus.rs stop_run_with_an_integer_hrlhlhdrmf01u922 under RM"ANSI"/RM (same rm=Some(true) path as DIALECT"RM"); rm_cobol.rs stop_run_with_an_integer_hrlhlhdrmf01u922, subscripts_out_of_range_hrlhlhdrmf01u913, procedure_name_same_as_data_name_hrlhlhdrmf01u920, implicit_data_name_occurs_depending_on_lrm_p120.
- 2026-12-28 06:19 grammar-engineer: lint rules added DAT011 lint.data.empty-group and NAM002 lint.names.implicit-data-name (cobaltite-lint/src/lib.rs, remarks::ALL); docs en/zh/ja: using/lint.md rows, compatibility/option-effects.md and compatibility/README.md RM/COBOL notes. No compatibility version table cell changes (DIALECT"RM" still refused to run; RM/COBOL table columns unchanged). No rules/RM.toml change needed (index 4 already).
- 2026-12-28 06:19 grammar-engineer: patch C:/Users/lhttjdr/.cobaltite/patches/T0599.patch (1378 lines, 17 files incl new rm_dialect_tests.rs); `git apply --check` on main passes. Syntax parsed with local rustfmt --emit stdout (no cargo); nothing compiled or run. Progress 80% = code, tests, docs and patch written; EC2 compile/tests and any fixes left.
- 2026-12-28 06:19 grammar-engineer: EC2 commands to run: `cargo check --locked --workspace --tests` (0 new warnings); `cargo test --locked --no-fail-fast -p cobaltite-semantics` (new unit tests); `cargo test --locked --no-fail-fast -p cobaltite-interp --test micro_focus --test rm_cobol`; `cargo test --locked --no-fail-fast -p cobaltite-lint`; `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages`; `cargo test --locked --no-fail-fast -p cobaltite-java --test rm_cobol`. No grammar/core change: golden full and NIST are left to the batch merge test. If tests fail, expect fixes in AST node shapes (VALUE OF/PRINTER1 parsing, PADDING CHARACTER qualifiedDataName).

## Result

Code, tests and docs written; nothing compiled or committed (box off). Patch: C:/Users/lhttjdr/.cobaltite/patches/T0599.patch on main a1fefba5f (applies cleanly). State blocked: needs EC2. Details in the Log (what was built, commands to run).

## Notes for others

- T0690/T0693: options.rs and directives/MF.toml were not touched; why_not_run is untouched (not in this base; T0693's patch keeps it). T0599's tests do not call lowering with mf_dialect="RM"; they mutate Settings and call build/layout/resolve, so they pass before and after T0693 and while DIALECT"RM" is refused to run.
- PM: docs/unspecified-inventory.tsv rows whose sites are in crates/cobaltite-ir/src/files.rs moved +8 lines and in statements.rs moved by the inserted STOP RUN arm/helper (check before merge if T0693's remap does not cover them; the inventory test does not check line numbers).
- PM: grammar not changed, so strict-mode diagram specs (e.g. HRLHLHDRMF08IMG STOP RUN ID1 `known: refused`, ACCEPT/DISPLAY) still say DIALECT"RM" syntax is refused; the grammar has no directive mark for DIALECT"RM". PRINTER? parses as PRINTER + skipped `?` and with a file name after it may need a grammar terminal when the dialect's grammar marks are done (T0857 or R5).
- 2026-12-26 00:46 pm: note (T0594 review): the RM tests pin exact refusal messages; when you clear a refused directive of the list, do not just update the expected text: implement or refuse the IBMCOMP subset / CALL flag effects first.
- 2026-12-26 00:46 pm: note (T0594 review): COPYEXT",cbl,CBL" from the RM list now drives copybook lookup (COPY X with only X.cpy is not found); add a grammar test when RM is cleared.
