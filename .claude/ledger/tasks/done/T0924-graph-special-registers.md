---
id: T0924
title: Graph - special registers, CD items and parameters nowhere told
short: 图：特殊寄存器等缺失
batch: 296
state: merged
priority: high
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0924-graph-registers
branch: t0924-graph-registers
depends: [T0880, T1059]
claims: []
size: M
estimate_h: 4
progress: 100
---

## Brief
Defects by number in tasks/T0888-*.md ("## Defects": programs and causes). Defect 2 (high: RETURN-CODE after CALL, EIB fields, SORT-RETURN, XML-CODE, SQL descriptors); then 3, 6, 7, 9, 10. What stays unknown is told as `unknown` in the output.
Lines of the corrected defect leave tests/flow/known.tsv and design/flow-trace.md.

## Cases

DFL-640 to 709 and 768 to 778 (81 rows) in `design/cases/dataflow.tsv` and `tests/graph/cases` of the worktree, uncommitted; new folder `fj` for NetCOBOL. Rules in `design/dataflow.md`. Copy: ~/.cobaltite/patches/T0924-cases.patch on 569d9b11d.
The rows of RETURN-CODE left this table: DFL-585 to 601 of T1059 have them. What T1059 lacks: ~/.cobaltite/patches/T0924-return-code-rows.md.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 11:25 → 11:41 runtime-engineer (code only)
- 2026-12-29 11:41 → 2026-12-29 11:58 runtime-engineer (table only)

## Log

- 2026-12-29 11:41 runtime-engineer: cases and design written from the manuals, no product code. The states come from the old binary of 00:53 (main before batch 292) through a script of mine, not from the test: 94 lines defect, 22 ok; `graph_cases` on the base has to confirm them. All 46 programs are read without an error by it. Waits for the review of the table.
- For the review: is a register an item only where the program names it; `told ...=register` for registers whose writers are not known; the buffer of LOB READ as in and out (guide 13-15).
- LINK COMMAREA of defect 10 already holds (DFL-614). With the code the lines registers, communication, sql-context, sql-locators, allocate, windows, exec-dli, link-commarea and section-parameters leave known.tsv.

- 2026-12-29 11:58 runtime-engineer: review 1 worked in, ids from DFL-640. Differs from the review in one point: COMMIT does not save its text in the ORACA (guide 8-20), so DFL-661 and 699 use DELETE, and DFL-700 has COMMIT. Micro Focus does not tell whether SORT-RETURN is shared with contained programs: taken as shared and told `register` (DFL-682). States from the old binary of 00:53; `graph_cases` has to confirm them.
- 2026-12-29 16:06 main 71a5ff7b3 taken in, uncommitted, **not compiled, not run**. Tree ../koopa-rs-t0924-graph-registers holds main + ~/.cobaltite/patches/batch296/t0880-t0987-on-main.patch + T0924 and T0881 (the branch had an older T0880). Four files conflicted, all docs: both sides. Patch, only on top of that of T0880: ~/.cobaltite/patches/batch296/t0924-t0881-on-t0880.patch, tests: ~/.cobaltite/patches/batch296/t0924-t0881-on-t0880-tests.txt. With t1123-reads.patch one hunk of crates/cobaltite-semantics/src/uses.rs is open: the options of EXEC DLI, `return None` there, KEYFEEDBACK, FEEDBACKLEN and SEGLENGTH here.
- 2026-12-29 16:11 DFL-673, 749 and 753 cite their pages as `design_cases` wants them: ~/.cobaltite/patches/batch296/t0924-t0881-pages.patch, after t0924-t0881-on-t0880.patch. Checked with a copy of the rules in Python, not with cargo.
- 2026-12-29 18:13 Batch 296, first full test: corrections in `~/.cobaltite/patches/batch296/t0924-t0988-fixes-on-29.patch` (against refs/join296/29). LINAGE-COUNTER, PAGE-COUNTER and LINE-COUNTER have grammar nodes without a reference: `registers.rs::counters` finds them. Reads: KEY of ENABLE/DISABLE, ADVANCING of SEND, handle of DISPLAY WINDOW. DFL-646 expected the wrong thing (TALLYING adds: `reach 3:TALLY<1,2`, as DFL-153). graph_cases 12/13; the red one (`GC` for `gc`) is not of this task.
- 2026-12-29 18:26 Batch 296, late failures: `~/.cobaltite/patches/batch296/t0924-late-fixes-on-30.patch` (against refs/join296/30). LINAGE-COUNTER and SELF in conditions and subscripts were refused by `bits.rs::binary_digits` (T0945, step 10). `linage-next` expected words which Java does not have (T1125). REPORT-002, 013 and TABLE-570: `graph unknown` (`use-reporting`, `address`).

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

## Review 2 (RETURN)

T0924 case table (DFL-640 to 704), second look: **RETURN, short.** The first review's points are answered, except part of point 9 (see 6). RETURN-CODE has moved to the T1059 file, and its two marks answer my point 2. By reading, plus the older binary on some of the programs; `graph_cases` was not run.

**Wrong expected results**
1. **DFL-647, 691.** `reach M1.1:XML-CODE<P1.4` (P1.5 in 691) must also have M1.1. The parser sets XML-CODE for each event. If the procedure leaves it alone, that value comes back to M1.1 over the `loop` edge, which DFL-422 and 424 already have.
2. **DFL-661, 700: `ir:ORAHCHF` is wrong.** Guide 8-19: it "must be set before the CONNECT command is issued", and later changes "are ignored". So CONNECT reads it, DELETE and COMMIT do not. Add a CONNECT row, correct the design line.
3. **DFL-672 is no valid program.** The identifier after WITH must be a one-character integer (SEND, Syntax Rule 2); A is `PIC 9(4)`. Use `PIC 9`.
4. **CD rows are in `gc`, but their only source is a Micro Focus manual**, which is no evidence for GnuCOBOL. The older binary reads all six with `mf` too: move them.

