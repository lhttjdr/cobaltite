---
id: T0899
title: Audit of finished work - Conditions and control flow: IF, EVALUATE, PERFORM, 88, GO TO, sections
short: 补查：控制流程
after: [T0867]
state: review
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0899-audit-control-flow
branch: t0899-audit-control-flow
depends: []
claims: [design/cases/control-flow.tsv]
size: M
estimate_h: 2
actual_min: 39
progress: 100
updated: 2026-12-29 02:35
commits: [e60790517]
---

## Brief

One area of the audit; how: tasks/T0872-audit-other-areas.md ("How an audit is done"). Defects are noted, not corrected; the PM makes the tasks.

Area: abbreviated conditions, class and sign conditions, 88 with THRU and SET, EVALUATE in all forms, PERFORM THRU, VARYING AFTER, overlapping and recursive ranges, EXIT PERFORM, ALTER, falling through, NEXT SENTENCE.

## Cases

## Time
- 2026-12-29 01:28 → 01:34 grammar-engineer (6 min; stopped for the return of T0867)
- 2026-12-29 02:02 → 02:35 grammar-engineer (33 min)

## Log
- 2026-12-29 02:01 grammar-engineer: 138 rows with programs and expected output drafted from the pages (ED 2.1), nothing run: ~/.cobaltite/patches/batch291/t0899-draft/rows.py. Left: write control_cases.txt, control-flow.tsv and the test control_cases.rs (as call_cases.rs of T0869), run on i-062e733718aeab4a7, design page, defects. Nothing in the worktree yet.

## Defects

Ids are rows of design/cases/control-flow.tsv; the program and the expected output of each are in apps/cobaltite-cli/tests/control_cases.txt. Micro Focus, all three ways unless it says otherwise. Nothing is corrected.

Silent wrong results:
1. **Recursive PERFORM loses the way back** (125, 126; HRLHLHPDFB01: "recursion (a PERFORM statement performing a procedure containing it) is allowed"). `P. ADD 1 TO I ~a~ IF I < 3 PERFORM P END-IF ~b~.` shows aaabb, expected aaabbb. run and compiled; Java is right. Cause by reading: cobaltite-interp lib.rs, `End::Perform`: an active PERFORM which is executed again is taken as left by a GO TO, and the stack is cut (`again` is only true for parameterized sections). Likely also: PERFORM of SQL WHENEVER, SORT procedures and reports, which set `again: false` too.
2. **NOT before an abbreviated >= or <= is taken over by the next object** (056, 057, 059; HRLHLHPDF60Q, two of the examples of the page). `A EQUAL B OR NOT >= C OR D`: expected A = B OR NOT (A >= C) OR A >= D; 53 of 81 combinations true instead of 73. WHEN of EVALUATE has it too (run by hand: A = 0, `WHEN = 5 OR NOT >= 0 OR 0` is not taken; no row yet). Likely also: SEARCH WHEN and PERFORM UNTIL, which use the same conditions.
3. **SET condition-name TO TRUE honours JUSTIFIED** (038; HRLHLHPDFC03, HRLHLHPDF40R). X(3) JUSTIFIED RIGHT, value "A": `[  A]`, expected `[A  ]`. VALUE of such an item is right (run by hand).
4. **Class condition of a group of length zero is reversed** (026; HRLHLHPDF60H): without NOT false, with NOT true; we give the opposite, which is right only with ZEROLENGTHFALSE (027).
5. **Java leaves out OLDNEXTSENTENCE** (076; HRCDRHCDIR4Q): shows c, expected bc. Java only.

Valid code refused:
6. An integer in COMP, COMP-3 against characters (013; HRLHLHPDF60C: "can be compared when their usage is not the same").
7. NUMERIC of COMP, COMP-5, COMP-X (021; HRLHLHPDF60H).
8. SET condition-name TO FALSE (042, 043; HRLHLHPDFC03); the same as calls-216 of T0869.
9. WHEN with a class condition without the operand (089, 090, 091, 093; HRLHLHPDF903); the grammar has a TODO for it (Cobol.kg, `def object`). The message "NUMERIC is not defined" misleads.
10. A condition-name with a nonnumeric literal for PIC 9 BLANK WHEN ZERO, which is numeric-edited (039; HRLHLHPDF404, 40R).

Wrong Java:
11. PERFORM VARYING of a table element makes Java that javac refuses (111; HRLHLHPDFB01).

Invalid code accepted:
12. NUMERIC of an alphabetic item runs and is false (030; HRLHLHPDF60H: "cannot be used").

Java refuses (not yet, told): EXIT SECTION 119; PERFORM-TYPE 128 to 131, 133; GO TO without a name 140.

## Result

- e60790517 (tip e3e36c131, main merged in): design/control-flow.md, design/cases/control-flow.tsv (146 rows: 118 ok, 9 refused, 19 defect), the programs in control_cases.txt, the test control_cases.rs. It ties rows and programs both ways, and fails when a row marked `wrong` holds or one marked `no` is no longer refused in Java.
- Expected results are from the pages of ED 2.1 (PERFORM-TYPE: HRCDRHCDIR53, ZEROLENGTHFALSE: HRCDRHCDIR7G, read in ED 10.0). While running, drafts were changed only where the program itself was malformed or mixed two subjects, which now have a row each, and for the word looked for in the message of 014.
- precheck of the tip ok (33 passed, 0 failed). Not run: golden, NIST, the whole workspace.
- Lint was run over the programs by a script which is not in the repository: nothing that a row expects to be shown is told as never executed. The graph was not compared.
