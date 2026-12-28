---
id: T0993
title: Micro Focus - FP-ROUNDING, DE-EDIT, ODOOSVS, NATIVE EBCDIC, IDENTIFIERLEN 30: valid values refused
short: MF：5 个指令的有效值被拒绝
state: planned
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0993-mf-points
branch: t0993-mf-points
depends: [T0968]
claims: [rules of these directives, UAR001, UDI033, UDI014]
progress: 0
batch: 294
---

## Brief

Defects 21 to 23 of T0896 (table there): FP-ROUNDING with floating items (UAR001), DE-EDIT"1" (UDI033), ODOOSVS (UDI014), NATIVE"EBCDIC" alone, IDENTIFIERLEN"30". Research first (manual-researcher), then implement what the pages settle and keep the rest registered.

## Log
- 06:55 research done, commit 9e6393163 (docs/evidence/micro-focus.md, seven sections from #mf-fp-rounding). Implementation not started; state back to planned for the owner.
- 06:59 grammar-engineer: case table and design page written, uncommitted (design_cases not run): design/mf-directive-values.md, design/cases/mf-directive-values.tsv (MDV-001 to 040). An area of their own, as the branch lacks mf-directives.md, which T0967 and T0968 change. SC28-6483-2 pp. 169-172 read for the ODOOSVS rows. For the PM: the first example of FP-ROUNDING stores into COMP-1 (UAR001), see the page's last lines.

## Time
- 2026-12-29 06:48 → 06:55 manual-researcher (research, worktree koopa-rs-t0993-mf-points)
- 2026-12-29 06:58 → 06:59 grammar-engineer (table and page, no machine)

## Result

Research (evidence: docs/evidence/micro-focus.md in the branch). To implement, with the tests that pin it:

1. FP-ROUNDING, #mf-fp-rounding: the choice round/cut is settled; UAR001 stays for the digits of COMP-1/COMP-2 items and storing back. Tests: the two examples of HRCDRHCDIR8R (MDR-065 to 072). The first example has a COMP-1 receiver: only the fixed-point receiver is settled there; whether it may run by default although UAR001 covers storing into COMP-1 is for the owner/PM.
2. DE-EDIT"1", #mf-de-edit: only contents all digits (30456 against 00034, HRCDRHCDIR2K), sending to an integer unsigned item. All else stays UDI033, refused at run time by content or as now.
3. ODOOSVS, #mf-odoosvs: settled for MOVE to the object, MOVE to its group, READ, arithmetic. Stays refused (UDI014): use before the first change, change through REDEFINES/RENAMES, by CALL, ACCEPT, STRING and the like. Rests on IBM SC28-6483-2, which the Micro Focus page only refers to ("OS/VS COBOL compatible processing"); the PM may want to confirm that this counts. Tests: SALARY-HISTORY (p. 169), RECORD-1/TABLE-3 at READ, group MOVE to REC-1 (old length, then new), GROUP-ITEM-1 (p. 172).
4. NATIVE"EBCDIC" alone, #mf-native-ebcdic-alone: "1" > "A" (MDR-028), SORT without COLLATING SEQUENCE, indexed keys stay ASCII. Pages HRCDRHCDIR4I, HRLHLHPDF204, HRLHLHPDF205. ALPHABET IS EBCDIC in PROGRAM COLLATING SEQUENCE is refused today for the same order. Bytes outside ASCII: not told, stay refused.
   IDENTIFIERLEN"30", #mf-identifierlen-short: cut, not refuse (GUID-E0DE015B, MDR-287); same first 30 characters = same name.
5. COMP-6"1", #mf-comp-6-binary: null bytes on the left. Tests: 9(5) 1234 = 00 04 D2, S9(6) 123456 = 01 E2 40 (compatibility-guide-37), 9(11) has 5 + 1 bytes, REDEFINES of the item alone begins after the null byte (compatibility-guide-32). COMP-6"2": 123 = 01 23 (BKRTRFDATAS043).

Docs to correct then: option-effects.md (ODOOSVS "None of these ... says which changes count"; IDENTIFIERLEN; NATIVE"EBCDIC" without CHARSET; COMP-6), unspecified-behaviour.md UDI014 and UDI033, options.md, design/cases.

New pages for reference/: ~/.cobaltite/patches/batch294/reference/visual-cobol-12.0-en/ (six) and ibm/ (two texts from the Internet Archive, OCR).

## Notes for others

## Decision (pm, 2026-12-29 06:55)
ODOOSVS: the Micro Focus page refers to the processing of OS/VS COBOL, so IBM's OS/VS COBOL guide SC28-6483-2 counts as evidence for it; cite both pages. Research: 9e6393163 in t0993-mf-points.
