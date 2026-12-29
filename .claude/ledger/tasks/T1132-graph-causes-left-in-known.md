---
id: T1132
title: Graph - data flow causes which tests/flow/known.tsv still lists
short: 数据流图：清单里剩下的缺失
state: running
priority: high
size: S
estimate_h: 4
actual_min: 128
owner: runtime-engineer
worktree: ../koopa-rs-c-t1132-uses
branch: t1132-uses-code
depends: [T0880, T1017, T0886]
claims: []
progress: 75
batch: 298
---

## Brief

apps/cobaltite-cli/tests/flow/known.tsv lists defects of the graph as known: sqlda, lob-locators, cics-below, address-of, returning at GOBACK, initialize (FASTINIT), depending-on, reports, debugging. Correct each in the graph (uses/reach as run does), remove its line, add a row DFL-... to design/cases; what the graph cannot know is told as unknown (page and test). Also: docs/using does not tell graph users of the new edges of batch 296 (GEN-SQLCA fields, SORT-RETURN, DECLARE, LENGTH IN, EXEC DLI LENGTH/KEYS, CD). Start: tasks/T0880-*.md, last section.

## Log
- 2026-12-30 PM: section 10 of the study holds over 2, 6, 7. Line 2 (HANDLE ABEND RESET) is corrected here with `abend-program`; SELECT ROWID INTO an SQL-ROWID belongs to the slice. 4 h. Design next.
- 2026-12-29 PM: decisions on studies/T1132.md: this task is slice 1 (lines 18, 19, 23, 28, 29) and the comparison (the 15 entries that are no graph defects); the slices "count behind a table", "debugging, RETURNING, CICS", "SORT status, screens, ACCEPT, FASTINIT, signs" and the guide are T1123. USE FOR DEBUGGING is told in unknown, without edges; RETURNING of IBM is PASSES with back; ACCEPT without UPDATE after a search.

- 2026-12-29 23:59 task-investigator: study written, studies/T1132.md; no code, no design, no commit. All 38 entries still so; 15 are limits of the comparison.

- 2026-12-30 00:09 feasibility-checker: PASS with corrections, studies/T1132.md section 10. PREPARE INTO and an SQLDA without colon are missing in the study; line 2 is a silent gap; lines 23 and 28 need the comparison too; estimate 4 h.

- 2026-12-30 00:49 internal-designer: design committed, 7276a630f. Programs tried with the existing binary, the comparison rules with a prototype over tests/compile, flow/programs, tests/graph/cases and NIST. Not cargo-tested: no code yet.

- 2026-12-30 01:05 internal-designer: the eleven points of design-review1 corrected, c25c85dfb. Rules address and length dropped, report only for runs. New rows DFL-880 to 887, FLT-036 to 039.

- 2026-12-30 01:06 internal-designer: PM decision on point 11: a locator stays `write` where no page tells of a read, 0bba5235d (DFL-857, 885 to 887).

- 2026-12-30 01:10 internal-designer: review 2 corrected, f80191b6a: only the excused side of a pair is replaced, `path` and `named_by` in place of `own` (FLT-037, 040 to 043). Prototype again over all programs: no new finding.

- 2026-12-30 04:15 runtime-engineer: started the code; merging t1132-uses into t1132-uses-code first.

- 2026-12-30 04:22 runtime-engineer: merge committed, dbc994650 (rows of both sides; the row of index-names is FLT-044, as FLT-022 is that of T1138 on main). First draft of semantics, handles.rs, recorder and record in the worktree, not committed, not compiled; the comparison is not begun. Waiting for selfcheck/T1132-points.md, meanwhile the list of readers.

- 2026-12-30 04:23 runtime-engineer: readers listed in selfcheck/T1132-code.tsv (no other place answers these questions; run, compile and Java do not see the new accesses). To try once compiled: a redefinition of a locator, and a group with one, filled only by INTO (DAT003).

