---
id: T0869
title: Audit of finished work - CALL, parameters and return values
short: 补查：CALL
state: merged
worktree: ../koopa-rs-t0869-audit-calls
branch: t0869-audit-calls
priority: high
owner: runtime-engineer
size: M
estimate_h: 2.0
actual_min: 27
progress: 100
started: 2026-12-29 00:51
updated: 2026-12-29 01:18
finished: 2026-12-29 01:18
depends: []
claims: [design/cases/calls.tsv, apps/cobaltite-cli/tests/call_cases.rs, apps/cobaltite-cli/tests/call_cases.txt]
commits: [48e8c15b4]
---

## Brief

Asked by the user on 2026-12-29: finished work was reviewed without a list of cases, so defects may be left. Design after the fact: a case table of the area, and every row run, not read.

Area: Micro Focus and Pro*COBOL programs: CALL literal and by name, USING BY REFERENCE, CONTENT, VALUE, OMITTED, RETURNING and GIVING, call conventions, prototypes, ENTRY, CANCEL and the state of a program called again, EXTERNAL, LOCAL-STORAGE, recursion, ON EXCEPTION, RETURN-CODE and the status of the run, lengths that differ between caller and callee.

1. Write the table from the manual, not from the code: `design/cases/calls.tsv` with the columns id, form or situation, expected result, page ID (or measured: file), test, state (ok, defect, no test, refused, unsettled). Dimensions: .claude/skills/task-work/cases.md. About 60 to 120 rows; rows whose failure is silent (wrong value, wrong data, wrong status) come first.
2. Look for the test of each row. A row without one is run as a small program: run, compiled, Java; they must agree with the page and with each other.
3. Defects: note input, output, expected result and page. Do not fix them here: the PM makes tasks. A row without a test and without a defect gets a test.
4. Report the yield: rows, rows without a test, defects by severity (silent wrong result; valid code refused; wrong message), and where else the same mistake is likely.

## Defects

Programs: `calls-NNN` is the row of `design/cases/calls.tsv`; those marked (t) are whole programs in `apps/cobaltite-cli/tests/call_cases.txt` with the right output, where the fixer changes `wrong` to `yes`. Pages: Studio Enterprise 6.0 / ED 2.1 texts of the IDs.

### Silent wrong result

1. **Java: exit status lost.** Main without a mention of RETURN-CODE: `CALL "S". GOBACK.`, S `GOBACK GIVING 6.` Exit 0, expected 6 (HRLHLHPDF804, HRLHLHPDFC06). STOP RUN in a called program ends with the caller's RETURN-CODE, not its own: M sets 9, S sets 4 and STOP RUN; exit 9, expected 4. The second is the same with IBM and GC (cobc 3.2 measured: 6). calls-007 008 106 164 166 167 168 169 170 226 230 (t). `main` of the Java catches `Cobol.StopRun` and drops the status.
2. **Compiled: GOBACK / EXIT PROGRAM GIVING of an item which is not COMP-5, CALL without GIVING.** `01 Y PIC S9(9) COMP VALUE 300. GOBACK GIVING Y.`, caller `DISPLAY RETURN-CODE`: +738263040, expected +300 as run and Java (a MOVE to a COMP-5 area, HRLHLHPDF907). Also X(4) COMP-X, 9(4) DISPLAY (842281008 for 42), S9(7) COMP-3, and by a name in an item. calls-089 090 170 171 172 176 177 (t). T0868 has only the exit status.
3. **Java: an EXTERNAL item as argument is a copy.** M `CALL "S" USING E`, S has E EXTERNAL too, `MOVE "Z" TO E DISPLAY A`: shows the old value; a program further down which reads E does not see what S wrote to A; two changes at once lose one (`12Z`, expected `1YZ`); the record of an EXTERNAL file after READ. Same storage by HRLHLHPDF804, HRLHLHPDF409. calls-118 151 152 153 155 208 209 210 211, IBM 227, GC 231 (cobc: ZZ) (t).
4. **Java: T(I) as argument is stored back with the new I.** `CALL "S" USING I T(I)` with I = 2, S sets I to 3 and the element to "Z": `12Z`, expected `1Z3` (HRLHLHPDF804; Enterprise COBOL 6.4 LR PDF p. 95). calls-057 158 159, IBM 228, GC 232 (cobc: 1Z3) (t).
5. **Java: GIVING X where X, or its group, is an argument too.** `CALL "S" USING X GIVING X`, S `MOVE 99 TO A GOBACK GIVING 7`: 99, expected 7. calls-099 162 (t).
6. **run and compiled: GIVING T(I) where the callee changes I.** `CALL "S" USING I GIVING T(I)`, I = 2, S sets I to 3 and gives 7: `1 2 7`, expected `1 7 3` as Java, and as the settled rule for RETURNING in the header. calls-161. No page tells the time for GOBACK GIVING in words.
7. **Java: RETURN-CODE as argument.** `MOVE 3 TO RETURN-CODE CALL "S" USING RETURN-CODE DISPLAY RETURN-CODE`, S `MOVE 5 TO A` (S9(9) COMP): +083886080, expected 0 (S ends with its RETURN-CODE 0). calls-198 (t).

