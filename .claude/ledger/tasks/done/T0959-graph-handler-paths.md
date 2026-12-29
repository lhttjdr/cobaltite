---
id: T0959
title: Graph - paths of XML PARSE procedures and HANDLE CONDITION are missing
short: 图：XML PARSE、HANDLE CONDITION 路径
state: merged
priority: high
size: M
estimate_h: 3
owner: runtime-engineer
worktree: ../koopa-rs-t0959-handler-paths
branch: t0959-handler-paths
depends: [T0923]
updated: 2026-12-29 12:48
claims: [crates/cobaltite-graph, crates/cobaltite-semantics/src/flow.rs]
progress: 100
commits: [6686d7c16, 9c4a04ec5, c38a699ba]
actual_min: 106
batch: 295
---

## Brief

Paths lost without a word in the exported graph (review of T0923; `known.tsv` lines 2 and 3, `handlers`):

- XML PARSE: the processing procedure runs again for the next event; the graph has no way back (`markup-xml-ibm`).
- HANDLE CONDITION: a write between HANDLE and the failing command does not reach the label (DFL-049, `defect`).

Add the edges, take the lines out of known.tsv, so that the comparison with real runs proves them. Correct the sentence "no edges yet" of docs/ai/graph-export/README.md (en, zh, ja).

## Design

- XML PARSE: control returns to the parser after each event (Enterprise COBOL 6.4 LR, pp. 491, 493), and the parser may read identifier-1 again (END-OF-INPUT). In flow.rs the PERFORM of the processing procedure goes on to the XML PARSE statement too, case `loop`; out stays `return`.
- CICS: a new module of cobaltite-graph. The edge leaves the command which fails, no longer the HANDLE. Which settings may be active at a command is a forward analysis over the nodes (facts: condition or key, action, how many PUSH above it), repeated until the new edges bring no further ones. `flow.rs` keeps its simple way for check and lint (what can be reached is the same).
- Which command raises which condition: a table from the `Conditions:` lines of the Application Programming Reference (296 forms). A command which the table lacks (SPI) can raise any.

## Cases

APR = CICS TS 5.3 Application Programming Reference SC34-7402-00, APG = Application Programming Guide SC34-7401-00 (printed pages). Rows DFL-341 on.

| Case | Expected | Page |
| --- | --- | --- |
| HANDLE CONDITION c(L), a write, a command which can raise c | edge from the command, not from HANDLE; the write reaches L | APR 318 |
| Command before the HANDLE | no edge | APR 318 |
| RESP, NOHANDLE on the command | no edge to the labels of conditions | APR 319, APG 361, 365 |
| A second HANDLE for c | only the new label | APR 318 |
| HANDLE c without label, ERROR(L) active | c does not go to ERROR | APR 318 |
| IGNORE CONDITION c, ERROR(L) active | c goes on | APR 320 |
| Condition which the command does not have | no edge | `Conditions:` of the command |
| ERROR(L) | from each command with a condition which nothing names and whose default is an abend | APR 318, APG 365 |
| PUSH, POP, two PUSH and one POP | nothing active after PUSH; as before after POP | APR 418, 424 |
| HANDLE in a branch, in a performed paragraph | may be active: edge and `next` | as above |
| The label's own commands while HANDLE is active | edge to the label again | APG 360 |
| HANDLE AID key(L), ANYKEY(L) | from RECEIVE and RECEIVE MAP only; what they received reaches L | APR 316, APG 819 |
| Key without label; RECEIVE with RESP | no edge | APR 316, APG 366, 819 |
| HANDLE ABEND LABEL(L), ABEND | edge `cics:ABEND`; none for ABEND CANCEL | APR 314 |
| HANDLE ABEND, another command which can fail, with RESP too; LINK (the linked program abends) | edge | APR 314, APG 372 |
| HANDLE ABEND CANCEL, PROGRAM; RESET | none; again | APR 315 |
| In the label the exit is not active until RESET | no edge; edge after RESET | APG 372 |
| Program check at a statement which is no command | no edges (each statement would be a block); told by `unknown` of the HANDLE ABEND | APG 372 |
| CALL of a program which fails | none: its handles are its own (CBLPSHPOP) or it is an error | APG 27 |
| RETURN, XCTL with a condition | edge, no `next` | APR 547 |
| XML PARSE: a value left for the next event, THRU, identifier-1 changed in the procedure, a procedure which never returns | back to XML PARSE; the write reaches; nothing after | LR 491, 493 |
| run, compiled, Java, check, lint | do not apply: they do not read this graph; the comparison with runs loses its lines `handlers` | |

