---
id: T0867
title: Data flow - the RETURNING item of a Micro Focus CALL with the standard convention is also read by the called program; PASSES edge for it
short: 数据流：CALL RETURNING
state: ready-to-merge
worktree: ../koopa-rs-t0652-graph-small
branch: t0652-graph-small
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
actual_min: 84
progress: 100
depends: [T0658]
claims: [cobaltite-semantics uses.rs, graph export of CALL, docs/ai/graph-export]
commits: [826dd910d, ae51ff614, 2a690a77c, 91e05e1c5]
updated: 2026-12-29 02:01
---

## Brief

Found by T0658. docs/dialects/compatibility/execution.md says that a called program with RETURNING in its header finds the old value of the caller's item (HRLHLHDPF602), but the use of the item in the caller is only `write` with convention 0. So an earlier store can be called unused and the graph lacks the read.

Case table first (skill task-work): conventions 0, 1024 and others; item within and larger than the system area; the called program known (its header with and without RETURNING, does it read before it writes) or unknown; prototype, DEFAULTCALLS; CALL literal and by name; GIVING and RETURNING; other dialects, which must not change; graph, lint, dataflow.

Decide with the table whether PASSES needs an edge from the RETURNING item of the CALL to that of the header: an indexer follows a value into the called program by PASSES, so without an edge this path is missing.

## Cases

Pages: HRLHLHDPF602 = "the storage for the returning item is allocated in the activating source unit"; HRLHLHPDF804 = without RETURNING in the header the item gets the system area; HHMXCHMIXL19 = 1024, first parameter. "passed" = by reference, as an argument of USING: `USES` `update`, earlier writes reach the CALL, what the called program does decides in lint and dataflow.

| # | Input (Micro Focus unless it says otherwise) | Expected | Page |
| --- | --- | --- | --- |
| 1 | CALL 'SUB' RETURNING R, convention 0, SUB not in the project | passed; no "never used" for an earlier MOVE; dataflow both ways, unsure | HRLHLHDPF602, 804 |
| 2 | the same with GIVING | as 1 | HRLHLHPDF804 |
| 3 | convention 1024 (DEFAULTCALLS, mnemonic name, prototype, header) | as 1 | HHMXCHMIXL19 |
| 4 | other conventions | refused by run; the text is read as 0 | HHMXCHMIXL19 |
| 5 | SUB known, header RETURNING L, reads L first | earlier MOVE is used; without one "R is used by SUB, but never given a value" | HRLHLHDPF602 |
| 6 | SUB known, header RETURNING L, only writes L | earlier MOVE is "never used"; dataflow `<` | HRLHLHDPF602 |
| 7 | SUB known, header RETURNING L, does nothing with L | R keeps its value: DISPLAY R after it has none | HRLHLHDPF602 |
| 8 | SUB known, no RETURNING in the header | only written: earlier MOVE "never used", dataflow `<`; no PASSES | HRLHLHPDF804 |
| 9 | header GIVING L (format 3) | as RETURNING L, not a parameter of USING | HRLHLHDPF602 |
| 10 | CALL item (name known by its values, or not) | as by literal; not known: as 1 | - |
| 11 | USING A RETURNING R | A keeps place 1 and its results; R apart | HRLHLHPDF804 |
| 12 | R larger than the system area | run refuses a nonnumeric one (UCA022) or not, by the header; graph and lint as 1 | HRLHLHDPF602 |
| 13 | R qualified, subscripted, reference-modified | R passed, the subscript only read | - |
| 14 | RETURNING ADDRESS OF P | unchanged (`any`) | HRLHLHPDF804 |
| 15 | SUB passes L on, CALL 'SUB2' RETURNING L | what SUB2 does decides | HRLHLHDPF602 |
| 16 | PASSES, SUB with RETURNING L | edge R -> L and back, `order` 0, `passing` `returning` | HRLHLHDPF602 |
| 17 | IBM, GnuCOBOL | nothing changes: `write`, no PASSES edge | - |
| 18 | prototype IS EXTERNAL alone in the source | tells the description only, not what SUB does: as 1 | HRLHLHPDF601 |
| 19 | INVOKE ... RETURNING | same rule, but not a CALL: not in this task, reported | HRLHLHDPF602 |
| 20 | RM/COBOL (dialect of its own) GIVING, by reference too | not in this task (other dialects do not change), reported | RM LRM 12, pp. 190-191 |
| 22 | GnuCOBOL with CALL-CONVENTION 1024 (list of T0658) | stays `write` | - |
| 23 | SUB passes its own RETURNING item L on by a CALL (list of T0658) | as 15; the caller's MOVE is no "never used" if SUB2 is not known | HRLHLHDPF602 |
| 24 | CALL 'S' RETURNING R, then CALL R (list of T0658) | the programs R can name are not known: "is passed to a program, which may change it" | HRLHLHDPF602 |
| 25 | export FORMAT | rises to 21: `passing` `returning` is a new value | rule in units.md |
| 26 | (review 1) convention 1024, RETURNING in only one of CALL and header; conventions which differ | not known: no "never used", dataflow both ways and unsure, no PASSES; the arguments of USING too, as no page tells which parameters the program gets, and they are not compared with the parameters | HHMXCHMIXL19, HRLHLHPDF804 (UCA018, UCA019) |
| 27 | (review 2) L written on some paths, or one field of a group L | the earlier MOVE reaches a DISPLAY after the CALL; "never used" only if nothing reads R at all (the remark is about the item, not one MOVE) | HRLHLHDPF602 |
| 28 | (review 3) L not touched, DISPLAY R after the CALL | the MOVE before the CALL is used | HRLHLHDPF602 |
| 29 | (review 4) row 8 in the graph | USES is `update` for every Micro Focus CALL, as the unit does not know SUB; "only written" is in dataflow and lint | - |
| 30 | (review 5) CALL 'SUB' USING R RETURNING R | PASSES to M (order 1) and to L (order 0); a read through M alone makes the MOVE used | HRLHLHDPF602 |
| 31 | (review 6) L by REDEFINES, a field of its group, L(1:2) | as L | HRLHLHDPF602 |
| 32 | (review 7) ENTRY in a SUB whose header has RETURNING, or ENTRY with RETURNING (run refuses that) | not known | no page |
| 33 | (review 7) two programs of one name | dataflow both ways, unsure; PASSES only to the one with RETURNING | - |
| 21 | run, compile, Java | do not read uses: does not apply | - |

