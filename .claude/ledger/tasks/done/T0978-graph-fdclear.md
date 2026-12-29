---
id: T0978
title: Graph: WRITE clears the record area with FDCLEAR
short: 数据流：FDCLEAR 时 WRITE 清空记录
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0959-handler-paths
branch: t0959-handler-paths
depends: [T0977]
claims: [crates/cobaltite-semantics]
progress: 100
commits: [38ecfff2d]
updated: 2026-12-29 12:48
batch: 295
---

## Brief

With FDCLEAR (HRCDRHCDIR35), also when DIALECT"ENTCOBOL" sets it, WRITE clears the record area; the graph lacks that write. Then take the lines of entcobol-mf out of apps/cobaltite-cli/tests/flow/known.tsv.

## Log

- 2026-12-29 06:44 runtime-engineer: 38ecfff2d; tested at the tip of the branch, precheck ok
- 2026-12-29 06:57 runtime-engineer: point of review 2 written, uncommitted, not built: see the log of T0959
- 2026-12-29 08:59 runtime-engineer: patch for batch 294: ~/.cobaltite/patches/batch294/t0978.patch, after t0977.patch; not built. Points 3, 6 and 7 of review 2 are in it
- 2026-12-29 12:48 PM: closed, in main with 67c69f6fa, 563a19c93.

## Time

- in the line of T0959 from 06:14

## Result

WRITE with FDCLEAR writes all records of the file after it; not in SAME RECORD AREA; in SAME AREA (no word on the page) it may. DFL-431 to 437; line `fdclear` out of known.tsv.

## Notes for others

## Review 1 (RETURN)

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

## Review 2 (RETURN)

**Graph tree, 6392beb6e..205c9d0c9 (11 commits): RETURN for one wrong edge (point 1). The rest passes by reading. The merge with the library tree needs points 2 to 4.**
I ran no build and no test. I found no test counts for these 11 commits, so whether they compile, with warnings, precheck and golden, is open.

Open review points
| Task | Result |
| --- | --- |
| T1010, T0981 | passed before, nothing open |
| T1026, T1032 | the two tests asked for are there: DFL-573, DFL-574; DFL-558 now tells `member` |
| T1038 | points 3 and 4 answered: `C::T(2)` and `SELF::"N"` have their pages; `C::"N"`, `C::S(2:3)` and level 88 are refused. The guide gives the messages for a private item in en, zh, ja |
| T0914 | all three answered: RIF-048 to 050 with measured gc rows, guide with a tested example, RIF-052 |
| T0999 | points 4 and 5 answered: `cut`, `kept`, GRF-074 to 078. The base's whole program stays |
| T0959, T0977, T0978 | all seven points of review 2 are in the code and have rows, except point 1 below |

T0977 and T0978 do not change `check` for the pointers or the record areas: `is_own` in `uses.rs` leaves out pointers and the FILE SECTION. So nothing is missing in `docs/using` there.

To correct
1. **Bug, T0978: a value is lost without `unknown` after a WRITE that fails.** With FDCLEAR, `uses.rs` (the `writeStatement` branch) makes the clearing a sure write, also on the INVALID KEY path.
   - Case: `MOVE 'X' TO RB. WRITE RA INVALID KEY DISPLAY RB`. The edge from the MOVE to the DISPLAY is missing.
   - HRLHLHPDFC0E, relative and indexed files: at an invalid key the WRITE fails and the record area is not affected. HRCDRHCDIR35 says only "at each write operation".
   - `design/dataflow.md` says itself that a write that may fail ends no earlier write. Use `may_set`, at least where the WRITE can fail, and add a row.
   - `run` has the same question: `clear_after_write` in `crates/cobaltite-ir/src/files.rs` clears "also one which fails", and `record_cleared_after_write` pins it for status 48. No page I read supports that for an invalid key. Older code, needs a task (possible wrong data in Micro Focus).
2. **Merge, `crates/cobaltite-semantics/src/calls.rs`: conflict, and one place git does not mark.** Keep both sides in `effect`: `of_routine(...).unwrap_or(UNKNOWN)` and `takes: false`. The last `Does { … }` in the library's `of_routine` has no `takes`, so it will not compile. Set `takes: reads`; `false` would lose the way of an argument into the routine.
3. **Merge, format table told twice.** `docs/ai/graph-export/README.md` merges without a conflict in en, zh and ja, but then has two tables "22 | 23": the library's three rows stand before the table "21 | 22", the 20 graph rows after it. Move the three rows into the second table.
4. Other conflicts: `apps/cobaltite-cli/tests/graph.rs` (keep `cobaltite_graph::FORMAT` and both halves of the comment on format 22), `docs/evidence/README.md`, `docs/evidence/micro-focus.md`.
5. Evidence, minor: "FDCLEAR and REWRITE" says "The web was not searched". The rule asks for that before a reading of our own stands.

Format 23
- **Graph tree: yes.** `FORMAT` is 23 once, a base of 22 is refused by a test, and README, units, speed and arcadedb say 23 in all three languages, with one table of 20 rows each.
- **Library tree: agrees on the number.** LIB-071 expects "23; a base layer of 22 is refused", but its state is `no-test`. `graph.rs::old_base_format_is_refused` covers it: name it and set `ok`.
- **Correction to my PASS of T1021 (missed before):** in 6d62cb777 alone, `apps/cobaltite-cli/tests/with_data.rs:262` still expects format 22 while `FORMAT` is 23, so that test must fail there. `units.md` also still shows 22 in en, zh and ja. The graph tree has both right, and git reports no conflict there. So do not batch 6d62cb777 without the graph tree, or correct these four places first.

**Not verified:** zh and ja sentence by sentence; T0959's condition table beyond the points of review 2; whether each of the 11 commits compiles alone.
