---
id: T0924
title: Graph - special registers, CD items and parameters nowhere told
short: 图：特殊寄存器等缺失
state: review
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0924-graph-registers
branch: t0924-graph-registers
depends: [T0880, T1059]
claims: []
size: M
estimate_h: 4
progress: 35
---

## Brief
Defects by number in tasks/T0888-*.md ("## Defects": programs and causes). Defect 2 (high: RETURN-CODE after CALL, EIB fields, SORT-RETURN, XML-CODE, SQL descriptors); then 3, 6, 7, 9, 10. What stays unknown is told as `unknown` in the output.
Lines of the corrected defect leave tests/flow/known.tsv and design/flow-trace.md.

## Cases

DFL-640 to 704 (65 rows, 186 lines: 158 defect, 28 ok) in `design/cases/dataflow.tsv` and `tests/graph/cases` of the worktree, uncommitted; new folder `fj` for NetCOBOL. Rules in `design/dataflow.md`. Copy: ~/.cobaltite/patches/T0924-cases.patch on 569d9b11d.
The rows of RETURN-CODE left this table: DFL-585 to 601 of T1059 have them. What T1059 lacks: ~/.cobaltite/patches/T0924-return-code-rows.md.

## Time

- 2026-12-29 11:25 → 11:41 runtime-engineer (code only)
- 2026-12-29 11:41 → 2026-12-29 11:58 runtime-engineer (table only)

## Log

- 2026-12-29 11:41 runtime-engineer: cases and design written from the manuals, no product code. The states come from the old binary of 00:53 (main before batch 292) through a script of mine, not from the test: 94 lines defect, 22 ok; `graph_cases` on the base has to confirm them. All 46 programs are read without an error by it. Waits for the review of the table.
- For the review: is a register an item only where the program names it; `told ...=register` for registers whose writers are not known; the buffer of LOB READ as in and out (guide 13-15).
- LINK COMMAREA of defect 10 already holds (DFL-614). With the code the lines registers, communication, sql-context, sql-locators, allocate, windows, exec-dli, link-commarea and section-parameters leave known.tsv.

- 2026-12-29 11:58 runtime-engineer: review 1 worked in, ids from DFL-640. Differs from the review in one point: COMMIT does not save its text in the ORACA (guide 8-20), so DFL-661 and 699 use DELETE, and DFL-700 has COMMIT. Micro Focus does not tell whether SORT-RETURN is shared with contained programs: taken as shared and told `register` (DFL-682). States from the old binary of 00:53; `graph_cases` has to confirm them.

## Result

## Review 1 (RETURN)

**(1) fa5b72cb1: PASS by reading, for my points of T0988 only. (2) T0924 table: RETURN, short.**
Read only: nothing compiled, no test run. The commit message itself says it needs cargo check, the tests of the areas, golden full and the diagram overview before a batch.

**(1) fa5b72cb1**
- UDT066: answered. The record has the 32 bytes with their editions and NLS-CURRENCY-LENGTH. `unguaranteed` = bytes, tested at both levels; the layout says `assumed`.
- UDT067: answered, its two pages are added.
- UCA050: answered, both "as if a MOVE" sentences are quoted.
- EXHIBIT guide: answered in en, zh and ja, linked from the three indexes. `guide_exhibit.rs` runs its programs and settings.
- Level 78: answered in `crates/cobaltite-ir/src/statements.rs` (the area takes the literal as its name). The test has 1 and H'01', with EXIT PROGRAM and GOBACK (MFS-146).
- Compile errors: none seen in currency.rs, exhibit.rs, the semantics diff, or the parts of ir, java, llvm and runtime `edit.rs` that I read. Not read for this: the TIME-OUT code (console, screens) and Cobol.java.

**(2) T0924. Main question: "only where the program names it" is right against noise, but too narrow as written.**
1. **IBM, GLOBAL registers (Language Reference 6.4, pp. 24-28).** If only the contained program names RETURN-CODE, the item belongs to the outermost one, which does not name it. Its STOP RUN then has no read, and the MOVE looks dead. Rule: an item where any program sharing the register names it. DFL-593 names it in both; add the row where only INN does. The same holds for SORT-RETURN and TALLY.
2. **A value handed on is lost without a word.** Tried with main's older binary: M is `CALL "S". STOP RUN.`, S does `MOVE 8 TO RETURN-CODE. GOBACK.`; `run` exits with 8. The design has this only under "Known limits"; the output must tell it.
   - An indexer needs three things: the item where it is named; on each CALL, whether it sets the caller's RETURN-CODE; and on a program that does not name it, that it may hand one on (a property or an `unknown` reason). It can then join over CALLS without items in every program.
   - DFL-595 should expect that mark. Add the row M/S, in one file and in two.

**Expected results to correct**
3. LINAGE-COUNTER: WRITE increments it (HRLHLHPDF40E), so it reads the old value too, except with ADVANCING PAGE. The design has "sets" only. Add `reach 3:LINAGE-COUNTER<1` to DFL-600. The page also says "an OPEN statement", not only OPEN OUTPUT.
4. DFL-618: `iw:ORACA` covers the whole group, flags included. By reading, a second COMMIT would then get ORASTXTF from the first one, not from the MOVE. The guide (8-18, 8-19) has the flags set by the program. Expect writes of the diagnostic fields only, and add a row with two statements.
5. DFL-622: `a:B` for a BY REFERENCE argument, but CALL has `u` (DFL-595). Use `u`, or say why not. Its page is GUID-B798A606 (ED 9.0 ja, the example `perform a(reference n1)`); GUID-5F718DAC has no REFERENCE.
6. DFL-623: FEEDBACKLEN does not occur in the text of the cited IMS guide. Find its page. KEYFEEDBACK is there (p. 327).

**Missing rows**
7. SORT-CONTROL, SORT-CORE-SIZE, SORT-FILE-SIZE, SORT-MESSAGE, SORT-MODE-SIZE: SORT and MERGE of files read them (IBM 6.4, pp. 25-27). For Micro Focus they only hold spaces or zeros (HRLHLHCLANU020). They are neither in the table nor under `register`.
8. Micro Focus rows for XML-CODE, XML-EVENT, XML-TEXT and XML-NTEXT (HRLHLHCLANU020) and for the JSON registers. All present rows are IBM, and Micro Focus comes first.
9. Sections: the way back. The value of R reaches C, `ADD 40 TO I` reads B through the parameter, and BY CONTENT leaves the item alone (GUID-7241BE36).
10. CONTEXT USE counts by place in the source, not by flow (12-6): two contexts, a GO TO, and DEFAULT.

**Notes (do not hold it up)**
- EIBRSRCE, EIBREQID, EIBRECV and EIBCOMPL: their pages do name the commands (pp. 887, 888, 901, 904), so `register` with "names no command" is wrong for them.
- DFL-588 and a CALL without ON EXCEPTION, MERGE, GOBACK GIVING and EXIT PROGRAM GIVING deserve a row each.
- DFL-619 is right: FREE may leave the pointer unchanged (p. 345).
- The states come from a script on an old binary; `graph_cases` has to confirm them.
- Pages checked: RETURN-CODE, SORT-RETURN, LINAGE-COUNTER, TALLY (IBM), the XML and JSON registers, most EIB fields, LOB OPEN and READ, CONTEXT, ORACA, FREE, window handles. Not checked: the CD rows (DFL-624 to 629), LINK (614), LOB DESCRIBE (617).

**Proposed line for cases.md:** "A register or area shared by several programs: rows where only the inner program names it, where none in the middle does, and where a statement changes the old value instead of replacing it."