Decision on PASSES: yes, an edge. Without it a value which the called program puts into L does not come back to R in the graph.

### Reviewer's look at the table, 2026-12-29 00:38

1. Rows 3/8, convention 1024 with RETURNING on one side only: SUB known without RETURNING in its header: the item is the first parameter (HHMXCHMIXL19), run refuses it (UCA018). `$SET DEFAULTCALLS"1024"`, MOVE 1 TO R, CALL 'SUB' RETURNING R, DISPLAY R, header USING P: unsure: no "never used", no PASSES. The draft says "never used" (effect() has writes: true for every convention).
2. Row 6 holds only if L is written on every path and wholly: `IF X = 1 MOVE 2 TO L`; a group L of which SUB sets one field: R may keep its value (HRLHLHDPF602).
3. Row 7, other half: SUB does not touch L: the MOVE before the CALL is used by the DISPLAY after it.
4. Row 8 against the legend: USES `update` for every MF CALL (the unit does not know SUB), `<` only in dataflow and lint. Say so.
5. The same item twice: CALL 'SUB' USING R RETURNING R, header USING M RETURNING L: two PASSES; a read through M alone makes the MOVE used.
6. L under another name in SUB: REDEFINES, a field of the group, L(1:2).
7. ENTRY 'E2' in a SUB whose header has RETURNING (no page checked); two programs of one name, one with RETURNING: PASSES only to that one, dataflow both ways.

## Time
- 2026-12-29 00:30 → 01:27 grammar-engineer (57 min)
- 2026-12-29 01:34 → 02:01 grammar-engineer (27 min)

## Log
- 2026-12-29 00:31 grammar-engineer: case table stands; code: the item becomes an argument of its own for the linker (Call::returned, Entry::returned), which replaces Use::returned of T0658.

- 2026-12-29 01:26 grammar-engineer: the reviewer's 7 points taken in (rows 26-33). Point 1 found one more wrong remark: "SUB uses its parameter P, which is not given" with 1024 and RETURNING on one side; arguments are not compared there now. precheck found a dialect question in the code, already in 6fc4f17eb (T0658): now Settings::passes_returning.
- 2026-12-29 01:32 rules-reviewer: first review of 826dd910d, ae51ff614, 2a690a77c (by reading; programs only run with the older binary of 00:20): RETURN. New false DAT002 for CALL 'SUB' USING A RETURNING A, header USING Q RETURNING P, MOVE 2 TO Q. ADD 1 TO P (run gives 0003); DAT001 lost for an item after RETURNING which nothing reads, no row; 1024 with RETURNING ADDRESS OF still compared (calls.rs `agrees`); no test for ENTRY with RETURNING, nor for a refused convention with SUB known; RIF-027 has no program or test; no design/<area>.md. dialect_questions: corrected by ae51ff614.

