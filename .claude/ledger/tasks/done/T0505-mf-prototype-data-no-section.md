---
id: T0505
title: "MF: prototype or method with data but without the header of its section"
owner: grammar-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 21
progress: 100
state: merged
worktree: ../koopa-rs-t0536-mf-grammar-followups
branch: t0536-mf-grammar-followups
depends: T0463
claims: grammar/lowering for prototype and method data division, tests, docs
commits: [d78273309, b744c8766, b66ed7f79]
updated: 2026-12-25 17:35
---

## Brief

The todo item "prototype or method with data but without the header of its section" (docs/todo.md, under T0463) is still open. Find the MF pages (VC 12.0 / 11.0 ja, SE 4.0 SP2 class library) that settle whether a prototype or method may hold data entries without the WORKING-STORAGE/LOCAL-STORAGE/LINKAGE header, implement per page (valid MF code accepted), or register a point. Tests naming the pages; docs en/zh/ja; delete the todo item. Priority high if valid MF code is refused today.

## Time
- 2026-12-25 17:10 → 17:18 grammar-engineer (8 min)
- 2026-12-25 17:22 → 17:32 grammar-engineer (10 min)
- 2026-12-25 17:32 → 17:35 grammar-engineer (3 min)

## Log

- 2026-12-25 pm: created from T0463 Result (open item outside its title).
- 2026-12-25 17:10 grammar-engineer: started (after T0536 afe469a4f). Pages: call prototype example sample.cpy (HRLHLHEXAM02 ED 2.1 en, VC/ED 3.0-11.0 ja; lhexam02 MFE 3.0, NE 5.0/5.1WP1, SX 4.0SP1/SP2/5.0/5.1WP2; COBOL 3.2 Additional Topics 1994, MPE/iX reprint): 77/01 TYPEDEF entries with no header and ENTRY with no PROCEDURE DIVISION header. Method: opmeth SX 4.0 SP2 "you can declare … Local storage .. Linkage"; opclap SX 4.0 SP2 method "add" `01 newEntry` right after METHOD-ID; PCW 1.1 chararry.cbl setValue the same; managed GUID-2D5E9319 (page GUID-09EFFEEC) local-data-item from 2.1. So both settled, no point to register; method entries = local storage (as the grammar already did).
- 2026-12-25 17:12 Cobol.kg callPrototypeDefinition: `[procedureDivision | %only(MF) (%at ENTRY) headlessProcedureDivision]` (ENTRY without header; before, the prototype had no rule for it; not measured whether it was skipped or water before the change); comments in methodData cite opmeth/opclap/GUID-2D5E9319. Tests: dialects micro_focus_call_prototype_without_headers_hrlhlhexam02 (MF:3.2, SX4.0SP2, 16, 19, MF; 5 entries + procedureDivision/entryStatement inside callPrototypeDefinition, nothing skipped), dialects micro_focus_method_data_without_section_header_opmeth (localStorageSection starts with the entry, ends before LINKAGE), interp objects micro_focus_method_data_without_section_header_opmeth (headerless = LOCAL-STORAGE SECTION, each call from VALUE, default/SX2.0/SX4.0SP2/16, no OOCTRL). EC2: dialects 165/165, interp objects 1/1. Docs en/zh/ja: typedef.md, compatibility/oo-micro-focus.md, evidence README section; todo item deleted. progress 75 (full related tests running).
- 2026-12-25 17:18 EC2 on d78273309's tree: check --workspace --tests 0 warnings; parser diagrams 10/10, issues 70/70; rules manual_pages 3/3; -p cobaltite-semantics -p cobaltite-interp 64 binaries ok, 0 FAILED; NIST samples 5/5; COBALTITE_GOLDEN=full golden 3/3 (no expectation changed). Committed d78273309. progress 100.
- 2026-12-25 17:21 reviewer: must-fix (d78273309). The headless ENTRY now parses as entryStatement, whose USING operands are dataName (Cobol.kg 5918); resolve.rs:303 resolves every dataName and resolve.rs:817 issues NAMES_TYPE_AS_ITEM (Sure) "INT is a type, which is not a data item" for a TYPEDEF name. So `cobaltite check` of the manual sample (ENTRY ... USING BY VALUE INT ... PAIR RETURNING INT) most likely gives 4 false errors; the new dialects test only checks parser objections, no semantics test reaches it. Needs a cobaltite-semantics test (model issues of the HRLHLHEXAM02 sample = none) and the fix (names in ENTRY/PROCEDURE DIVISION USING of a call prototype are types). Grammar change itself is MF-only (%only(MF) inside callPrototypeDefinition, which needs IS EXTERNAL; GC excluded) and no looser than the headed form. Nit: typedef.md says HRLHLHEXAM02 of 2.1 to 11.0 while the evidence README says the Japanese 2.1-2.3U2 page is HRLHLHEXAM01.
- 2026-12-25 17:26 grammar-engineer: review fix. (1) resolve.rs: in a call prototype, a name under entryStatement or the procedure division header may be a type (no NAMES_TYPE_AS_ITEM). (2) Found a second defect behind it: build.rs never built the headerless entries of a call prototype (only dataDivision), so its TYPEDEFs were "not defined" for the prototype and for later programs, before and after d78273309; now walked as entries (section WorkingStorage: a prototype is never lowered). Test semantics typedef micro_focus::types_as_parameters_of_a_call_prototype_hrlhlhexam02 (headless and with headers: no issue in any program; DISPLAY of a type in a program still NAMES_TYPE_AS_ITEM) 19/19. (3) Nit: HRLHLHEXAM02 of 3.0-11.0 (and English 2.1), HRLHLHEXAM01 of Japanese 2.1-2.3U2 in typedef.md en/zh/ja, Cobol.kg comment, dialects.rs comment; typedef.md also states the type parameters. Found, for the PM: sample.cpy writes level-77 TYPEDEFs, but HRLHLHPDF40P's syntax rule says TYPEDEF only at level 01, and build.rs raises TYPES_TYPEDEF_LEVEL on 77 (so the manual's sample still gets 2 such errors in check). The test uses 01; whether 77 is allowed is a manual conflict (example vs rule) to decide, not changed here.
- 2026-12-25 17:31 EC2 on b744c8766's tree: check --workspace --tests 0 warnings; semantics+interp 64 binaries ok, 0 FAILED; parser dialects 165/165, issues 70/70; rules manual_pages 3/3; NIST samples 5/5; golden full 3/3. Committed b744c8766. progress 100.
- 2026-12-25 17:34 grammar-engineer: re-review fix b66ed7f79: types_as_parameters_of_a_call_prototype_hrlhlhexam02 also checks an ordinary program with ENTRY "E" USING S, PROCEDURE DIVISION USING S and RETURNING S, each reporting "S is a type, which is not a data item". EC2 typedef 19/19, check -p cobaltite-semantics --tests 0 warnings.
- 2026-12-25 17:32 reviewer: re-review b744c8766 must-fix (small). resolve.rs exemption is right (program node has callPrototypeDefinition AND name under entryStatement or procedureDivision header); build.rs walks only the top-level recordDescriptionEntry children of a headerless prototype (headed form keeps dataDivision path, no double build); other programs see only is_type items, per HRLHLHPDF40P; docs en/zh/ja and HRLHLHEXAM01/02 nit fixed. Missing: the negative case at the exemption place. The test only checks DISPLAY S in an ordinary program, which never meets the entryStatement/header conjunct; dropping the has_child("callPrototypeDefinition") check would still pass. Add e.g. ENTRY "E" USING S and PROCEDURE DIVISION USING S (and RETURNING S) in an ordinary program expecting "S is a type, which is not a data item".
- 2026-12-25 17:35 reviewer: b66ed7f79 PASS. The negative loop runs ENTRY "E" USING S, PROCEDURE DIVISION USING S and PROCEDURE DIVISION RETURNING S in an ordinary MF program and expects NAMES_TYPE_AS_ITEM; each meets the entryStatement/header conjunct of resolve.rs:819, so dropping the callPrototypeDefinition condition fails all three. T0505 and T0536 ready for the batch.

