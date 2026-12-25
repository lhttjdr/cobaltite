---
id: T0505
title: "MF: prototype or method with data but without the header of its section"
owner: grammar-engineer
priority: high
size: S
estimate_h: 1.5
actual_min: 0
progress: 75
state: running
worktree: ../koopa-rs-t0536-mf-grammar-followups
branch: t0536-mf-grammar-followups
depends: T0463
claims: grammar/lowering for prototype and method data division, tests, docs
---

## Brief

The todo item "prototype or method with data but without the header of its section" (docs/todo.md, under T0463) is still open. Find the MF pages (VC 12.0 / 11.0 ja, SE 4.0 SP2 class library) that settle whether a prototype or method may hold data entries without the WORKING-STORAGE/LOCAL-STORAGE/LINKAGE header, implement per page (valid MF code accepted), or register a point. Tests naming the pages; docs en/zh/ja; delete the todo item. Priority high if valid MF code is refused today.

## Time
- 2026-12-25 17:10 → (open) grammar-engineer

## Log

- 2026-12-25 pm: created from T0463 Result (open item outside its title).
- 2026-12-25 17:10 grammar-engineer: started (after T0536 afe469a4f). Pages: call prototype example sample.cpy (HRLHLHEXAM02 ED 2.1 en, VC/ED 3.0-11.0 ja; lhexam02 MFE 3.0, NE 5.0/5.1WP1, SX 4.0SP1/SP2/5.0/5.1WP2; COBOL 3.2 Additional Topics 1994, MPE/iX reprint): 77/01 TYPEDEF entries with no header and ENTRY with no PROCEDURE DIVISION header. Method: opmeth SX 4.0 SP2 "you can declare … Local storage .. Linkage"; opclap SX 4.0 SP2 method "add" `01 newEntry` right after METHOD-ID; PCW 1.1 chararry.cbl setValue the same; managed GUID-2D5E9319 (page GUID-09EFFEEC) local-data-item from 2.1. So both settled, no point to register; method entries = local storage (as the grammar already did).
- 2026-12-25 17:12 Cobol.kg callPrototypeDefinition: `[procedureDivision | %only(MF) (%at ENTRY) headlessProcedureDivision]` (ENTRY without header; before, the prototype had no rule for it; not measured whether it was skipped or water before the change); comments in methodData cite opmeth/opclap/GUID-2D5E9319. Tests: dialects micro_focus_call_prototype_without_headers_hrlhlhexam02 (MF:3.2, SX4.0SP2, 16, 19, MF; 5 entries + procedureDivision/entryStatement inside callPrototypeDefinition, nothing skipped), dialects micro_focus_method_data_without_section_header_opmeth (localStorageSection starts with the entry, ends before LINKAGE), interp objects micro_focus_method_data_without_section_header_opmeth (headerless = LOCAL-STORAGE SECTION, each call from VALUE, default/SX2.0/SX4.0SP2/16, no OOCTRL). EC2: dialects 165/165, interp objects 1/1. Docs en/zh/ja: typedef.md, compatibility/oo-micro-focus.md, evidence README section; todo item deleted. progress 75 (full related tests running).

## Result

## Notes for others
- 2026-12-25 16:53 pm: dispatched with T0536 (same grammar), same agent and branch, after it.