- 2026-12-30 05:07 runtime-engineer: code, tests, rows, design pages and guide written; everything run is green but NIST at full size (DB105A, IC233A, IC234A): three questions to the design, see Result. Not committed beyond dbc994650. Progress 75 %: left are the answers, their rows, precheck and the commit.

- 2026-12-30 05:12 runtime-engineer: answers of the design read (~/.cobaltite/patches/T1132/design-answers.md); into the design pages and rows first, then the code.

## Time

- 2026-12-29 23:43 → 2026-12-29 23:59 task-investigator (study)
- 2026-12-30 00:00 → 2026-12-30 00:09 feasibility-checker
- 2026-12-30 00:09 → 2026-12-30 00:49 internal-designer (design; with a pause by the usage limit)
- 2026-12-30 00:54 → 2026-12-30 01:05 internal-designer (design, round 2)
- 2026-12-30 04:15 → 2026-12-30 05:07 runtime-engineer (code; 52 min, with waits for the points and the pool)
- 2026-12-30 05:10 → (open) runtime-engineer (code, answers of the design)

## Design

Commits 7276a630f, c25c85dfb: design/dataflow.md "What a statement does with a place that has a value before", design/flow-trace.md "What is right although the edge is missing", design/reads.md; rows DFL-836 to 887, FLT-022 to 043, RDS-009 to 011.

### known.tsv (file lines, header = 1)

- Go: 2, 5-10, 18, 19, 20, 23, 26, 28, 29, 32 (15 lines). Lines 2, 18, 19, 23, 28, 29 need the change of the product, the others only the rules of the comparison.
- Stay, as no rule can be narrow enough: 21, 22, 33 (addresses), 39 (FUNCTION LENGTH), 34 (reports of the lowered program). Line 34 gets four more programs, which line 26 covered: `report|report-mf|rwhardpage-hardpg1-mf|rwhardpage-hardpg2-mf`.
- New (tabs) `search-all read write SEARCH - index mf/dfl005|mf/dfl624 mf/dfl005 reads`.
- Stay for T1123: 3, 4, 11-17, 24, 25, 27, 30, 31, 35-38. 24 entries in all.
- `a_known_defect_which_is_gone_is_found` takes the program `debugging` (lines 3 and 27) instead of `index-names`.

### For the engineer

- New facts of the record (`by`, `path`, `by_writer`, `by_reader`, `writer_path`, `reader_path`, `passes`, `reports`): recorder in crates/cobaltite-interp/src/memory.rs, output in apps/cobaltite-cli/src/flow_trace.rs. `Statement::kind` of the program tells GENERATE, INITIATE, TERMINATE. The places of RD groups need `position` of crates/cobaltite-ir/src/syntax.rs, which is pub(crate) now.
- Not proved before the code: the rules which need `by`. The prototype asked each statement that could be it; with the one which the run must mean, all programs and NIST are clean. A finding there goes back to the design; the rule is not widened.

### Where the study (section 10) is corrected

- Lines 21, 22, 33, 34 and 39 do not go. Two sources with one basename (address-passed) were mixed up in the comparison; the key of program and place corrects that.
- No DAT003 for a locator without ALLOCATE: `is_own` leaves out items of a pseudotype (DFL-879).


### Guide (en, zh, ja, same commit as the code)

- docs/ai/graph-export/README.md: `abend-program` at RESET (en 973, zh/ja 600); `address` for OPEN, FETCH, EXECUTE of Db2 and OpenESQL (en 990, zh/ja 610); SQLDA with PREPARE INTO and without a colon (en 596, zh/ja 390); INVOKE ... AS (near en 457), also under `alias` (en 994); EXECUTE ... INTO DESCRIPTOR; locators; rows in the table "format 24 to 25", which T1017 creates.
- docs/using/unused-values.md: INVOKE ... AS, SQLDA without a colon, CAL001 and DAT002 instead of the old remarks, with a tested example (apps/cobaltite-cli/tests/check_for.rs:533).

### Shared places