## Log

- 2026-12-29 05:10 runtime-engineer: started; pages read, table above. Found on the way: HANDLE ABEND CANCEL and then RESET. APR 315 says that RESET reactivates a cancelled exit; control.rs of cobaltite-description forgets it at CANCEL (not measured, no claim of this task)
- 2026-12-29 05:14 runtime-engineer: written, uncommitted, not built: `handles.rs` and `cics_conditions.tsv` (228 commands) in cobaltite-graph, `with_handles` in control.rs, XML PARSE in flow.rs, `unknown: ["abend"]`, FORMAT 22, DFL-341 to 366, docs in three languages, `handlers` out of known.tsv. First run on i-0cd464944c086fd77 at 05:45
- 2026-12-29 05:46 runtime-engineer: worktree on batch292 de77d60b7, still uncommitted (stash bcb4dc084 is a copy). The 05:45 run did not start (machine gone); first build on i-02ce7c4a7bf3fb690 after the NIST run of T0888
- 2026-12-29 05:55 runtime-engineer: 6686d7c16 on de77d60b7. Green: cobaltite-semantics, -lint, -graph; rules manual_pages, design_cases, docs_contents; cli graph, graph_cases, flow_trace (without the lines `handlers`), analyze_output, lint, lint_cics, lint_file, with_data, json, semantics. Precheck and the time of big programs run
- 2026-12-29 06:14 runtime-engineer: a generated program with 200 HANDLE CONDITION took 400 s (2000 paragraphs) and 45 s (500): facts as bits in 9c4a04ec5, now 38 s (800,600 edges) and 2.3 s, graphs byte for byte the same for 500 r, 2000 r, 500 h. 6 HANDLEs in 2000 paragraphs: 9.5 s, without 4.9 s. Precheck of 9c4a04ec5 against de77d60b7 ok
- 2026-12-29 06:25 runtime-engineer: returned with 5 points; written: comments out of the words of a command (handles.rs, cics.rs), program checks hand their facts to the label, unreached code from its sources whatever the order, XCTL and the default actions by command in the table, `handle-label` and `abend-program`, edges computed once. Rows renumbered to DFL-401 to 426, new 438 to 450 (427 to 437 are of T0977, T0978, written too). Test runs
- 2026-12-29 06:44 runtime-engineer: c38a699ba alone: 417 tests of semantics, graph --lib, lint flow, cli graph, graph_cases, flow_trace green. Precheck of the tip with T0977 and T0978 against 9c4a04ec5 ok, then only DFL-437 corrected

- 2026-12-29 06:45 runtime-engineer: docs/using/lint.md (en, zh, ja), row DAT002: the value left for the next event of XML PARSE. Uncommitted in the worktree, goes in with the findings of the review; docs tests not run
- 2026-12-29 06:57 runtime-engineer: the seven points of review 2 written, uncommitted, NOT built and not tested (no machine): DSIDERR as FILENOTFOUND, INVTSREQ, `handle-condition`; `pointer` (T0977); `option` and `refused_options` on the Program (T0978); RESP no label; EOC of RECEIVE; FDCLEAR and REWRITE in docs/evidence/micro-focus.md; DFL-451 to 461, one new test in graph.rs. To run: semantics, graph --lib, lint, rules design_cases/manual_pages/docs_contents, cli graph, graph_cases, flow_trace, analyze_output; then commit, precheck

