---
id: T0596
title: "RM binary storage, BINARY(n), SYNC (R3)"
owner: runtime-engineer
priority: high
size: M
estimate_h: 1.5
actual_min: 57
started: 2026-12-26 02:42
finished: 2026-12-26 04:31
progress: 100
state: merged
worktree: ../koopa-rs-t0596-mf-rm-binary
branch: t0596-mf-rm-binary
commits: [70579e4d1, ca01eaa94]
depends: T0594
claims: cobaltite-rules options.rs (RM storage), cobaltite-semantics storage/types, cobaltite-ir/src/screens.rs, interp micro_focus_* tests, docs options/option-effects/evidence micro-focus
---

## Brief

Binary items 2/4/8 bytes without raising explicit BINARY(n) (sjz1742952238557, RM User Guide 12 p.315); SYNC per RM/COBOL Language Reference 12 p.139. Evidence and the proposed split are in tasks/T0592-mf-dialect-rm-bs2000.md (Result) and docs/evidence/micro-focus.md#mf-dialect-rm-bs2000. Tests name the page IDs; docs in en/zh/ja; compatibility table.

## Time
- 2026-12-26 02:42 → 03:19 runtime-engineer (37 min)
- 2026-12-26 03:25 → 03:31 runtime-engineer (review fixes, 6 min)
- 2026-12-26 03:33 → 03:35 runtime-engineer (re-review fix, 2 min)
- 2026-12-26 04:19 → 04:31 runtime-engineer (EC2 tests, 12 min)

## Log

- 2026-12-26 pm: created from T0592's split.
- 2026-12-26 02:47 runtime-engineer: started; read brief, T0592 Result, evidence section.
- 2026-12-26 03:12 runtime-engineer: code, tests and docs written (uncommitted). New rule storage.sync.boundaries = "even" (RM/COBOL LR 12 pp. 139-140), given-bytes "next-word" for plain IBMCOMP (HRLHLHPDF40Q; Cobaltite kept n bytes: wrong result, fixed), point UDT050. Also BINARY(n) SYNC under IBMCOMP was not aligned: fixed. Progress basis: final test runs and commit left.
- 2026-12-26 03:12 runtime-engineer: note of 02:18 checked: DISPLAY U(1:3) AT of a COMP"UNPACKED" item is refused in operands.rs ("has no characters to take a part of") before screens.rs is reached; no code change, test added.
- 2026-12-26 03:18 runtime-engineer: committed 70579e4d1 (not pushed). Tests on EC2: rules 196, semantics all, ir and interp all, java micro_focus/rm_cobol/unspecified 86, cli compile 20 (native, not skipped), rules, semantics, unspecified: 0 failed. cargo check --workspace --tests: 0 warnings after touching every source. Not run: golden, NIST, full suite.
- 2026-12-26 03:31 runtime-engineer: review fixes written, UNCOMMITTED and UNTESTED (never compiled) in the worktree on top of 70579e4d1; blocked: needs EC2.
  - MUST-FIX 1: a redefinition of an item with SYNC RIGHT and an odd length begins at its FILLER byte (LR 12 p. 139 read; p. 134 does not conflict). A 01-level one is refused as not done (uncertain); Java refuses any such redefinition; the values of CALL names in such a table are unknown (calls.rs).
  - MUST-FIX 2: no page gives a 16-byte boundary (local sets and web searched, docs/evidence/README.md): new point UDT051, refused at every level. Test and option-effects corrected.
  - Doubts: OCCURS + SYNC is now Certainty::Unsure (uncertain, not a problem); the program is still refused before it runs, with "the length of R is not known". An item with SYNC after a group which ends on an odd byte is now UDT050. Graph offset test layout_of_dialect_rm_sjz1742952238557 added.
  - Counts now: registry 353 (UDT 10), inventory 576. Unspecified.java was edited by hand: check with the unspecified test of cobaltite-java, regenerate if it differs.
  - Tests left: cargo check --locked --workspace --tests (0 warnings); cobaltite-rules all; cobaltite-semantics all; cobaltite-interp micro_focus_dialects, micro_focus, micro_focus_defaults, rm_cobol; cobaltite-java micro_focus, rm_cobol, unspecified; cobaltite-cli graph, compile, rules, unspecified. Then commit (trailer Claude Opus 5.5) and state review.