- FORMAT: nothing new in value or shape here, so no raise of its own; 25 of T1017 and T0886 holds.
- T1017, at the join (whoever comes second):
  - given.rs: `sent_to` (about line 303) and its use in the arm `invokeStatement` go; the item comes from the `in_out` use (line 93). `*can_leave = true` in that arm stays. An object reference has no `in_out`, so its filter goes too.
  - design/mf-linkage-parts.md:174, "INVOKE ... AS", becomes: "The use of A in `INVOKE A AS C` has `in_out` (`Finder::is_sent_to` of `uses.rs`), so it is given away like an argument. `invoke_phrase` has no phrase for it (LKP-165)."
  - LKP-165 and LKP-166 belong to the unit test of the join; `AS OBJECT` stays read only. The item then also has `linkage-memory` (LKP-166).
- T0886: `measures` becomes pub in uses.rs; no contradiction.
- expected.tsv and dataflow.tsv: rows are appended; a join takes the union.

### Unit test

flow_trace, reads, graph cases, check_for, and `nist` (report and CD programs, whose lines go).

## Result

State: in the worktree, not committed (a full NIST run is red); also as a patch on dbc994650: ~/.cobaltite/patches/T1132/t1132-uses-code-on-dbc994650.patch. Self-check: selfcheck/T1132-code.tsv. Logs: ~/.cobaltite/scratch-moved/T1132/.

### Questions to the design (no rule was widened)

1. IC233A 388 to 314, 316, 341, 389 and IC234A 348 to 349: the write below the CALL is in a USE GLOBAL procedure of the outer program, performed for the READ of the contained one (511 to 211). The graph tells `use-global` at that READ, "no REACHES goes through it" (graph-export README), but "Told" of flow-trace.md does not have the word. Proposal: told, if a statement on `writer_path` or `reader_path` has `use-global` and the next one below is in a program around its own. `use-reporting` is the same for GENERATE and TERMINATE (seen in a trial, in no program of the tests).
2. DB105A, pairs of the index-name STACK-INDEX, `no-path`: the cause `debugging`. Pairs of index-names are compared only now, and line 3 of known.tsv has the kind `working-storage` alone. Proposal: `working-storage|index` there; same cause, same programs.
3. One GENERATE or TERMINATE which prints at two entries: the pair from it to itself (`by` on both sides, `no-path`). By the decision "What a statement reads of what it wrote itself is no edge" it is none, but the record does not tell the execution of `by`. In no program of the tests; seen with LINE-COUNTER in a trial. Proposal: the recorder leaves it out, by the execution of the statement in `by`.

### Where the code or a row is not as the design had it (for its review)

- DFL-857: `reach 3:CL<1,2`, not `<2`: a block can end before its INTO (6-6; as DFL-043, 239, 340). DFL-880: the third statement has `linkage-memory` too, G1 being a part of G (T1017, HRLHLHEXAM04). DFL-868, 875: with STOP RUN, else a second call has the value.
- OpenESQL: "the colon is optional" in DESCRIBE, FETCH, EXECUTE and OPEN (ELF1742952514882, WYI1742952484157, XHP1742952515067, XTH1742952515813, ED 11.0 en), so DA without a colon is of the page there; and `describeOracle` (SELECT LIST FOR, BIND VARIABLES FOR) is a fifth place of an SQLDA. The test describe_cursor_in_check_lint_and_graph of graph.rs has `update` for `any` by the first of these pages.
- `named_by`: an index-name and the record area of a GLOBAL file have no item and are the same by program and name (undefined-global-read-ibm). RESET: declarative sections are entries of the walk (P7).
- FLT-022 of this task is FLT-044: T1138 has FLT-022 on main. Range in row-ids.md to be entered.
- tests/flow/controls has programs for one test each, outside of the comparison of all programs.

### Tests

