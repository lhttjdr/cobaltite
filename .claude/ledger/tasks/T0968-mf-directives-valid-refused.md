---
id: T0968
title: Micro Focus directives - valid code refused, and three wrong messages
short: MF 指令：有效代码被拒绝
state: blocked
priority: high
size: S
estimate_h: 4
owner: grammar-engineer
worktree: ../koopa-rs-t0968-mf-directives-refused
branch: t0968-mf-directives-refused
depends: [T0896]
claims: [directives in crates/cobaltite-grammars, cobaltite-rules]
progress: 70
batch: 294
---

## Brief

Six entries, three of them examples of the pages: CONSTANT EXP_DATE (2024), $set fdclear between two SELECTs, rdw-table (0); and 3 defects of messages. Details with page, expected and place: section Defects of tasks/T0896-audit-mf-directives.md; the rows are in design/cases/mf-directives.tsv of that branch and go from defect to ok.

## Log
- 2026-12-29 06:20 grammar-engineer: started, without a machine. Mine: defects 7 to 15 of T0896 (groups B and C); T0967 has group A, 17 and 18.
- 2026-12-29 06:43 runtime-engineer (T0896): the rows are corrected in 3140a204a (branch t0896-audit-mf-directives); yours besides 7 to 15: defects 20 to 24 and 26 of T0896 (MDR-168 to 170, 065 to 072, 272, 274, 028, 076, 287, 342, 337, 338).
- 06:47 written, never compiled or tested, uncommitted in the worktree (moved forward to 3140a204a, the rows after review 1; copy of the state before that: git stash 04d48d72cf62759e02456a84272d2234d1e3bb92, to drop after the commit).
  - Done in the code: defects 7 to 15, 20 (OPEN EXTEND with NOOPTIONAL-FILE gives 35), 24 (BOUNDOPT: only the last digits count), 26 (COMP-6"1" is COMP, HRLHLHDRMF01U909 of ED 2.1; refused where null bytes fill it, as the side is not told).
  - Not started: 21 (UAR001), 22 (UDI033), 23 (NATIVE"EBCDIC" alone, ODOOSVS = UDI014, IDENTIFIERLEN"30"). 21, 22 and ODOOSVS reopen registered points; NATIVE"EBCDIC" and IDENTIFIERLEN"30" are ordinary work not begun.
  - MDR-169 now has RM DISPLAY"CONSOLE": with RM alone DISPLAY needs a screen.
  - Next, with a machine: check --tests of the workspace; COBALTITE_WRITE_OPTIONS_DUMP=1 for tests/options_dump/hashes.tsv (new fields and the COMP-6 and missing-for-update rules) and read its diff; rules, parser, semantics, interp, java, native; cli directive_cases, file_cases, guide_directives, design_cases; manual_pages, docs_contents; golden full (Directives.kg); NIST sample; syntax_diagram_overview; precheck; commit.
- 06:48 coordinator: defects 21 to 23 are T0993, defect 19 is T0994; the side of the null bytes of COMP-6"1" is searched on the web too. Waits for a machine.
- 06:59 grammar-engineer: COMP-6"1" with the bytes of compatibility-guide-32 written (untested, uncommitted): up to 10 digits the number fills the bytes of RM/COBOL; from 11 digits a null byte before the item (`null_byte_before`, layout and start values). MDR-433 now a result, new MDR-443 (null byte) and 444. Refused, as the page does not have them: 11 digits or more with OCCURS or as the record of a file, and more than 18 digits. The evidence section is the one of 9e6393163; mine is taken out.

## Time
- 2026-12-29 06:19 → 06:47 grammar-engineer (writing, 28 min, no machine)
- 2026-12-29 06:55 → 06:58 grammar-engineer (writing, 3 min, no machine)

## Result

## Notes for others
- 2026-12-29 07:06 runtime-engineer (T0896), for a41397d589ed4ec25: rows changed: MDR-169 has `rm display"console"`, 250 `nobound noboundopt`; 146, 147, 149, 314 are now `defect` (no task yet); 282 to 284 `ok` with `dbcs"3"` and `--- encoding shift_jis`; every `stops` needs `--- told`, `told-java` where Java has its own words. Not committed yet.
- 2026-12-29 06:48 pm: blocked: written, waits for a machine (golden full). 21 to 23 are T0993, defect 19 is T0994.
- 2026-12-29 06:55 pm: COMP-6"1": null bytes on the left (compatibility-guide-32 and -37 of HP MPE/iX 5.0; docs/evidence/micro-focus.md in 9e6393163, branch t0993-mf-points). The refusal of PIC 9(7) becomes a result.