- 2026-12-26 03:35 runtime-engineer: re-review MUST-FIX: run now gives the "not supported: ..." reason of the two not-done layouts (cobaltite-ir/src/lower.rs), asserted in full in micro_focus_dialects.rs and in rm_cobol.rs; check still calls them uncertain. Supersedes "the length of R is not known" in the line of 03:31. UNCOMMITTED, never compiled; blocked: needs EC2; tests left as listed at 03:31, plus the rest of cobaltite-interp and cobaltite-ir, as lower.rs changed.
- 2026-12-26 04:31 runtime-engineer: committed ca01eaa94 (not pushed). EC2: first run 1 failure, rules unspecified.rs (the code of a point must be written out in decide(..)), fixed in layout.rs. Then rules + semantics 420/420; interp all 1269/1269 (before that fix; micro_focus, micro_focus_dialects, rm_cobol 230/230 after it); ir all (first run); java micro_focus 82/82, rm_cobol and unspecified 4/4; cli graph, compile (native), rules, unspecified, semantics 89/89. cargo check --workspace --tests: 0 warnings. Hand-edited Unspecified.java matches. Not run: golden, NIST, full suite.

## Result

- State: review fixes in ca01eaa94; take both commits together, as 70579e4d1 alone has two wrong layouts.
- DIALECT"RM": its IBMCOMP gives the storage of RM/COBOL (2, 4, 8, 16 bytes; BINARY(n) of n bytes; SYNC on even bytes, FILLER byte for odd lengths). The dialect stays refused by ASSIGN-PRINTER"", DEFAULTCALLS"1024", FILETYPE"21"; its exact refusal messages are unchanged. So programs are tested through the rule file apps/cobaltite-cli/tests/compile/rules/dialect-rm-storage-mf.toml, which options.rs `micro_focus_dialect_rm_by_version` compares with the list.
- Two wrong results of plain IBMCOMP fixed: BINARY(n) was not raised to the next word (HRLHLHPDF40Q), and its SYNC did not align (now by words of 2, 4 and 8).
- `--dialect RM` lays out SYNCHRONIZED too (same rule); before it was refused.
- New point UDT050 (refused at every level), four layouts: the FILLER byte for the first item of a group after an odd number of bytes, for an item after a group which does not end on an even byte, for occurrences of an odd length, for a redefinition at an odd address.
- New point UDT051 (refused at every level): the boundary of a 16-byte BINARY(n) item with SYNC under plain IBMCOMP. Search record of both: docs/evidence/README.md#mf-dialect-rm-storage-t0596.
- Not done, refused with the reason in run: OCCURS with SYNC on an item of an odd length; a redefinition of a 01-level item of an odd length with SYNC RIGHT. Java also refuses any redefinition which begins at the FILLER byte of SYNC RIGHT.
- Note of 02:18 (U(1:3) on the screen): already refused in cobaltite-ir/src/operands.rs, "U has no characters to take a part of", on the screen and the console; pinned by a test, screens.rs unchanged. A part of a GROUP holding such an item, `G(1:4)`, still shows the characters of the group; not tested.
- Touched outside the claims (no running task claims them): cobaltite-ir/src/lower.rs, java and cli tests, unspecified/data.toml, docs of the registry.