- 2026-12-29 06:56 runtime-engineer: waits for a machine (13th). To do with it too: check and lint on programs with a refused FDCLEAR and with a dereference of unknown storage, before and after; changes of remarks go into docs/using/lint.md (en, zh, ja)
- 2026-12-29 08:59 runtime-engineer: patches for batch 294, in this order, on koopa-rs-join-graph-294 (tree 6fc4db1ff) with t0914.patch: ~/.cobaltite/patches/batch294/t0959.patch, t0977.patch, t0978.patch. Applied one after the other to a copy: ok; NOT built. All seven points of review 2 found in the code. Rows DFL-401 to 403 are now 462 to 464 (T0879 has 385 to 403); format 23, rows in the table "22 | 23" (en, zh, ja). By hand: graph/src/lib.rs, semantics/src/uses.rs, cli tests graph.rs, with_data.rs, expected.tsv, design/dataflow.md, cases/dataflow.tsv, graph-export README, arcadedb, speed, units (three languages), using/lint.md (DAT002, with the sentence of T0914), evidence/micro-focus.md. Check and lint on refused FDCLEAR and unknown dereferences still to do on a machine
- 2026-12-29 12:48 PM: closed, in main with 5b1c90ab8.

## Time
- 2026-12-29 05:10 → 06:14 runtime-engineer (64 min, some of it T0888)
- 2026-12-29 06:14 → 2026-12-29 06:44 runtime-engineer (with T0977 and T0978)
- 2026-12-29 06:46 → 2026-12-29 06:57 runtime-engineer (review 2, with T0977 and T0978)
- 2026-12-29 08:54 → 2026-12-29 08:59 runtime-engineer (patches, with T0977 and T0978)

## Result

- Review points 1 to 5 and the smaller ones: c38a699ba. Default actions are in cics_conditions.tsv by command, in brackets where the task goes on; NOSTG of GETMAIN64 and SPOOL* has no default in the book, so ERROR stays possible there.
- Edges `cics:<condition>` leave the commands which can fail so while the HANDLE may be active; `unknown: ["abend"]` at HANDLE ABEND LABEL; XML PARSE goes back for the next event (`loop`). Format 22. DFL-401 to 426, 438 to 450, DFL-049 and GRF-022 are ok; no line `handlers` in known.tsv.
- flow.rs is shared: check and lint see the way back into the XML PARSE procedure too. Tests: uses.rs `a_value_left_for_the_next_event_of_xml_parse`, lint flow.rs `fall_through`.

## Notes for others

- HANDLE ABEND CANCEL, then RESET: SC34-7402-00 p. 315 says that RESET reactivates a cancelled exit; crates/cobaltite-description/src/cics/exec/control.rs forgets it at CANCEL. Read only, not run.

## Review 1 (RETURN)