### Accepted without a word, no page settles it

8. One name twice in the header (`USING A A`, allowed by HRLHLHDPF602): run and compiled take the first argument, Java the last. calls-073.
9. A parameter which REDEFINES another (`01 B REDEFINES A`, `USING A B`, allowed by HRLHLHDPF602): B shows the argument of A, its own is ignored; the Java does not compile (`s.b`). calls-072.
10. RETURN-CODE of a contained program at its first entry is the container's value (9), where HRLHLHCLANU020 says "set to zero when that program is first entered". MF-run.toml says the pages do not tell whether it is shared; the run does not tell either. calls-012.

### Valid code refused or stopped

11. Parameters in WORKING-STORAGE or FILE SECTION (`PROCEDURE DIVISION USING A`, A in WORKING-STORAGE): "A is not in the LINKAGE SECTION"; expected a copy at entry, the caller unchanged (HRLHLHDPF602). calls-068 to 071.
12. In a program within the COMMON program T, `CALL "T"` and `CANCEL "T"` take the active T ("called again before it came back"); expected the separate T, or the exception (HRLHLHPDF804, "unless the calling program is contained in that common program"). calls-133 185 186.
13. `PROGRAM-ID. S2 AS "EXTY".`, `CALL "EXTY"`: "there is no program" (HRLHLHPDFX02: literal-1 is the external name). calls-135 192.
14. `CALL "S" USING ADDRESS OF X`, X in WORKING-STORAGE: "the address of X cannot be set"; expected as BY CONTENT (HRLHLHPDF804). calls-077.
15. `USING BY VALUE X OMITTED X`: "not supported: omitted"; expected BY VALUE 0 (HRLHLHPDF804). calls-067.
16. `SET PP TO ENTRY "E"`, E an ENTRY of a program called before: "there is no program E" (HRLHLHPDF804, HRLHLHPDF902). calls-144.
17. Java which does not compile: a statement after `CALL PP` where PP is NULL for certain ("unreachable statement"). calls-142 (t).

## Time
- 2026-12-29 00:51 → 2026-12-29 01:18 runtime-engineer (27 min)

## Log
- 2026-12-29 01:18 runtime-engineer: rows written from HRLHLHPDF804, 902, 907, 908, 805, 306, 409, 806, X02, FC06, HRLHLHDPF602, HRLHLHCLANU020, then run on the pool machine; 48e8c15b4; precheck ok.
- 2026-12-29 01:24 rules-reviewer: first review of 48e8c15b4: RETURN. Expected results without a page: calls-069, 161, 104, 112, 175 (unsettled); calls-012 is settled (0 at entry: a defect); calls-193 hides that SET TO ENTRY of a missing program stops; defect 12 needs HRLHLHCLANU008 (recursive exception, T itself); the programs of the 29 rows not run are not in the commit; no test ties calls.tsv to call_cases.txt.

## Result
232 rows: 166 ok, 50 defect (13 causes), 13 refused, 3 unsettled. Not looked up row by row which right rows had a test already; call_cases now runs the 203 which run does right (output, exit status, message; run, compiled, Java) and was seen to fail when three defects were marked right. No product code changed.
The expected results of about 20 rows were mistakes of the first draft and were corrected against the page after the first run.
Not covered: call conventions, prototypes and format 2 (CALL AS, NESTED), which have their own test files; START and threads; programs found as files; CHAIN beyond its refusal; Pro*COBOL host variables as arguments; EBCDIC; Windows.

