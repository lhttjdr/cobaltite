---
id: T0899
title: Audit of finished work - Conditions and control flow: IF, EVALUATE, PERFORM, 88, GO TO, sections
short: 补查：控制流程
after: [T0867]
state: ready-to-merge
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

## Review 1 (RETURN)

T0899 review: RETURN (table and expectations; no product code involved)
Method: reading only, nothing was run. All programs in control_cases.txt were read, except rows 002, 003, 005 and 012. The counts and checksums of 046-066 (except 052 and 057, which repeat 051 and 056) were recomputed independently and are all right.

**For T0927**

| Defect | Rows | Verdict |
|---|---|---|
| 1 | 125, 126 | start; settle point 2 first |
| 2 | 056, 057, 059 | start |
| 3 | 038 | start |
| 4 | 026, 027 | **do not start** (point 1) |
| 5 | 076 | start |
| 11 | 111 | start |

**Confirmed, defects 1 to 5 and 11**

1. **026, 027 (defect 4): two pages contradict each other, so the expectation is not supported.**
   - HRLHLHPDF60H: the class test of a zero-length group is false without NOT, and ZEROLENGTHFALSE "reverses" it.
   - HRCDRHCDIR7G says the opposite. It opens with "Changes the way that class tests involving zero-length items are carried out". When set, "all comparisons ... return false; when it is not set, they all return true. For conformance to ANSI you must set" it.
   - English text of the directive page: reuze-developer-6.0d/t0424/rhcdir7g.htm; the same in cyadir of Object COBOL 4.1.
   - ISO FCD 2001 (class condition, GR 1 and 2) has false without NOT. So "ANSI needs the directive" means that the default is true, which is what we do today.
   - 7G's comment names only comparisons, so it does not settle the class test either.
   - Needed: both rows `unsettled`, a registered point, and a record in docs/evidence. 027 is `ok` only because the class test never reads the directive (`fn class`, cobaltite-ir/src/conditions.rs:419).

2. **125, 126 (defect 1): the expectation is right, but the look-alike has no row.**
   - The sentence allowing recursion stands from COBOL for UNIX 5.0 (HP) to ED 2.1, under MF only. PERFORM-TYPE "MF" (the default) keeps "innermost only". I found no RECURSE or stack setting for it.
   - The code to be corrected (cobaltite-interp lib.rs, `End::Perform`) also serves a PERFORM left by GO TO and executed again.
   - Run-time error 154, "PERFORM nested too deeply (Fatal)", "usually results if you have used GO TO to jump out of the range of a PERFORM" (emrunt of Server Express 2.0; 4.0 SP2 in Japanese). So Micro Focus keeps such PERFORMs on the stack. The table does not cite it.
   - Rows needed before the code:
     - P left by GO TO and performed again, then its end is reached, then P is fallen into later. The old entry would now come back; today it is cut.
     - The same in a long loop: memory, and what happens at a depth no page gives.
     - Recursion through THRU, a section, and TIMES / VARYING.
     - Recursion under OSVS and RM, which is refused.
   - Existing tests that must hold: `jumps` (programs.rs, 900 times) and `perform_types` (micro_focus.rs:2126).

3. **056, 057, 059 (defect 2): right.**
   - The same rule and examples are in COBOL for UNIX 5.0, Net Express 3.1 to 5.1, Server Express 1.0, and ED 2.1 to 11.0.
   - ISO FCD 2001 has the same rule in GR 2a, but its list of changes (item 23) says NOT before these operators is prohibited. So the rows hold for dialect MF; do not extend them to ISO2002.
   - Missing rows:
     - WHEN, SEARCH WHEN and PERFORM UNTIL.
     - NOT LESS THAN OR EQUAL TO in words.
     - `A NOT >= B OR C`, with the subject written. 60Q reads NOT as logical, 60A as part of the operator: decide this before the code.
     - NOT before `<>`, EXCEEDS, EQUALS and UNEQUAL, which are not in 60Q's list.