## Result
Review fix b744c8766: call-prototype headerless entries are now built (TYPEDEFs defined); names in USING/RETURNING of its ENTRY and procedure division header may be types (semantics test, both forms). Open for the PM: sample.cpy uses level-77 TYPEDEF, which HRLHLHPDF40P's rule forbids; check still reports TYPES_TYPEDEF_LEVEL on it.
Both cases are settled by pages; no point registered. Call prototype: entries without any header and ENTRY without the PROCEDURE DIVISION header (sample.cpy of HRLHLHEXAM02 2.1-11.0, lhexam02 SX 4.0 SP2 and others, COBOL 3.2 Additional Topics); the grammar now takes the headerless ENTRY (`%only(MF) (%at ENTRY) headlessProcedureDivision`). Method: entries right after METHOD-ID are local storage (opmeth SX 4.0 SP2; opclap "add"; PCW 1.1 chararry.cbl; managed GUID-2D5E9319/GUID-09EFFEEC), which the grammar already did. Tests: dialects micro_focus_call_prototype_without_headers_hrlhlhexam02, micro_focus_method_data_without_section_header_opmeth; interp objects micro_focus_method_data_without_section_header_opmeth. Docs en/zh/ja: typedef.md, compatibility/oo-micro-focus.md, evidence README; todo item deleted (en only exists). No compatibility table cell concerns it.

## Notes for others
- 2026-12-25 16:53 pm: dispatched with T0536 (same grammar), same agent and branch, after it.
- 2026-12-25 17:18 pm: afe469a4f/d78273309 verified; review dispatched.
- 2026-12-25 17:22 pm: review must-fix (typedef names in prototype USING raise NAMES_TYPE_AS_ITEM; semantics test needed) + HRLHLHEXAM01 nit. Sent back.
- 2026-12-25 17:32 pm: b744c8766 verified; re-review sent. Level-77 TYPEDEF conflict -> T0549 research.
- 2026-12-25 17:33 pm: re-review must-fix (negative tests for ENTRY/PD USING/RETURNING of a type in an ordinary program). Sent back.
- 2026-12-25 17:34 pm: b66ed7f79 verified; re-review sent.
- 2026-12-25 17:35 pm: PASS; ready-to-merge (t0536-mf-grammar-followups b66ed7f79).
- 2026-12-25 18:38 pm: merged in batch 267 (main 1b7641b8d).