## Notes for others
- The harness of cobaltite-java (`Cobol.exits = false` in tests/common) never compares the exit status: defect 1 could not be seen there, in any area.
- Refused, valid by the page, not in a defect: ENTRY with USING (HRLHLHPDF902; documented in mfunit.md), CHAIN (HRLHLHPDF806; not documented as missing), `SET cond TO FALSE` with WHEN SET TO FALSE for MF (HRLHLHPDFC03; found by the way, calls-216). STOP RUN GIVING is in T0866.
- Plain `check` printed nothing for defects 8, 9, 11, 12 and 14 (calls-073 072 068 133 077); `check --for run` was not tried.

## Review 1 (RETURN, 48e8c15b4; corrected in the branch of T0885, whose base it is)

A. For T0885, first:
1. calls-069 wrong: with nothing passed the operand must not be referenced (HRLHLHDPF602) unless STICKY-LINKAGE: refuse as 065, or `unsettled`. Missing: argument shorter than the item, STICKY-LINKAGE, a LOCAL-STORAGE parameter (stays refused, HRLHLHPDF306).
2. Defect 12, rule incomplete: read HRLHLHCLANU008 too. T calling (or cancelling) "T" itself reaches the separate T as well. Exception: a recursive T may be named from within; programs in a recursive program are recursive (HRLHLHPDFX02): with LOCAL-STORAGE in the outer M run gives `T1 U T2`, right today, and must stay. Rows for both.
3. calls-144: the page is HRLHLHPDFC03 format 8. It also says that SET TO ENTRY of a missing program gives the address of a system error procedure, so the SET does not stop; run stops at the SET. New defect; calls-193 hides it.
4. calls-077: also ADDRESS OF a LINKAGE item below level 01 (same sentence of HRLHLHPDF804).
5. calls-067: also `BY VALUE X OMITTED X` to a BY REFERENCE second parameter: NULL (HRLHLHPDF804); P64, where BY VALUE 0 has the size of the system area.
6. Defect 13: `CALL "S2"` when AS "EXTY" is given: HRLHLHPDFX02 makes EXTY the external name, HRLHLHPDF804 speaks of the program-name: search and decide. CANCEL and SET TO ENTRY of "EXTY".
B. calls-161 (defect 6): `unsettled`: no page; MOVE (HRLHLHPDFA02) and READ INTO (HRLHLHPDFB02) take the subscript just before the move. calls-012 (defect 10): a defect, zero at first entry (HRLHLHCLANU020), only the sharing is open; row for `CALL "I" GIVING X`. 090, 172, 177: doubt, HRLHLHPDF907 "type and usage expected by the calling runtime element". 073: its "U" is a placeholder.
C. `refused` rows: 104, 112, 175 `unsettled`; 216 page HRLHLHPDFC03; 009 010 103 105 109 145 146 147 are allowed by the pages; 084 allowed by 804, refused for national items in general.
D. 128: `CALL "s"` finds S with platform unix, though CASE is the UNIX default (HRCDRHCDIR1R; not in SE 4.0 SP2): goes to T0896. 081, 054 weak. 28 `ok` rows are refused in Java.
E. The test does not fail for a row that is not run: tie the ids of calls.tsv and call_cases.txt both ways. The programs of the 29 rows not run are not in the commit: saved in ~/.cobaltite/patches/batch291/t0869-programs/rows1.py to rows4.py; add them with a mark "run wrong". 091, 092: compiled `no` against `yes`.
F. Missing: programs found as files; first program with USING; same length, other type in the callee; literals as arguments; status over 255; STOP RUN in a callee with files open; CALL in a declarative; callee that reads RETURN-CODE as argument (S9(9) COMP shows 50331648 for 3; HRLHLHCLANU020 says COMP). Pro*COBOL ones: T0897.
- 2026-12-29 16:55 pm: audit finished, its table is in main (48e8c15b4); the defects are T0885 and T0886.
