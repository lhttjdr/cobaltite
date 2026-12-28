---
id: T0886
title: CALL - same name twice, parameter that redefines another, RETURN-CODE of a contained program; ENTRY USING, CHAIN, SET TO FALSE
short: CALL 同名参数、CHAIN
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0886-call-same-names
branch: t0886-call-same-names
depends: [T0885]
claims: []
size: M
estimate_h: 3
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Defects 8, 9 and 10 of T0869 (`tasks/T0869-audit-calls.md`, "## Defects": program, output, expected result and page of each).

- 8 to 10: search the manuals first (skill `evidence-search`), then a registered point; run, compiled and Java the same.
- ENTRY USING, CHAIN and SET ... TO FALSE are refused though pages allow them (T0869, Open): say which and implement them; split if large.
- Done for a defect: its rows of design/cases/calls.tsv are `ok` and its programs in apps/cobaltite-cli/tests/call_cases.txt run (`wrong` becomes `yes`), with the neighbour cases added; docs in three languages where they say something of it.
- One commit for each defect.

## Cases

design/cases/calls.tsv; new rows there.

## Time
- 2026-12-29 06:10 → (open) runtime-engineer

## Log

- 2026-12-29 05:45 runtime-engineer: pages read, no code yet. The worktree is at 6408a0c6c (T0885 with batch 292).
  - 8 and 9: HRLHLHDPF602 (ED 2.1 en to 12.0, lrpdf6 of MFE 3.0 and NE 3.1/4.0): "A particular user-defined word must not appear more than once as data-name-1. It may appear more than once" and "must not contain a REDEFINES clause. It may contain a REDEFINES clause": the second of each is the Micro Focus extension, so both forms are valid. "The correspondence between the two lists of names is established on a positional basis"; by reference "as if the formal parameter occupies the same storage area as the argument". Which argument a name given twice has is not told there. A search of the HTML of reference/micro-focus for a header with a name twice found no example. Still to do: PDF books, the web, the evidence record, then the point.
  - 10: HRLHLHCLANU020 calls JSON-CODE and JSON-STATUS implicitly GLOBAL in the outermost program, and says nothing like it of RETURN-CODE, which is zero "when that program is first entered": each contained program has its own.
  - ENTRY USING: HRLHLHPDF902; CHAIN: HRLHLHPDF806. Both pages tell enough to implement them.

- 2026-12-29 runtime-engineer: search, second part (paused for the third round of T0885).
  - Books: IBM Enterprise COBOL 3.1 to 6.5: a name twice is allowed and "the last value passed to it by a CALL" is used; ILE 7.3/7.5: "results are unpredictable"; ISO/ANSI 1985, Fujitsu, ACUCOBOL-GT, RM/COBOL (0460), BS2000 forbid it; cobc 3.2 refuses it with every -std. A parameter with REDEFINES: IBM allows it; ANSI X3.23-1985 (fips-21-2 p. 765): two different arguments gave undefined results.
  - RETURN-CODE of a contained program: IBM LR says implicitly GLOBAL in the outermost program (Enterprise 6.5 p. 50, 3.1 p. 29); cobc 3.2 shares it; HRLHLHCLANU020 does not say so.
  - Name twice, Micro Focus has a syntax message for it: 0345 "the same data-name twice in USING of the parameter list"; explanation in server-express-4.0-sp2/classic/emsynt.htm: "names cannot be repeated in USING", remedy "remove the extra reference". COBCH0345 is in the lists of Visual COBOL 5.0 to 11.0 ja and Enterprise Developer 5.0 to 11.0 ja (mf-toc.html), by title only. The Language Reference (HRLHLHDPF602) marks the repeated name as an extension (OSVS, VSC2, MF). The two pages do not agree, and none tells which argument counts: a point of its own, refused at the default before the run.
  - Still to search: vendor examples (personal-cobol-1.1, copybooks), books of Object COBOL 4.1/4.2 and level-ii, the web.

## Result

## Added by the review of T0869

Defect 10 is a defect (review B). Rows 009 010 103 105 109 145 146 147 are allowed by the pages. The callee that reads RETURN-CODE as argument (review F).
