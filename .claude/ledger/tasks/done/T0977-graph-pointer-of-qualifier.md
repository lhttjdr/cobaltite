---
id: T0977
title: Graph and check: the pointer before :: (P1::F1) counts as read
short: 数据流：P1::F1 的指针没算作读取
state: merged
priority: high
size: S
estimate_h: 2
owner: runtime-engineer
worktree: ../koopa-rs-t0959-handler-paths
branch: t0959-handler-paths
depends: [T0959]
claims: [crates/cobaltite-semantics/src/uses.rs]
progress: 100
commits: [1449e1964]
updated: 2026-12-29 12:48
batch: 295
---

## Brief

visit in crates/cobaltite-semantics/src/uses.rs skips qualifiers, so the pointer before :: is never counted as read, in any statement; check uses it too (never used, never given a value). Then take the line of giving-dereferenced-mf out of apps/cobaltite-cli/tests/flow/known.tsv.

## Log

- 2026-12-29 06:44 runtime-engineer: 1449e1964; tested at the tip of the branch, precheck ok
- 2026-12-29 06:57 runtime-engineer: point of review 2 written, uncommitted, not built: see the log of T0959
- 2026-12-29 08:59 runtime-engineer: patch for batch 294: ~/.cobaltite/patches/batch294/t0977.patch, after t0959.patch; not built. Point 2 of review 2 is in it
- 2026-12-29 12:48 PM: closed, in main with 83a335189.

## Time

- in the line of T0959 from 06:14

## Result

The pointer is read in each form (`::`, AT, DATA, AS), also where its storage is written; N in DATA(1:N) is read, the TYPEDEF of AS is no longer written. DFL-427 to 430; line `dereferences` out of known.tsv. check does not judge pointers, so its findings do not change by it.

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