4. **038 (defect 3): right.** HRLHLHPDFC03 with 40R ("independent of any BLANK WHEN ZERO or JUSTIFIED"); the same wording in Object COBOL 4.1, Net Express 3.1 to 5.0 and Server Express 1.0.
   - Add `IF XA` after the SET. By the page it is true; with today's `[  A]` it is false.
   - Add the FALSE literal with JUSTIFIED.
   - Add a numeric literal 0 on a BLANK WHEN ZERO item. 40R says both "as if moved" and "independent of BLANK WHEN ZERO": unsettled.

5. **076 (defect 5): right in all editions read.** Missing: ELSE NEXT SENTENCE, SEARCH WHEN ... NEXT SENTENCE, and the directive changed in mid-source (`$SET: Any`). The setting looks program-wide in statements.rs:517, so try that one in all three ways.

6. **111 (defect 11): right.** The page's sentence also names the AFTER, FROM and BY items; none of them has a subscripted row.

**Confirmed, the rest of the table**

7. **119, 128-131, 133, 140** are `ok` with Java `no`. By cases.md they are defects. `rows_and_programs` in control_cases.rs enforces the old rule (`defect` only with `wrong`) and has to change too.

8. **132: Java `yes` is false.** Java refuses every PERFORM-TYPE other than MF (cobaltite-java/src/lib.rs:400), and the case has no `--- told`, so any refusal passes. It is `no`, like 133.

9. **Refusal tests that prove nothing.** 028-031 look for the message part "N", which almost any message contains. 068, 099, 117 and 132 look for nothing, so a syntax error would pass. Each needs words of its own refusal.

10. **PERFORM-TYPE rows name no edition where it matters.** For OSVS and those like it, the end of a section is "the same point" as the end of its last paragraph in Server Express 4.0 and ED / VC 2.1 to 4.0, but "a separate point" in Server Express 4.0 SP2 and ED / VC 5.0 to 11.0.
    - No row shows this.
    - The test `perform_type_ends_of_sections_hrcdrhcdir53` (micro_focus_dialects.rs:305) has VC-2.1, 3.0 and 4.0 as separate, against their Japanese pages. This needs a task of its own.
    - No rows for OS390, VSC2, or a third PERFORM with the same end.

**Doubts**

11. **067**: HRLHLHPDF60Q001 speaks of arithmetic expressions and functions, not subscripts, and lists the truth of all simple conditions before the combined ones. Short-circuit needs another source, or a registered point.
12. **045**: "off at the start" is not on 60J, which says the operator sets the switches. It needs the page on run-time switches.
13. **013 (defect 6)**: 60C supports it (Object COBOL 4.1 to ED 10.0). But the ED message list has COBCH0379 "Non-DISPLAY numeric data cannot be compared with alphanumeric data"; only its title is published. Record it. Missing: a negative packed item, and a binary value beyond its PICTURE.
14. **030 (defect 12)**: 60H supports the refusal. COBCH0658 "NUMERIC class test on ALPHABETIC item" exists, severity not published. Programs that run today would stop: say so in the report and the guide.

Defects 7 to 10: expectations right. The phrase FALSE and partial expressions are already in Object COBOL 4.1.

**Other cases with no row**
- NUMERIC of a group with signed items (allowed, 60H).
- A class-name test of a numeric item (not allowed, 60H).
- NUMERIC of COMP with a value beyond its PICTURE.

**Proposed lines for cases.md**
- A directive that "reverses" or "changes" a rule: read the directive's page as well as the statement's. If they disagree, the row is `unsettled`.
- A refusal row names words only its own message has; a way that refuses for another reason is `no`, not `yes`.
- Read the list of run-time errors and compiler messages for control flow too, not only for files.

Tests: none run (review by reading)
Docs: none. Nothing was changed in the worktree.
Needs: the PM takes defect 4 out of T0927, and opens a task for point 10 (VC 2.1 to 4.0).
- 2026-12-29 06:47 pm: the corrections of the review are in T0927 (304af4a7d), passed there.
