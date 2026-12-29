---
id: T0988
title: Micro Focus - valid statements of vendor examples which are refused
short: MF 有效语句被拒绝
state: merged
priority: high
size: S
estimate_h: 5
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t0988-on-b294
branch: t0988-t0991-b294
depends: [T0989, T0965, T0708, T0957, T0984, T0916, T0884]
claims: [crates/cobaltite-ir statements, Cobol.kg]
progress: 100
batch: 296
commits: [0d2555c09]
updated: 2026-12-29 18:51
---

## Brief

EXIT PROGRAM RETURNING a pointer (HRLHLHEXAM04), EXHIBIT NAMED, also qualified (HRLHLHPDF906), ASSIGN TO DISK FROM data-name, CURRENCY SIGN with PICTURE SYMBOL Q and the euro sign, JSON WITH DETAIL. Evidence and expected result: ~/.cobaltite/patches/examples/micro-focus.tsv (column 7) and tasks/T0965. Try it on the newest build first. Pages cited by a test are mirrored to reference/ first.

## Cases

`design/mf-statements.md` and `design/cases/mf-statements.tsv` (116 rows, MFS-001 to 141) in the worktree, not committed. Code for WITH DETAIL only.

## Log

- 2026-12-29 07:10 Case table and design page written; waits for the review of the table.
- 2026-12-29 07:10 Today was tried by hand with target/debug/cobaltite of 00:53, before batch 292; EXIT PROGRAM RETURNING a pointer runs on main since then (GIV-010), read only.
- 2026-12-29 07:10 The rows cite pages which are mirrored in the worktree of T0989 (editions.tsv, SHA256SUMS): this branch goes on top of that one.
- 2026-12-29 07:10 MFD-28 (test exhibit_and_trace_with_outdd...) asserts that EXHIBIT is refused also with NOOUTDD: it changes with the code.
- 2026-12-29 07:10 DISK FROM a qualified name needs Cobol.kg (diskClause): golden full.
- 2026-12-29 07:11 PM: table in review; MFS-033 (HRLHLHEXAM03) should run, decided after the review; CBL_ALLOC_MEM is T1009; the open EXHIBIT points go to the researcher.
- 2026-12-29 07:40 Table and page corrected by Review 1, missing rows added. The rows need the anchors of 66ad22976 (docs/evidence/micro-focus.md): merge t0997-mf-research first.
- 2026-12-29 07:40 WITH DETAIL written in run, compiled and Java, with the new point UXJ030 (unguaranteed: error output). NOTHING compiled or tested. Saved: ~/.cobaltite/patches/T0988.patch, on top of T0989.patch (both apply to 2c4b76e1e). In the worktree T0989 is in the index and T0988 is not.
- 2026-12-29 07:40 To run: as T0989, and cli `--test compile` json-detail-mf, `-p cobaltite-interp --test markup json_parse_with_detail`, `-p cobaltite-java --test markup json_parse_with_detail`, COBALTITE_WRITE_UNSPECIFIED=1 (Unspecified.java was changed by hand).
- 2026-12-29 07:40 Not written, as the files are changed by tasks which are not merged:
  - EXHIBIT: `Operation::Display` gets the field `file` and `display()` the file of OUTDD in t0708-indd-outdd (also in t0957-mf-small). With it EXHIBIT with OUTDD (MFS-022) can write to that file.
  - Design for EXHIBIT CHANGED: a field in `Operation::Display` with pairs of name and value; what was shown last is in the run unit by program and statement, and one byte in the storage of the program tells whether it was cancelled since.
  - DISK FROM: `assigned.rs`, `files.rs` (T0984), Cobol.kg (T0965, T0984, T0957).
  - Currency string: `edit.rs`, `lower.rs` (T0916).
  - RETURNING: giving.tsv (T0884).
