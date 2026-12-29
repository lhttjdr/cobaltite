---
id: T0917
title: Audit of finished work - data description entries and the structure of programs
short: 补查：数据定义和程序结构
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0917-audit-data-descriptions
branch: t0917-audit-data-descriptions
depends: [T0889]
claims: [apps/cobaltite-cli/tests/data_cases.rs, apps/cobaltite-cli/tests/data_cases.txt, design/cases/data-descriptions.tsv, design/data-descriptions.md, design/open-forms/data-description.txt, apps/cobaltite-cli/tests/structure_cases.rs, apps/cobaltite-cli/tests/structure_cases.txt, design/cases/program-structure.tsv, design/program-structure.md, design/open-forms/program-structure.txt]
size: M
estimate_h: 3
progress: 50
---

## Brief
Method: tasks/T0872-audit-other-areas.md, "How an audit is done". Lists design/open-forms/data-description.txt (about 310 forms) and program-structure.txt (about 330). Forms go off the list when rows name them (design/README.md, "Forms").

## Cases
Table design/cases/data-descriptions.tsv (branch, uncommitted), rows DAT-001 to DAT-323: 170 ok, 77 defect, 75 refused, 1 unsettled (DAT-087). Which rows had a test before was not looked for. Programs in apps/cobaltite-cli/tests/data_cases.txt; made by /home/demo/.cobaltite/t0917/gen.py from rows1.py to rows5.py there: change the rows there, not the files.

## Defects
Seen with the binary of main of 00:53. The diff from it to batch293 (6392beb6e) in semantics, ir and grammars was read: only DAT-302 (`**`, B-AND, B-OR, B-XOR in level 78) is changed by it and stands as ok, by reading. Still to be run on batch293. Pages: Enterprise Developer 2.1 en unless named. S = silent wrong result, F = what the page forbids is executed without a word, V = valid code refused, M = message.

1. **S, BLANK WHEN ZERO with asterisks** (DAT-108; HRLHLHPDF404: the asterisks override). Zero in `PIC **** BLANK WHEN ZERO` shows `[    ]`, page `[****]`; run, compiled, Java. Runtime `edit.rs` (`zero_fill`, `edit_by_symbols`), Cobol.java about 3566.
2. **S, a pointer without VALUE is not NULL** (DAT-054; HRLHLHPDF40R, the sentence has only the mark ISO2002: weigh it). `IF P = NULL` is false at the start.
3. **F, with an effect on the result**: MOVE to a CONSTANT item (DAT-273, GUID-7F6B6B3B ED 10.0 ja; CONSTANT at level 02: 274); REDEFINES past other storage (121, HRLHLHPDF40K); level 78 with LENGTH OF a group not complete, gives the full 4 (211), or of a later name (212; both HRLHLHPDF40R); PICTURE of a group is dropped (186, HRLHLHPDF40G); OCCURS 5 TO 2 (199) and DEPENDING ON an item with decimals (200, HRLHLHPDF40F).
4. **F, the other rules of the pages**, each a check in semantics and a refusal of the three ways:
   - USAGE (HRLHLHPDF40Q): 023, 052, 062, 063, 064, 065, 073, 074, 075. SIGN (HRLHLHPDF40M): 099, 321. JUSTIFIED (HRLHLHPDF40B): 103, 104, 105. BLANK WHEN ZERO: 109.
   - REDEFINES and RENAMES (HRLHLHPDF40K, 40L): 122, 133, 134, 135. VALUE (HRLHLHPDF40R): 138, 139, 140, 145, 223, 238. Level 88: 169, 170, 174, 175.
   - EXTERNAL and GLOBAL (HRLHLHPDF402, 409, 40A, 306): 240, 241, 242, 248, 249, 255. GROUP-USAGE: 265, 266. PROPERTY in a program: 282.
5. **V, common code first**: level 78 with LENGTH OF or START OF a qualified or subscripted name does not parse (203, 206, 298, 299; HRLHLHPDF40R); USAGE of a group with nonnumeric items in it (051, HRLHLHPDF40Q); no PICTURE, only VALUE (188, HRLHLHPDF402); an item after a variable table without ODOSLIDE (195, HRLHLHPDF40F), with it only in Java (196); level 88 of COMP-1 (173); SET TO FALSE (166, 167; known in the docs, see T0988); INITIALIZE to VALUE in the Linkage Section (284, HRLHLHPDF90B); ANY LENGTH (260, HRLHLHPDF403).
6. **V, rarer**: table VALUE FROM (156 to 160); external floating-point (151 to 153, HRLHLHPDF40G); FLOAT-SHORT, FLOAT-LONG (028, 031); RENAMES of a level 66 (130); Thread-Local-Storage (252); LENGTH OF a floating-point literal (303, ED 7.0 en); control literals `C""` (309, VC 12.0 en); USAGE BIT only in run (077, 268).
7. **M, "the length of X is not known"** where the usage or clause is not supported (067 to 070, 233, 261 to 263, 267, 278 to 281): it has to name the usage.
8. **S, `analyze --dialect MF` with sources and no project** (not a row): lengths by other rules, S9(1) COMP 2 bytes, page and `layout` 1; right with a cobaltite.toml. The cause was not looked for in batch293.

## Time
- 2026-12-29 08:16 → 2026-12-29 09:05 runtime-engineer (49 min)
- 2026-12-29 09:06 → (open) runtime-engineer

## Log
- 2026-12-29 09:05: list data-description.txt from 331 to 65 forms; the 65 are classes, screens, reports, communication, sort files, PROPERTY and like. program-structure.txt (357 forms) is not begun. Test file, table and page written; nothing compiled, no test run, nothing committed.
- 19 rows cite HRLHLHPDF40Q and 40R of ED 7.0 en. `tests/pages/editions.tsv` of batch293 does not have them in that edition, that of T0997 does: `design_cases` fails until T0997 is merged.

## Result
Not finished: needs a machine, then a commit. To run: cargo check --tests of cobaltite-cli (warnings); `-p cobaltite-cli --test data_cases`; `-p cobaltite-rules --test design_cases --test every_form --test manual_pages`; precheck. Then program-structure.txt.