- 2026-12-29 01:56 grammar-engineer: review 1 taken in, 91e05e1c5 (merge of main 6688c0d7d), by point:
  1. `Call::shared` has the places with one storage; `Does::is_needed` is false if another of them is given a value. All three programs, both dialect families, groups, passing on: RIF-028 to 030. Seen to fail on the old code. RIF-039: `DISPLAY P. MOVE 2 TO Q.` for USING A A has no remark any more, as the order in SUB is not looked at (a true remark lost, by decision; design page).
  2. DAT001 as decided (`Pending::if_set`): RIF-031 to 033. Not told if SUB needs the old value (ADD): then DAT002, as before.
  3. `Call::has_returning`: RIF-034. 4. ENTRY with RETURNING RIF-035, refused convention with SUB known RIF-004.
  5. RIF-027: test `defect_item_after_returning_of_invoke_hrlhlhdpf602`, fails when INVOKE is corrected.
  6. design/returning-item-flow.md.
  7. The return edge from an item to itself has `<` in its id; a CALL to two ENTRYs of one program gave the same edge twice, now once: RIF-037, 038; docs in en, zh, ja.
  8. `Entry::returns_unknown`: RIF-036.

## Result

- Design and cases: design/cases/returning-item-flow.tsv (39 rows, one of them the defect of INVOKE), design/returning-item-flow.md. The item is an argument of its own for the linker: Call::returned, Entry::returned, ArgumentId (call, RETURNED); it replaces Use::returned of T0658. `agrees` in calls.rs: where the conventions or RETURNING do not fit, nothing is concluded.
- FORMAT is 21: `passing` `returning` is a new value; T0658 alone would have stayed at 20.
- 6fc4f17eb and 826dd910d fail dialect_questions on their own; ae51ff614 corrects it. The tip is green.
- Tests in the pool: precheck of ae51ff614 with tests ok (405 passed, 0 failed, 2 ignored), and a second run in semantics, lint, backend, lsp and cli, partly the same tests: 173 passed, 0 failed; precheck --no-tests of the tip 2a690a77c ok. Not run: golden, NIST, the whole workspace.

- Tip 6688c0d7d: precheck with tests ok (410 passed, 0 failed, 2 ignored); lint, lsp, backend and the lint and calls tests of the cli: 160 passed, 0 failed. Not run: golden, NIST, the whole workspace.

## Notes for others
- By reading, not run, on main too: `Done.reads` is `reads || needs`, and an ADD is no read, so for SUB `IF V = 1 MOVE 2 TO P. ADD 1 TO P.` the data flow may lack the way from the argument into SUB (calls.rs `passed`).
- INVOKE ... RETURNING follows the same rule (HRLHLHDPF602) but is still only a write (RIF-027, uses.rs `invokeStatement`): a wrong result in Micro Focus, needs a task.
- RM/COBOL (a dialect of its own): GIVING is passed by reference too (LRM 12, pp. 190-191); still a write.
- tools/dev/pool-run.sh ended with 127 (line 50: "src-t0652-graph-small: command not found") after a precheck which was ok; the run before ended with 0. Perhaps it was edited during the run.

## Review 1 (RETURN, 2a690a77c)

Programs: ~/.cobaltite/patches/batch291/t0867-review (alias1, alias2, lost, addr).

1. New false DAT002 on a right program (uses.rs:1037-1046, `needs` in `effect` 1112-1124): `CALL 'SUB' USING A RETURNING A. DISPLAY A.`, SUB `USING Q RETURNING P. MOVE 2 TO Q. ADD 1 TO P.` P is judged alone, though Q is the same storage. `USING A A` takes the same path and is false already on main; so is `MOVE 2 TO P. DISPLAY Q.` Correct all three: parameters with the same item are one storage.
2. DAT001 lost for `CALL 'SUB' RETURNING A. STOP RUN.` PM: it stays when SUB is known and only writes the item; no remark when SUB is unknown or reads it. Rows and tests for the three.
3. DEFAULTCALLS"1024", `CALL 'SUB' RETURNING ADDRESS OF LK`, header `USING Q`: "SUB uses its parameter Q, which is not given" is false (calls.rs:1587, 780).
4. No test: `ENTRY 'E2' RETURNING P`; a refused convention with SUB known (RIF-004 claims it).
5. RIF-027 is `defect` with test `-`: needs its program, and a test that fails when it holds.
6. `design/<area>.md` is missing.
7. Two PASSES edges with one id: a recursive SUB with `CALL 'SUB' RETURNING L` (cobaltite-graph calls.rs:80-88); USING has it already. Correct both, or tell why the index is not harmed.
8. Doubt: called program of another dialect with RETURNING in its header: `Entry::returned` is None and counts as "no RETURNING"; take it as not known.