- flow_trace 31/31; graph 89 (2 ignored: ArcadeDB), graph_cases 28, reads 9, check_for 35, cobaltite-semantics, design_cases, manual_pages, docs_contents: green. three_ways for the programs of the change: green. cargo check of the workspace: no warnings.
- The other commands of tests-for.py: green, before the last small edits.
- NIST: the sample is green, the full size is red with the findings of 1 and 2 in all three dialects.
- Not run: precheck (needs a commit).

## Notes for others

- three_ways, whole: `differences.tsv: the program is in no test any more: gnucobol.rs::zoned_moves_to_characters#c2654949`. This task does not touch it; 260b00775 (T1126) changed that test. Not tried on the base alone.
- unlisted.tsv has no lines for SEND, PURGE and ENABLE of a CD (`storage`), only for RECEIVE: seen when such a program is compared.
- With two reports of which the source names the LINE-COUNTER of one, the comparison takes both for one register, by the name.
- The new edges of batch 296 in docs/using: T1123, by the decision of 2026-12-29.

- FREE of a locator or SQL-ROWID stays `any`; DESCRIBE TABLE, DESCRIBE PROCEDURE and CALL ... USING DESCRIPTOR are not in the grammar (known limits of design/dataflow.md). No task yet.

## Review 1 (RETURN)

T1132 slice 1, commit 7276a630f: **RETURN**. All points are first round. Trials used target/debug/cobaltite (scratchpad T1132r); "read" means from the code only.
1. **`external` hides a lost argument.** `CALL "S" USING X` with X EXTERNAL: the record has X at the CALL as `below: true, global: false`, and the item has `external` (tried). If the graph lost that USES, the rule excuses it; today such a loss is a finding (FLT-020). Limit it to items the statement does not pass, and add that control. The record has no "passed" mark, so `inside` ("which it does not pass") needs the source of that fact too.
2. **`length` hides a lost read.** `MOVE X(1:FUNCTION LENGTH(X)) TO Y` has USES `length` and `read` of X (tried). Without `read` the rule still says right, for every program; the line it replaces covered only dfl627. LENGTH in the text proves nothing more. It must be the argument of the function itself, with this row as control.
3. **`report` and `control` ask the program, not the report.** Two RDs with SOURCE A: the run reads A at both entries (tried). If GENERATE D2 loses A, GENERATE D1 excuses it. `controls` is also per program, while FLT-030 says "of the report". Match the report of the entry; add a row with two reports.
4. **`address` is too wide.** Any USES of X is enough, so in `CALL "S" USING X ADDRESS OF X` the first operand excuses the loss of the second. "`::` or AT in the text and a USES of a pointer" takes any pointer, and the AT of DISPLAY or EXEC SQL. Ask for the operand and the pointer dereferenced (read).
5. **`fields` does not say where the fields come from.** If from the graph's USES, a lost field leaves "no byte in common" and is right; the USES check misses it too, as the run has the whole area and any field covers it (read). Take them from the table by statement, and add a control with one field's USES removed.
6. **The text contradicts itself.** "Looks there: if it is not there either, it is a finding", but `later-call`, `external`, `xctl` and `control` are right "always". Look up the CALL-to-CALL pair for `later-call`; for the others say that nothing is looked up, and why. Known limits lack two things: `inside` pairs accept one edge of any statement below, so a second lost one is not seen; `abend-program` excuses each `no-path` of a LINKAGE item in that program, also where the writer cannot reach the RESET.
7. **T1017: two rules for one question.** `sent_to` (given.rs:303) stays beside `Finder::is_sent_to`; the task file only drops the double. Remove `sent_to`, take the item from the `in_out` use, keep `can_leave`. The design pages do not say this, and design/mf-linkage-parts.md:174 there ("So A is looked for besides") becomes wrong. LKP-165 and 166 belong to the unit test of the join. AS OBJECT is right in both.
8. **`alias` is not mentioned.** With `Any` and `in_out`, `INVOKE X AS C "m" USING X` (or RETURNING X) gets `alias` from `twice` in shared.rs; `INVOKE C "m" USING X X` has it today (tried). It needs a sentence, a row and the guide.
9. **SQLDA after EXECUTE ... INTO DESCRIPTOR.** `:DA` is `write` for Db2 and OpenESQL (tried), as `executeInto` comes before `descriptorName` in `sql_access`; the bare DA would become `r` with `address`. That is two answers, against the page's own table. `run` refuses the form, but the graph exports it. Give the access and a row for both. Also unsaid: an item after `USING SQL DESCRIPTOR :D` and in `DESCRIBE ... USING DESCRIPTOR :D` (read as SQLDA, or left `any`?).
10. **Page for the bare SQLDA.** SC27-8859-02 p. 1948 is an example "in a PL/I program", and p. 233 demands the colon. For COBOL it is `ours` (`run` executes it); correct DFL-849, 850, 874, 875, 877, 878 and the page.
11. **Locators.** The table says INTO of SELECT, FETCH, VALUES and RETURNING; the rule says every `Write` except ALLOCATE and LOB. GET DESCRIPTOR, `:CL := ...`, an OUT bind and EXECUTE INTO are thus open, and 13-5 and E-7 are cited only for INTO. Name them, with a row each or `any`.
Sound: the other pages opened (Db2 pp. 1979, 1981, 1985, 2165; CICS Guide pp. 308, 372; clintr0k; opfwin 18.2.2); `update` for INVOKE ... AS and DESCRIBE; the RESET walk; the DAT and CAL changes (DAT002 and CAL001 tried with INVOKE ... USING). Not opened: Pro*COBOL, NetCOBOL, HRLHLH pages, CICS Reference. Size is fine, no cut.