T0959 review
Done: In the exported graph, the edges `cics:<condition>` to labels of HANDLE CONDITION, AID and ABEND now leave the commands that can fail while the HANDLE may be active, not the HANDLE itself. The conditions of 228 commands are a table from their pages (SC34-7402-00). HANDLE ABEND LABEL has `unknown: ["abend"]`, because a program check at a statement that is no CICS command goes there too and has no edge. XML PARSE goes back for the next event (`loop`; SC27-8713-03, pp. 491, 493). Graph format is now 22.
Commits: 6686d7c16, 9c4a04ec5 in t0959-handler-paths, on de77d60b7 (without the later merge of main into batch292)
Tests: precheck of 9c4a04ec5 against de77d60b7 ok. On 9c4a04ec5, cli graph 74/74 (2 ignored), graph_cases 6/6 and flow_trace 10/10, with both `handlers` lines out of known.tsv. On 6686d7c16, all of cobaltite-semantics and cobaltite-lint, and cli lint, lint_cics, lint_file, analyze_output, json, semantics; the second commit changes only crates/cobaltite-graph/src/handles.rs. NIST, golden and the full workspace were not run on this branch. For T0888, NIST golden full is green at de77d60b7 without the removed lines.
Docs: docs/ai/graph-export (README, units, arcadedb, speed; en, zh, ja), design/dataflow.md, graph-and-dataflow.md, flow-trace.md, case rows DFL-341 to 366, DFL-049, DFL-324, GRF-022
Affected: run, compiled and Java: none. Readers of the graph: these edges start at other statements and there are more of them; a base of format 21 is refused, so write a new one with `analyze -o` (docs/ai/graph-export/README.md; docs/using is not changed). `check` and `lint` share crates/cobaltite-semantics/src/flow.rs and also see the way back into the XML PARSE procedure, so their findings there may change. Their suites pass, but no test is specific to that.
Speed: a generated program of 2000 paragraphs takes 9.5 s with 6 HANDLEs, 4.9 s with none. An extreme one with 200 HANDLE CONDITIONs takes 38 s (800,600 edges).
Time: 64 minutes, part of it T0888; progress 100 %
Open: (1) no test for `check`/`lint` with the XML PARSE way back. (2) Possible defect in `run`, only read, not run: after HANDLE ABEND CANCEL, RESET should reactivate the exit (SC34-7402-00, p. 315), but crates/cobaltite-description/src/cics/exec/control.rs forgets it at CANCEL.
Needs: a task for Open (2), and your decision whether (1) belongs to this review. T0977 and T0978 are not started; send me a message to begin.
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0959-graph-handler-paths.md; my folder on i-02ce7c4a7bf3fb690 is cleaned.

## Review 2 (RETURN)

**RETURN**: t0959-handler-paths, tip 38ecfff2d (c38a699ba, 1449e1964, 38ecfff2d). 4 must-fix, 3 minor.

"Run" below means the older `target/debug/cobaltite` of the main checkout. I use it only where the branch leaves that code unchanged, or to show the behaviour before the branch. Everything else is by reading.

Must fix

1. **A path is lost without `unknown` when HANDLE CONDITION names a condition that is in no row of the table.**
   - Place: `crates/cobaltite-graph/src/handles.rs`, `Handles::labels` (`can_have`, `is_open`), and `cics_conditions.tsv`.
   - Input: `HANDLE CONDITION DSIDERR(P8)`, then `READ FILE('F') …`.
   - Evidence: SC33-0512-1 (CICS/MVS 2.1.2, allowed where CICS TS is silent) says at READ, WRITE, DELETE and others "DSIDERR is equivalent" to FILENOTFOUND. SC34-7402-00 and SC34-7401-00 do not have the name.
   - Result: no command has an edge to P8, and HANDLE has no `unknown`, because `handle-label` only looks at whether the paragraph exists. The older binary gives `cics:DSIDERR` from the HANDLE (run), so this is a regression.
   - With `ERROR(P9)` as well, the READ goes to P9 for FILENOTFOUND, which is the wrong label.
   - INVTSREQ (RETRIEVE in the same 1991 manual) is lost the same way.
   - Fix: treat DSIDERR as FILENOTFOUND. A name that no row has must be possible at any command, or be told as `unknown`. Add rows for both.

2. **The pointer of `DATA(1:n) AT P1` with an untyped pointer is still wrong (T0977).**
   - Place: `crates/cobaltite-semantics/src/resolve.rs`, `pointer_dereference`. It returns before a `Dereference` is pushed, so the new code in `uses.rs` `visit` never sees the pointer.
   - Input: `01 P1 POINTER.` … `MOVE 'X' TO DATA(1:4) AT P1`. The page allows this form ("must be typed unless used with the DATA keyword").
   - Result (run; the branch does not change this path): the statement has `write` on P1 and no `read`. That false write is in the definitions which reach the next read of P1. There is no `unknown`, and `errors` in the manifest is `[]`.
   - Same cause: with the TYPEDEF in the containing program, `P1::F1` in the contained one gives no read of P1 and no `unknown` (run). My sample also had GLOBAL beside TYPEDEF, which `check` reports.
   - `check` refuses both forms, but the graph exports them without a word. The docs in three languages say that the pointer is `read` "also where the storage at its address is written".
   - DFL-427 to 430 use typed pointers only.