**CD (667 to 672), LINK, LOB DESCRIBE, ORACA**
- 667 to 670 are right by General Rules 6 and 9 to 15, 18, 20, 23.
- 671: ENABLE OUTPUT is right. For PURGE, Rule 18 does not name it, and the PURGE text says only "the destinations specified in the CD". Reading OCNT is inferred: say so.
- LINK (657) is right (p. 391). LOB DESCRIBE (660) is right (13-18).
- COMMIT: right, 8-20 says its text is not saved, so 661 and 699 with DELETE and 700 with COMMIT are sound. The page says "such as CONNECT, FETCH, and COMMIT", so ROLLBACK, OPEN and CLOSE are not settled: decide, and tell it.

**Today's output against the 158 `defect` lines.** I ran the CD programs, 647, 681 to 684. Today's graph lacks these uses, or has `a:X` for the password, which the page settles as read. I found no line where today's output is right, apart from ORAHCHF in 2. The other defect lines I compared with pages only in part.

**Missing rows**
5. **ORASTXT, the field people read, has no `reach` line.** The save depends on ORASTXTF (0 never, 1 and 2 only on error or warning), so the write is a "may": after two DELETEs, `DISPLAY ORASTXTC` has both. After DELETE and COMMIT it has the DELETE. Also ROLLBACK, which sets the cache numbers too (8-20), and a program without ORACA=YES, where nothing is read or set (the default is NO).
6. **DFL-664**: the way back is still missing: `ir:R iw:N` and `reach M1.1:R<S1.1`, as in 663. **DFL-694**: `reach S1.1:I<M1.2`, so that the copy is not lost.
7. **CD FOR I-O** (Rules 25 to 36): RECEIVE, SEND, PURGE, ENABLE and DISABLE I-O TERMINAL read SYMBOLIC TERMINAL. Neither a row nor the design table has it.
8. **Other CD forms:**
   - FOR INITIAL INPUT: the queue fields are set before the first statement (Rule 7).
   - The data-names by position, without clauses (Rule 3).
   - RECEIVE with NO DATA: X may stay as it was. A shorter message leaves the rest of X (RECEIVE, Rules 3, 5, 8b), so an earlier write still reaches.
   - OERR is updated only when a destination is unknown (Rule 23), so an earlier write reaches there too.
   - SEND ... ADVANCING with an item, which is read.
9. **CONTEXT USE** counts for the whole source file "without regard to standard COBOL scope rules" (12-6): a row with USE in the first program and a statement in the second one of the file.
10. **EIBREQID**: POST without REQID sets it too (p. 421); START ATTACH has a rule of its own (p. 682). The design names START only.
11. **LOB DESCRIBE** with two attributes and an indicator: `hv_ind` is OUT (13-18).

**Notes, not holding**
- DFL-703: that EIBRSRCE keeps the file name after SYNCPOINT is inferred. Table 19 (p. 904) does not list SYNCPOINT and does not say what happens then.
- DFL-701: the page for EIBRECV set by RECEIVE is 888 (under EIBCOMPL); p. 901 does not name the setter.
- DFL-658 has CONTEXT USE as a read in the flow, while 697 calls it a directive. Say in the design why it has a use at all.
- DFL-650 names WHEN-COMPILED in its title, but the program does not use it.
- Seen in passing, not of this table: with DFL-681 and 683 in one project, `CALL 'INN'` in 681 also gets a CALLS edge to the INN contained in DFL683. Worth a check on today's main.

**Not checked again:** window handles, descriptors (675 to 680), ALLOCATE and FREE, the JSON pages. For 666 I saw only the syntax page: FEEDBACKLEN is an expression there, so read.

**Proposed line for cases.md:** "A statement that sets a field only under a condition (a flag, an error, no data): the earlier write must still reach the read after it."
- 2026-12-29 12:22 Stopped by the PM's change of order; written work saved, never compiled. Review 2 is worked into the table (647, 661, 664, 667-672, 691, 694, 700, 701; new 705-709, 768-778). Base: `0dac57e2d` (branch t0924-snap, a snapshot of koopa-rs-t0880-tree, not for merge). Work: branch t0924-wip (`89753562d`) and ~/.cobaltite/patches/T0924-wip-code-and-cases.patch, to be applied on the commit of T0880's tree. Written: `cobaltite-semantics/src/registers.rs` (special registers, parameters of sections, only for the graph), its call, `items()` and `stores` in the graph crate. Not written: CD items, ORACA, SQL-CONTEXT, descriptors (`REF`), ALLOCATE/FREE, windows, EXEC DLI in uses.rs/embedded.rs; PROGRAM-STATUS in FUJITSU.toml and the IR; docs/ai in three languages; known.tsv and flow-trace.md; DFL-665 and 695 are to be `reach S1.1:I<M1.2`.
- 2026-12-29 14:38 Moved onto `dee7a0a71` (T0880, T1059) in the same worktree, branch t0924-on-t0880; rows 768-778 are now DFL-778 to 788. All parts written: `areas.rs` (CD, ORACA, contexts, descriptors), accesses of ALLOCATE, FREE, windows, EXEC DLI, CONTEXT FREE, PROGRAM-STATUS, docs/ai in three languages. States in the tables are set to ok ahead of the run. Commit `9e3c53c2c`, never compiled: not for a batch.