- 2026-12-29 07:59 Corrections written: thread_local above the doc comment, tests for MFS-072, MFS-074 (compiled) and MFS-141. ~/.cobaltite/patches/T0988.patch renewed, goes on top of T0989.patch. Not compiled. 66ad22976 comes with batch293: merge it before the test.
- 2026-12-29 10:23 WITH DETAIL is commit 5253081d9, on ca212ff33. Tests on the tip 6bf9cb7db: check without warnings; interp markup, rules, java markup and unspecified, cli compile and check_for: 555 passed. The tip only was run, not each commit. No grammar change, so no golden. The other four statements wait for the tasks in `depends`.
- 2026-12-29 10:26 Also passed: cli format and graph, semantics uses, runtime, ir (372); precheck text ok. The markup, rules, java and compile runs were on a tree which differs from 6bf9cb7db only in the data of one test of format.rs.
- 2026-12-29 10:34 Rest, begun in koopa-rs-t0988-rest (on 6bf9cb7db), ~/.cobaltite/patches/T0988-rest.patch, never compiled: EXHIBIT in crates/cobaltite-ir/src/exhibit.rs, lowered to DISPLAY, branches and a hidden EXTERNAL record which survives CANCEL, so run and compiled need no new code; Java has to refuse CHANGED. Codes used: URR065 (name in a group), URR066 (subscripts, parts), URR067 (CHANGED after CANCEL); the registry entries, tests, table and docs are missing. Design of DISK FROM: a new variant in assigned.rs, and a field of `File` with the name after SELECT, taken when the item is all spaces.

- 2026-12-29 11:18 The four other statements are written with tests, table and docs (en, zh, ja), on batch294 (0c0a57342), uncommitted and NOT compiled; no Rust test was run. `precheck.py text` finds nothing. Saved: ~/.cobaltite/patches/T0988-rest-on-batch294.patch.
- Settled with T0957 (its parts and lengths after RETURNING kept; a shorter alphanumeric item added) and T0708 (EXHIBIT writes to the file of OUTDD). T0984, T0916 and T0884 are not in batch294 and can still conflict (VALUE OF FILE-ID, edited values, giving.tsv).
- To run: `cargo check --locked --workspace --tests`; cobaltite-interp (mf_statements, currency_signs, micro_focus, micro_focus_dialects); cobaltite-java (mf_statements, micro_focus, unspecified); cobaltite-semantics; cobaltite-runtime; cobaltite-parser; cobaltite-rules; cobaltite-cli (compile, mf_outdd, check_for); golden full (Cobol.kg changed); the diagram overview again.
- Open point: in a source in UTF-8 the euro without PICTURE SYMBOL counts by its bytes in the length which the analysis gives, though run refuses it (UDT067).