3. **FDCLEAR that is refused as an option disappears from the graph (T0978).**
   - Place: `crates/cobaltite-semantics/src/uses.rs`, `file_of`. It asks only `settings.clears_after_write`.
   - Input: the example of HRCDRHCDIR35 itself, `$set fdclear` before `select file-2` and `$set nofdclear` after it. Also `FDCLEAR"2"` and `FDCLEAR"3"`.
   - `check` says "not supported: the option fdclear, which is not before the first program" (run). The manifest has `errors: []` and no `unknown` (run).
   - By reading, a refused option is not applied, so the clearing WRITE of file-2 is missing and the old value reaches later reads.
   - Fix: tell it as `unknown`, or let the WRITE be one that may clear. Add a row for each of the three forms.

4. **False `handle-label` when a HANDLE has RESP or RESP2.**
   - Place: `crates/cobaltite-graph/src/cics.rs`, `unknowns`. Every option with a value except PROGRAM is taken for a label.
   - Input: `HANDLE ABEND LABEL(P8) RESP(R)`, where P8 exists.
   - Result: `unknown: ["abend", "handle-label"]`. By the docs that means a paragraph is missing, which is not true.
   - Fix: skip RESP and RESP2. Add a row.

Minor

5. **`cics_conditions.tsv`, RECEIVE: `EOC` needs brackets.** SC34-7402-00 pp. 500 and 511 both say "Default action: ignore the condition". As it stands, EOC alone can cause an edge to ERROR when the program names all the other conditions. `conditions_which_do_not_end_the_task` checks EOC only for RECEIVE MAP.

6. **`docs/ai/graph-export/README.md` (en, zh, ja), the FDCLEAR line, leaves out SAME AREA without RECORD.** There the WRITE only may clear, and both values reach the read (DFL-433). The text reads as if it always clears.

7. **DFL-434 (REWRITE does not clear) cites HRCDRHCDIR35, which does not say so.** The page says "書き込み操作のたびに" (at each write operation) and does not name REWRITE. The graph agrees with `run`, but the expected value is our reading. Say that in the row, or record the search.

Checked, nothing wrong found

- **First return:** I checked the five points as the task log lists them, since the file has no text of the reasons. Four are done: comments in commands, facts handed on by a program check, unreached code independent of order, edges computed once. The fifth, XCTL, default actions and the new `unknown` values, is done except for findings 4 and 5.
- **Table:** compared by script with all 298 `Conditions:` lines of the PDF. No condition of the book is missing. Of the default actions that the script could read, only EOC of RECEIVE differs. Many sections state no default action in a form it could read.
- **HANDLE:** PUSH and POP, CANCEL and RESET, RESP and NOHANDLE, HANDLE AID.
- **XML PARSE:** way back with `loop`, THRU, a procedure which never returns.
- **FDCLEAR:** set before the program, WRITE FROM, SAME RECORD AREA.
- **Rows:** DFL-401 to 450 all have a program and lines in `expected.tsv`.
- **Docs:** en, zh and ja say the same, with conclusions only; format 22 is described in all three.
- I built nothing and did not run the tests of the branch.

Lines for `cases.md`

- A table of names taken from one manual: what happens to a name which no row has (older synonyms such as DSIDERR)? It must not count as "cannot happen".
- An analysis which relies on what the resolver or the options accept: try each form that `check` refuses. The graph still exports it, so it needs `unknown`.
- Code that takes every option with a value as one kind (label, file, item): try it with RESP and RESP2.
- A directive which counts from its place on: try it between the SELECT clauses, as on its page.
- 2026-12-29 07:07 pm: T0879 (ccad0fab3) has the rows DFL-385 to 403: yours from 401 on move up by three or more in the merge.