## Review 2 (RETURN)

T1132 slice 1, round 2, commit c25c85dfb: **RETURN**, for one point. The other ten are settled.
1. **`inside`, pairs: "exactly `by_writer` to exactly `by_reader`" makes a finding of a correct graph** (new in this round). OUTR has G GLOBAL: `MOVE 1 TO G. CALL "S" USING G. CALL "INNR".` S adds to its parameter, and the contained INNR does `DISPLAY G`. Tried: the record has the pair CALL "S" (line 8) to CALL "INNR" (line 9), and the reader has its USES only by `inside`. `by_writer` is the ADD in S (line 24), `by_reader` the DISPLAY (line 14). The graph has the correct edge 8 to 14, and none from 24, as the ADD writes L.
   - Correction: only the side excused by `inside` or `report` is replaced by its `by`. A side with its own USES stands for itself.
   - Same root (read, not tried): `by` is the innermost statement. In `CALL "SUBG" GIVING T(I)`, I GLOBAL or EXTERNAL, where SUBG does `CALL "S" USING I`, `own` is the parameter of S, so neither `inside` nor `external` holds, although the CALL in SUBG has the USES. For these two rules take the uppermost statement below the CALL which names the item itself. `later-call` can keep the innermost one.
   - Rows: both programs without a finding; then the first without the edge 8 to 14, and the second without the USES of I at the CALL in SUBG: a finding each.
Control rows: each rule has one in which the real loss is still a finding. `index-name` FLT-022, `later-call` 023, `inside` 024, `external` 025 (also the passed item), `xctl` 026, `report` 029 and 036, `control` 030, `fields` 031, SQLVAR 032, RESET 033. Addresses, FUNCTION LENGTH and reports of the lowered program are again lines of known.tsv and say what they cover.
Also checked: the CD sizes add up (87, 33, 10 + 13n). A control in a PAGE FOOTING at TERMINATE is USES in the graph (tried), so leaving that entry out of `control` is right. The T1017 join is now one rule, with its text in the task file.
PM decision, no finding: it changes the table row "any other statement", the bullets on `Any`, and DFL-857 and 885 to 887.
Not opened: the Pro*COBOL pages newly cited (5-13, 10-11, 13-4, 13-6, 13-19, 13-24). Next round: only point 1 and the text of the PM decision.