## Notes for others
- 2026-12-26 03:19 runtime-engineer: open for the PM: (1) OCCURS with SYNC on an item of an odd length (RM/COBOL LR 12 pp. 139-140 tell it) is refused, as a layout has no stride apart from its length; (2) the internal CALL flag for GIVING/RETURNING of DIALECT"RM" is still not done; (3) BINARY(n) with too few bytes stays UDT046 under RM too.
- 2026-12-26 00:46 pm: note (T0594 review): the RM tests pin exact refusal messages; when you clear a refused directive of the list, do not just update the expected text: implement or refuse the IBMCOMP subset / CALL flag effects first.
- 2026-12-26 02:18 pm: from the T0603 review: DISPLAY U(1:3) AT 0101 of a COMP"UNPACKED" item (reference modification) skips the refusal of cobaltite-ir/src/screens.rs (shown_pieces) and shows raw bytes or USC039; fix with a test here (HRLHLHPDF80D, format 3).
- 2026-12-26 02:41 pm: dispatched from main after batch 277 (t0596-mf-rm-binary); estimate now 1.5 h.
- 2026-12-26 03:19 pm: 70579e4d1 verified; review dispatched. OCCURS + SYNC -> T0625; CALL flag for GIVING/RETURNING belongs to T0595.

## Review

- 2026-12-26 03:24 rules-reviewer: 70579e4d1 MUST-FIX (2): wrong layouts that run without a message.
  1. crates/cobaltite-semantics/src/layout.rs:219-223 (group_with_even_items): REDEFINES of an odd-length item with SYNC RIGHT ignores its FILLER byte. RM storage: 01 R. 05 A PIC X(3) SYNC RIGHT. 05 B REDEFINES A PIC X(4).: B is placed at 1+4, R 5 bytes. RM/COBOL LR 12 p. 139: unused positions "are included in ... the character positions redefined when this data item is the object of a REDEFINES clause": B at 0, R 4 bytes. If p. 134 ("starts at data-name-2") is judged to conflict: UDT050, not a layout. With SYNC on B it wrongly gives UDT050. Untested.
  2. Plain IBMCOMP, BINARY(9)-(16) with SYNC goes to a 16-byte boundary (storage.rs sync_alignment, Alignment::Size; pinned in model.rs micro_focus_ibmcomp_raises_given_bytes_hrlhlhpdf40q as (9, 16) -> B 16+16). No page gives it: HRLHLHCLANU935 "2-byte, 4-byte and/or 8-byte", HRLHLHCLANU937 records to 8 only, HRCDRHCDIR83 names 2, 4, 8; HRLHLHCLANU936 does not settle it. Find a page, or refuse/register the 16-byte case; correct the test and "SYNC goes by that word" in option-effects.md (en/zh/ja).
  Doubts: OCCURS + SYNC refusal is Certainty::Sure, so check and lint call valid RM code a problem (layout.rs:210; plain IBMCOMP cannot reach it); odd-length group followed by a SYNC item: FILLER put after the group, page 140 silent (as UDT050), untested; no test of the offsets in the graph/JSON export.
- 2026-12-26 03:24 pm: sent back to the author.
- 2026-12-26 03:32 pm: re-review of the uncommitted fixes dispatched.
- 2026-12-26 03:33 rules-reviewer: re-review of the uncommitted fixes: earlier items fixed; MUST-FIX 1 small: run gives no usable reason for the two "not done" cases (crates/cobaltite-ir/src/lower.rs:1180-1188; pinned in micro_focus_dialects.rs dialect_rm_sync_refused..., rm_cobol.rs:149): 01 R PIC X(3) SYNC RIGHT. 01 S REDEFINES R PIC X(4). says "the length of S is not known". Keep Certainty::Unsure in check, append the "not supported: ..." issue in lower.rs, assert the text in the interp tests. Result still lists three UDT050 layouts (now four).
- 2026-12-26 03:33 pm: sent back; no re-review needed after this but the EC2 tests.
- 2026-12-26 04:31 pm: ca01eaa94 verified; the review of its content was closed before the round; batch 279.
- 2026-12-26 05:30 pm: merged in batch 279 (main d6a30128a), pushed.