- 2026-12-29 11:25 `cargo check --workspace --tests` on i-07b21e4471a5edd82, two runs: every crate but cobaltite-java got through or was not reached behind it; its one error (data.rs, numeric_editing with the nest's program) and one warning are corrected. The third run was cut when the machine ended at 11:22:45, so cobaltite-java, and what depends on it, is still NOT known to compile.
- UDT067 is now refused where the pictures are read (semantics): the analysis has no length for the item and its groups, and check tells the point (MFS-143). Written after the last compile.
- batch294 has moved from 0c0a57342 to 569d9b11d; the patches are for 0c0a57342. A trial merge has 13 conflicts, to be settled when batch294 is final.
- 2026-12-29 11:33 Return worked in, one commit of T0988 and T0991: fa5b72cb1 on 0c0a57342 (branch t0988-t0991). NOT compiled since 11:22 (java and what is behind it never), no test run; precheck text rc=0. UDT066 has the level unguaranteed (bytes) and marks layout/graph as assumed; UCA050 quotes both MOVE rules; docs/using/exhibit.md with guide_exhibit.rs; constant of level 78 as its literal. To run: `cargo check --locked --workspace --tests`; interp (mf_statements, currency_signs, micro_focus, micro_focus_dialects, screens_time_out, unspecified_screens, screens, screens_gnucobol); java (mf_statements, micro_focus, unspecified); semantics, runtime, console, description, parser, rules; cli (compile, mf_outdd, check_for, graph_cases, guide_exhibit); golden full; diagram overview; precheck. Merge with the tip of batch294 (569d9b11d) had 13 conflicts in a trial.

- 2026-12-29 11:58 Moved onto batch294 (569d9b11d) after the PASS by reading: one commit of T0988 and T0991, e600f23b1, in place of fa5b72cb1. 13 conflicts, both sides kept; the zeros for other characters of `texts_as_integers` went from the removed function into currency.rs `numeric_editing`. NOT compiled, no test run; precheck text rc=0. The one common run: `bash ~/.cobaltite/patches/T0988-common-run.sh <machine>`; it prints the regenerated overview as a patch between OVERVIEW-PATCH-BEGIN and END, to be applied and committed.
- 2026-12-29 16:06 main 71a5ff7b3 taken in, uncommitted, **not compiled, not run**. Tree ../koopa-rs-t0988-on-b294 (T0988, T0991, MFS-148). 10 files conflicted: lists, registry (URR065-067 and URR069) and docs the union; currency rows are ours, as Java does them, so the lines "not yet" of main and the row of not_yet.tsv are gone; texts.rs has DE-EDIT"1" of main and `codes()`. Patch: ~/.cobaltite/patches/batch296/t0988-t0991-mfs148-on-main.patch, tests: ~/.cobaltite/patches/batch296/t0988-t0991-mfs148-on-main-tests.txt.
- 2026-12-29 18:13 Batch 296, first full test: corrections in `~/.cobaltite/patches/batch296/t0924-t0988-fixes-on-29.patch` (against refs/join296/29). Java `flow_of` did not know EXIT PROGRAM (EXIT METHOD) with GIVING or RETURNING as an end, so ENTRY after it was reached. Edition of MFS-150. java mf_statements 6/6.
- 2026-12-29 18:51 Batch 296, three_ways: `~/.cobaltite/patches/batch296/t0988-java-fixes-on-36.patch` (against refs/join296/36). SET ... TO ENTRY of a program which nothing calls named an object that its class does not have; MOVE between RETURN-CODE and a group converts the bytes (row MDR-578). three_ways: 69 programs, 57 in Java, 0 differ.

- 2026-12-29 21:12 pm: pushed with batch 296 (62060e865, results 6ca964923).

## Time

- 2026-12-29 06:56 → 2026-12-29 07:10 runtime-engineer
- 2026-12-29 07:17 → 2026-12-29 07:40 runtime-engineer (with T0989)
- 2026-12-29 07:50 → 2026-12-29 07:59 runtime-engineer (with T0989)
- 2026-12-29 09:29 → 2026-12-29 10:23 runtime-engineer (in the time of T0962)
- 2026-12-29 10:27 → 2026-12-29 10:34 runtime-engineer (the four other statements, code only)
- 2026-12-29 10:50 → 2026-12-29 11:18 runtime-engineer (the four other statements, code only)
- 2026-12-29 11:41 → 2026-12-29 11:58 runtime-engineer (move onto batch294, with T0924)
- 2026-12-29 12:23 → 2026-12-29 13:52 runtime-engineer (common run and corrections, with T0991)

## Result

One commit for T0988 and T0991: 0d2555c09 on 45afa2fad (branch t0988-t0991-b294). Precheck ok. Logs: ~/.cobaltite/logs/t0988-{final,last,w2,pre}.log. NIST and the full three_ways were not run.

Affected: no program which ran stops. UCA050, UDT066 and UDT067 stand where main refuses the program already (non-ASCII currency strings and signs; an item after RETURNING of another size or type), so docs/using has no text on them. docs/using/exhibit.md (en, zh, ja) is new.

Decided by an existing point: JSON GENERATE and XML GENERATE of the euro end the run with UXJ025, though the tutorial cpb1742952288102 shows "salary":"€40,000".

## Notes for others

- 2026-12-29 07:15 manual-researcher: the open EXHIBIT and WITH DETAIL points are researched: commit 66ad22976 in t0997-mf-research, docs/evidence/micro-focus.md#mf-exhibit and #mf-json-detail.

### Decision (PM, 2026-12-29)

EXHIBIT: IBM OS/VS COBOL GC26-3857-3 p. 402-405 counts where Micro Focus is silent, if HRLHLHPDF906 marks the statement as one of OS/VS COBOL (as for ODOOSVS); the docs name it as the source. MFS-013 and MFS-014 follow it. The name of a group left out (MFS-005) follows the page where it shows it; a name without any qualifier, CANCEL and the form of subscripts (MFS-006), and WITH DETAIL (MFS-074, MFS-076) stay registered points, refused by default. Evidence: 66ad22976, docs/evidence/micro-focus.md#mf-exhibit and #mf-json-detail.

## Review 1 (RETURN)

Case tables T0988 and T0989, reviewed before the code. **Both go back.** A has rows that contradict each other at the default level. B has one row against its page and one tutorial program that still stops.
- I worked out the values again from the pages.
- Items marked "tried" ran on `target/debug/cobaltite` of 00:53, which is older than batch 292.
- The five mirrored pages and the picture match SHA256SUMS and are in `editions.tsv`.

A. T0988, mf-statements

1. **MFS-014 against 010, 011, 012, 015.** Every `EXHIBIT CHANGED` has a first execution. If that point is refused before the run by default, none of these four rows can give its result. Either settle 014, or have these rows name the level at which they run.
2. **MFS-074/076 against 070 to 073.** Same contradiction. The table must say what the default refuses: the phrase itself, or only the moment a message is due.
   - With the second reading, 070 runs, and 071 to 073 stop at the statement.
   - 071 to 073 are programs of the pages (urd1742952287901, f9Gu28s2yme4ufQn9E818A). Items, codes and status are settled; only text, place, order and offset of the messages are open.
   - The PM should decide whether a warning is enough there.
3. **MFS-033 is a `defect`, not `unsettled`** (view below). Expected for HRLHLHEXAM03: `In menu`, `In sub1`, `End of run`.
4. **MFS-034 is needed for the same program.**
   - `EXIT PROGRAM RETURNING 1` puts 1 as COMP-5 in the area (HRLHLHPDF907, general rule 10). In little-endian order its first byte is X"01", so `WHEN OTHER` is taken. In big-endian order it is X"00", with the same output.
   - Tried: stops with "SUBX gives back 4 bytes, but A after RETURNING has 1".
   - GIV-011, 012, 013 and 019 in `giving.tsv` rest on the opposite rule. They must be narrowed in the same commit.
5. **MFS-032 cannot run as cited.**
   - In ED 2.1 en, `sub2` uses `call-size`, which it does not declare. VC 11.0 ja has `link-size` there. Cite VC 11.0 ja.
   - `CBL_ALLOC_MEM` is not the only obstacle. `call-area` is PIC X and is used as `(1:64)`. Tried on a LINKAGE PIC X: "L(1:64) is not within its 1 characters", also with NOBOUND, NOSSRANGE and NOCHECK. This needs a row, and T1009 should know.
6. **MFS-005 stops a vendor program that the task mirrored but no row cites.** kvw1742952960731 has `exhibit named tc-count input-date day-name`, where `tc-count` and `day-name` are in groups and not qualified.
   - The name shown is really open: the picture only has a name that needs its qualifier, as TOWN is in two records.
   - Cite the page, and give the point an `unguaranteed` level (all qualifiers).
7. **MFS-062 has no trigger.** If the length is refused where the picture is measured, 060 and 061 stop too. Name the places: `LENGTH OF`, `FUNCTION LENGTH`, an item behind it, MOVE of its group, REDEFINES, a file record. Where the euro has one byte (windows-1252), the length is settled: 7.
8. **MFS-065 is not supported by its page.** HRLHLHPDF205 syntax rule 22 asks for "a single character" that is not on its list, and the euro is not on it.
   - In windows-1252 it is one byte and should run. Tried there: refused.
   - In UTF-8 it is `unsettled`, not a refusal by the page.
9. **MFS-048 hides an undefined case.** HRLHLHPDF209 general rule 19 wants the same item name in all programs, and the item itself EXTERNAL; otherwise results "are undefined". Split it: rules kept gives one file; rules broken is a point.
10. **MFS-072 lacks its JSON-STATUS, which is 10.** That is 2 (street, county, children, salary, and the suppressed lastName) plus 8 (2 of 5 phones, 3 of 5 pets). MFS-071 should also say that the target is unmodified (code 106, fuBtLnZ~pzGPW_x~V7aQ5g).
11. **MFS-024 is `ok` without support.** It claims check, lint and graph, but its test is DFL-136, which has check as `not looked at`. Split it, and use the columns `forms`, `check`, `graph`. The forms of EXHIBIT and `DISK FROM data-name-1` are still in `design/open-forms/control-flow.txt`, `other-dialects.txt` and `files.txt`.
12. **Rows that cannot tell right from wrong.**
    - 017, 018: give the bytes. Tried: DISPLAY of S9(9) COMP 106 is `+000000106`.
    - 063: give a value. 1234 in `QQQ,QQ9` is one space, then `€1,234`.
    - 020, 021, 025: one statement per refused row.
    - All points: a row at the default and one at another level. I found no search record for EXHIBIT in `docs/evidence/*.md`; it is needed before 005, 006, 007, 013 and 014 are refused.

**View on MFS-033: the example should run, and the pages allow it.**
- HRLHLHPDF907 does not ask for the size of the area. It asks for as many positions "as is required to hold the return value in the system area".
- Its syntax rule 8 sets only a maximum ("no larger than 8 bytes").
- HRLHLHPDF804 general rule 17 says the value "might not utilize the full size of the system area".
- The example calls 4 bytes the "maximum size".
- So accept an alphanumeric item not larger than the area, taken by an item of the same type and size. Its bytes are at the start of the area.
- Keep refusing two different sizes, except the integer of 034. What RETURN-CODE gets from a short item when the CALL has no RETURNING is a point.

**Missing rows, A**
- EXHIBIT NAMED of kvw1742952960731: three items on one line, two of them in groups
- EXHIBIT NAMED of PIC X(5) "abc" before another operand: trailing spaces kept (ours: as DISPLAY)
- EXHIBIT CHANGED: first execution, and after CANCEL, as two rows; in an INITIAL program; in a recursive program
- EXHIBIT CHANGED: item changed and changed back between two executions: not shown
- EXHIBIT CHANGED NAMED: one item twice in the statement; a subscripted item whose subscript changes but not its value
- EXHIBIT inside IF, inline PERFORM and ON EXCEPTION
- EXHIBIT of another special register (XML-CODE, SORT-RETURN): refused by syntax rule 1, or accepted as JSON-CODE is
- EXHIBIT HIGH-VALUES, LOW-VALUES; a level 78; H"nn"
- EXHIBIT without NAMED at 2.1 to 4.0, which the diagram spec has as flagged; the first level with EXHIBIT and the one before it
- EXHIBIT NAMED with DIALECT"ENTCOBOL" NOOUTDD (MFD-28 asserts a refusal today and must change)
- EXIT PROGRAM RETURNING PIC X, X(2), X(3) to an item of the same size; to a larger and a smaller one; to a CALL without RETURNING; the same with GOBACK; the same with P64 (area of 8 bytes)
- EXIT PROGRAM RETURNING 256 to PIC X
- DISK FROM together with VALUE OF FILE-ID
- DISK FROM: item changed while the file is open, then CLOSE; item in LINKAGE; two items of one name, not qualified; a numeric item
- DISK FROM, all spaces: spelling and case of the name after SELECT
- DISK FROM for a line sequential file, and with ASSIGN"DYNAMIC"
- check and graph: the item of DISK FROM is read at OPEN
- PICTURE SYMBOL "Q" with `PIC q99,999`: the same symbol (HRLHLHPDF205)
- Currency string with a national literal; two CURRENCY SIGN clauses; DECIMAL-POINT IS COMMA; BLANK WHEN ZERO
- CURRENCY SIGN "\" in a Shift_JIS source: runs as today (tried in ASCII: `\40,000`)
- Euro string: item behind it in the group, group MOVE, compare, NUMVAL-C, in UTF-8, Shift_JIS and windows-1252
- XML GENERATE of the item with the euro string
- WITH DETAIL for each code: 1, 2, 8, 16, 128, 256, 100, 101, 104, 105, 106; WITH DETAIL together with ON EXCEPTION
- format keeps each new form

B. T0989, json-after-odo

1. **JOD-011 is against the manual.** Nested OCCURS DEPENDING needs ODOSLIDE: "you must set the ODOSLIDE Compiler directive" (link text in HRLHLHPDF40F ED 2.1 en; page GUID-C0AA0079, VC 11.0 ja). HRLHLHPDF40F syntax rule 8b forbids it too. With NOODOSLIDE it must be refused, as today. With ODOSLIDE it gives the array (tried: runs today).
2. **JOD-020: the tutorial program still stops after this change.**
   - Its input has `"salary":"€40,000"` for PIC X(7). Tried: "not supported: characters other than ASCII for S in JSON". Neither table has this case.
   - JSON-STATUS is missing. With the text of Appendix B it is at least 11: 1 for `_reference`, 2 for `reference`, 8 for the short tables. If the 9 bytes of UTF-8 count for X(7), 256 is added.
   - Say which text is the input, and which task owns the euro in PARSE.
3. **JOD-008 has the wrong lower limit.** HRLHLHPDF40F general rule 4b wants integer-1 to integer-2, not 0.
   - Tried: `OCCURS 2 TO 5` with count 1 runs silently, and the message for 6 says "from 0 to 5".
   - The tutorial sets 0 for `1 to 5`. So 0 there is supported by an example against the rule, and 1 in `2 TO 5` by nothing. Two rows, both pages cited.
4. **JOD-014 mixes a settled and an open case.**
   - Overlap with the item after the table is forbidden: c5hUvFM3~REdTprn24lLIg syntax rule 8, rO5PKRtYxXpyRfrc_2cbqw rules 9 and 13, HRLHLHPDFC0G rule 3. "No page tells" is wrong.
   - Only the unused room is open: syntax rule 7 against general rule 5 of HRLHLHPDF40F.
   - `n/a` in run, compiled and java is wrong, as the statement runs in all three.
5. **JOD-030 is too thin for the decision to include XML.** A table with 0 occurrences is told by no page for XML, so UXJ002 stays there (tried: refused). It needs its own row, and "Known limits" must say that only JSON is settled.
6. **JOD-001 and 005 expect the same text**, so they do not show which layout was used. Only 004 does. For PARSE no row does: set the count to 2, PARSE, set it to 5, and check the item after the table.
7. **JOD-003 depends on T0964 (UXJ002), which is `planned`.** Until then it is refused. Put it in `depends`, or move the settling of `[]` here (c5hUvFM3~REdTprn24lLIg general rule 8, cpb1742952288102).
8. **JOD-001/002 use `salary`, which needs MFS-060**, while T0988 goes on top of this branch. Use an ASCII item here, and add one row for the whole tutorial program where both are present.
9. **JOD-032 "as today" is no expected result.** Write the text and the values for IBM.
10. **JOD-012 has no values.** The tutorial gives them: `"phoneNumber":[{"num":972301212},{"num":972243688}]`, `"reference":"NS9999"`, no salary.
11. **JOD-033 is about check and graph but has `n/a` everywhere.** Use the columns `check` and `graph`, one row each.
12. **JOD-025 has no valid look-alike.** The count is in the record, but PARSE goes INTO a subgroup without it. That must run.

**Missing rows, B**
- NOODOSLIDE, nested tables with DEPENDING ON: refused before the run; ODOSLIDE: the array
- DIALECT"ENTCOBOL" (sets ODOSLIDE, HRCDRHCDIRB5) and ODOOSVS (sets it, HRCDRHCDIR4N): layout of the item after the table
- ODOSLIDE: the count changes between the MOVE and GENERATE: data "can be lost" (HRLHLHPDF40F), so no contents are shown
- Count after another such table: refused (HRLHLHPDF40F general rule 3)
- Count at integer-1 and at integer-2; one below integer-1; 0 with `1 TO 5`
- Two tables with one count; count in LINKAGE; count signed, COMP-3, COMP-5
- COUNT IN item which overlaps the group: refused (c5hUvFM3~REdTprn24lLIg rule 21)
- The group in LINKAGE, LOCAL-STORAGE, a file record, and as EXTERNAL
- REDEFINES and SYNCHRONIZED in the record, NOODOSLIDE and ODOSLIDE
- 88, FILLER and a REDEFINES item after the table
- OCCURS UNBOUNDED: PARSE refused (rO5PKRtYxXpyRfrc_2cbqw rule 15); GENERATE
- PARSE: null in the array (64); null for the item after the table (32); text cut off (256) in the item after the table
- PARSE: item after the table comes first in the text; exception (104) in the item after the table
- PARSE and GENERATE with OMITTED for the table: anonymous array
- PARSE of the euro into PIC X(7)
- XML GENERATE: count 0; ATTRIBUTES (the item after the table is one, the table is not); COUNT; receiver too small; ODOSLIDE; Java
- GENERATE and PARSE inside IF, and with ON EXCEPTION and NOT ON EXCEPTION
- First releases: JSON GENERATE 3.0, JSON PARSE 5.0, and the version before each
- DISPLAY, MOVE and INITIALIZE of the whole group in a program that also has JSON GENERATE: still refused before anything runs

**Proposed lines for `cases.md`**
- "A point that every execution of a statement meets (first execution, message) makes the other rows of that statement unreachable at the default."
- "A row 'the example runs': go through every line of the example, not only the statement of the row; compare the program text in other editions."

### Decisions on the review (PM, 2026-12-29)

- MFS-014 and MFS-013 are settled by the OS/VS COBOL guide (see above), so MFS-010 to 015 run at the default level.
- WITH DETAIL: the phrase is accepted and the statement runs. Only when a message is due does the default level stop, at the statement; at `unguaranteed` the message is written with a warning. MFS-070 runs, MFS-071 to 073 name the level.
- MFS-033: the reviewer's reading holds. The example runs; an alphanumeric item not larger than the area is given back to an item of the same type and size; different sizes stay refused except the integer of MFS-034. GIV-011, 012, 013 and 019 are narrowed in the same commit. giving.tsv is changed by T0884 too, so this part comes after T0884 is committed.
- MFS-005 has a level `unguaranteed` (all groups shown).

### PM, 2026-12-29

EXHIBIT, DISK FROM, the euro currency string and RETURNING of a short item are written after T0708, T0957, T0984, T0916 and T0884 are in a batch.

## Review 2 (RETURN)

WITH DETAIL, by reading: second part of the last review in tasks/T0989-*.md, two short points.

## Review 3 (RETURN)

T0988 (rest): RETURN, short; no wrong result found in the product code. T0991: PASS by reading.
Basis: patches on 0c0a57342, never compiled when I read them. The worktree /home/demo/Workspaces/koopa-rs-t0991-on-t0988 now also has unstaged edits (editing_of split from numeric_editing, and an unused variable in java calls.rs). They look harmless, but they are in neither patch.

**T0988, holds it up**
1. **UDT066, search incomplete.** docs/evidence/micro-focus.md#mf-currency-string searched "currency string" and PICTURE SYMBOL, not "currency symbol". Missing:
   - Directive NLS-CURRENCY-LENGTH (fpk1742953132486_2, VC 12.0; GUID-6508FD4C-B346-4318-B077-0455676A5D6F, VC 2.3 U2 and later): "the number of bytes to allocate for the currency symbol in a PIC field", 1 to 32. It needs NLS.
   - HRLHLHPDF205 limits the string to 32 bytes in 6.0 to 11.0 ja and 7.0 en, but 2.1 en says "any length". data.toml cites the 32 without the edition.
   - Both speak for bytes, which our layout already counts. Neither says it outright for a string without NLS. Add the pages; the PM decides between settled as bytes and `unguaranteed` = bytes. Today no level accepts it.
2. **UCA050, record leaves out the deciding sentences.** HRLHLHPDF907: the program operates "as if a MOVE statement had been executed with identifier-1 as the sending item and the system area as the receiving item". HRLHLHPDF804: for RETURN-CODE the area is a numeric COMP-5 item. An alphanumeric MOVE would give spaces behind the item, a numeric one something else, so the refusal stands. Quote both in the record and calls.toml; "is not told" alone is too strong.
3. **User guide missing.** docs/using (en, zh, ja) has no word on EXHIBIT. By default URR065 refuses the common `EXHIBIT NAMED item-in-a-group`, and URR067 ends a run. Tell the message and the setting, with a tested example.

**The other points: nothing found settles them, refusals stand**
- URR065: the only output is the picture urd1742952287901. The tutorials omh1742952288002 (a level 01 item) and kvw1742952960731 (no output) do not help.
- URR066, URR067: HRLHLHPDF906, HRLHLHDMSO01U902/908/911, HP COBOL 5.0 and the change lists are silent.
- UDT067: add two pages to its record. CURRENCY-SIGN"integer" (HRCDRHCDIR2B) takes one character code. DBCS literals are not allowed as literal-6 (HRLHLHDBCS0P, HRLHLHEDBC0J), which matters for Shift_JIS.
- USC048 to USC050: HRLHLHPDF801 (2.1, 11.0, 12.0), SE 4.0 SP2, HP system-reference-1-13 and 1-20, and BKCICIADCFS023 are silent on them.

**T0988, notes (do not hold it up)**
- crates/cobaltite-ir/src/calls.rs:316 `is_integer_given` decides by the operand's text. By reading, a level 78 constant of value 1 in `EXIT PROGRAM RETURNING` into PIC X is refused, while the literal 1 is taken. Not tried. Test it.
- Layout and graph give the byte length of a UDT066 or UDT067 item as a fact, while run refuses it. Say it is assumed.
- EXHIBIT CHANGED compares by the collating sequence. With `ALPHABET ... ALSO`, a change between two characters of equal rank is not seen.
- national.rs: HRLHLHPDF40Q supports the refusal in national items; cite it.

**T0991**
- T0991-on-T0988.patch has the same changed lines as T0991.patch (1588, same hash when sorted), so Review 2 holds for them. I did not read its source again in detail.

**Not read:** T0991 tests in full; zh and ja texts; the code for EXTERNAL files with other DISK FROM items (I read its test).
**Not run by me, needed before the merge:** workspace check; interp, java, semantics, runtime, parser, rules, console and cli tests; golden full (Cobol.kg changed); diagram overview; precheck. T0984, T0916 and T0884 are not in batch294 and may conflict.

**Proposed line for cases.md:** "A search for a point also covers other words for the same thing (currency string, symbol, sign), the directives about it, and general rules with 'as if a MOVE'."

## Review 4 (PASS)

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
- 2026-12-29 12:23 Common run of e600f23b1 on i-0d52693e7ee1cfb95 started; log ~/.cobaltite/logs/t0988-common.log
- 2026-12-29 12:25 Moved to i-001a82d76178da5dc before anything was compiled (first machine overloaded)
- 2026-12-29 13:52 Common run of e600f23b1: 44 red. Rebased on batch 294 and then on 45afa2fad, corrected. Product defects found by it: levels of USC049/USC050 lost while running; TIME-OUT without WITH made AUTO, BELL, ... and, for IBM and NonStop, TIMEOUT keywords in ACCEPT; NUMVAL-C did not take a currency string which is not UTF-8; UXJ025 named JSON GENERATE at XML GENERATE; Java wrote "!p == 0L" for a negated condition on a pointer (on main too).
- 2026-12-29 13:52 Findings, no new task: MFS-148, the vendor example HRLHLHEXAM03 is refused, as SET of a procedure pointer TO ENTRY takes no ENTRY point ("there is no program"); valid code refused. Not looked at further.
- 2026-12-29 13:52 three_ways: ten lines for the position of a message (Java names the CALL), two for not yet (EXHIBIT CHANGED, call x"af").
- 2026-12-29 13:52 MFS-148 begun by order of the coordinator (code only, no machine), a commit of its own.

## Review 5 (PASS)

T0988 and T0991, 0d2555c09: **PASS**, nothing holds up. I read what changed since e600f23b1 and the author's logs; I built and ran nothing. (The worktree is /home/demo/Workspaces/koopa-rs-t0988-on-b294.)
- **10 three_ways lines: position only.** I compared the message pairs in the logs by script: all ten are the same text once `file:line:column` is removed. The kind `java errors` means that only the messages differ, not output, status or files. run names the GOBACK or EXIT in the called program, Java the CALL. The last three_ways run of the named programs is green (t0988-w2.log).
- **NUMVAL-C (MFS-119):** right. runtime/src/functions.rs:218 now compares bytes, and Java is tested with UTF-8, Shift_JIS and windows-1252.
- **TIME-OUT without WITH:** right. Only this phrase is taken without WITH in MF from level 7 on; IBM, ILE, NonStop, ISO and Fujitsu are left out (Cobol.kg:5212).
- **USC049/USC050:** the levels now reach the run (runtime/src/screen/program.rs, `RUNNING`). Both are tested at every level where they stop (interp/tests/unspecified_screens.rs:159-168).
- **UXJ025:** names JSON or XML, in run and Java, tested at `refuse` and `unguaranteed`.
- **Java `PERFORM UNTIL P = NULL`:** right. The relation itself is turned round (texts.rs, `Condition::Addresses`), and `NOT … AND NOT …` is tested too.
- **`BEFORE TIME 0`:** a waiting key is read, a release or a resize is not taken for one (console/src/lib.rs, `first_key`). docs/using/screens.md:67 tells old and new. The page is silent on 0, and the test comment says so.
- **Note 1:** a Java user is sent to the CALL, not to the statement which gives the item back; the message does name program and item. C0 M0 R6 G0 U6 = 18.
- **Note 2:** MFS-119 has `read` for compiled; `NUMVAL-C` is in none of the `currency-*.cbl` programs. Add it to one. C0 M0 R6 G0 U6 = 18.
- **Not run, by the task file:** NIST and the full three_ways. The grammar changed, so the batch needs golden full.
- 2026-12-29 13:55 Merge of batch295 (82e4e6451) begun by order of the coordinator, before MFS-148.
- 2026-12-29 14:38 82e4e6451 merged into t0988-t0991-b294: `e686d1fd6`, not fully tested (check without warnings, golden full, interp, rules and semantics passed; the Java tests which were red have the corrections of batch295b; three_ways and precheck not run). MFS-148 written on branch t0988-mfs148-wip, `1f682e959`, never compiled. By order of the coordinator no machine today; the frozen batch 295b is merged when its final commit id comes.
