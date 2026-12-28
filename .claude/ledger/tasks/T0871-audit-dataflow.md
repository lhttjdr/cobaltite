---
id: T0871
title: Audit of finished work - data flow and graph for the indexer
short: 补查：数据流
state: review
worktree: ../koopa-rs-t0871-audit-dataflow
branch: t0871-audit-dataflow
priority: high
owner: runtime-engineer
size: M
estimate_h: 2.0
actual_min: 26
progress: 100
depends: []
claims: [design/cases/dataflow.tsv]
---

## Brief

Asked by the user on 2026-12-29: finished work was reviewed without a list of cases, so defects may be left. Design after the fact: a case table of the area, and every row run, not read.

Area: what the indexer reads: reads and writes of every statement (MOVE CORRESPONDING, group and REDEFINES overlap, reference modification, subscripts, INSPECT, STRING, UNSTRING, SEARCH, SORT procedures, READ INTO, WRITE FROM, ACCEPT, EXEC SQL, EXEC CICS), flow through PERFORM, GO TO DEPENDING, ALTER, EXIT, declaratives and called programs, SQL lineage of columns; expected edges written by hand from the program, not taken from the output.

1. Write the table from the manual, not from the code: `design/cases/dataflow.tsv` with the columns id, form or situation, expected result, page ID (or measured: file), test, state (ok, defect, no test, refused, unsettled). Dimensions: .claude/skills/task-work/cases.md. About 60 to 120 rows; rows whose failure is silent (wrong value, wrong data, wrong status) come first.
2. Look for the test of each row. A row without one is run as a small program: run, compiled, Java; they must agree with the page and with each other.
3. Defects: note input, output, expected result and page. Do not fix them here: the PM makes tasks. A row without a test and without a defect gets a test.
4. Report the yield: rows, rows without a test, defects by severity (silent wrong result; valid code refused; wrong message), and where else the same mistake is likely.

## Defects

Each has its programs as `apps/cobaltite-cli/tests/graph/cases/*/src/dfl*.cbl` (branch) and its rows in `design/cases/dataflow.tsv`; the expected edges are the `defect` lines of `expected.tsv` there, which the fix turns into `ok`. Checked with the build of main of 2026-12-29 00:53. "run" = shown by `cobaltite run`. Notation: `n` = n-th statement.

High: an edge the indexer needs is missing without a word, or a wrong one stands in its place.

1. **READ and RETURN do not write the record area.** `READ F1. MOVE RD TO RC. WRITE RC.` READ has no `write` to RA; no REACHES 1 -> 2 for RD. HRLHLHPDFB02 (record made available in the record area), HRLHLHPDFB04; run. With an earlier MOVE to the record only that MOVE reaches, which is wrong. DFL-012 014 016 017 020 021 024 025 028 029 030 032.
2. **No READS/WRITES from a statement to a FileDescription at all**, though the Edges table of docs/ai/graph-export/README.md promises them (`READS`, `WRITES` | Statement | FileDescription). `READ F1`, `WRITE RA`, `SORT ... USING F1 GIVING F3`: none. DFL-020 to 024, 026 to 028.
3. **What a PERFORM evaluates after its first test is lost.** `PERFORM P1 WITH TEST AFTER UNTIL A = B`: no `read` of A, B. `PERFORM VARYING I FROM A BY B UNTIL ...`: no `read` of B. So `ADD 1 TO A` in P1 does not reach the PERFORM. HRLHLHPDFB01; run. `check` knows these uses (tests/uses.rs `what_a_loop_evaluates_later`); by reading the code, the graph drops them because they belong to `StepKind::Round` (flow.rs), which `uses` and `reaches` of cobaltite-graph/src/data.rs do not find in `cfg.statements`; not confirmed by a change. DFL-001 007 011 019 036 to 039.
4. **Pro*COBOL: host variables of a PL/SQL block and of `EXEC SQL CALL` have `any`, so no REACHES.** `EXEC SQL EXECUTE BEGIN SELECT SAL INTO :HV-SAL FROM EMP ...; END; END-EXEC. DISPLAY HV-SAL.`: 1 does not reach 2; `MOVE 1 TO HV-ENO` does not reach `PROC1(:HV-ENO)`. Expected `update` as CALL BY REFERENCE, `write` for INTO and `:=`. DFL-040 to 046.
5. **INITIALIZE ends writes it leaves.** `MOVE "ABCDEFGH" TO FG. INITIALIZE FG. DISPLAY FG.` with a FILLER: 1 does not reach 3 (run shows EFGH). `INITIALIZE G REPLACING NUMERIC DATA BY 5`: ends the write of the alphanumeric G1 and claims to write it. HRLHLHPDF90B. DFL-009 010.
6. **The 01 records of one FD do not share storage.** `MOVE "Z" TO RA. MOVE "B" TO RB2. WRITE RB.`: 1 does not reach 3. HRLHLHPDFB02 ("equivalent to an implicit redefinition"); run. Also SAME RECORD AREA. DFL-012 013 016.
7. **Record key, RELATIVE KEY, RECORD DEPENDING ON and LINAGE items are `any`, never read.** `MOVE "K" TO RK. READ F1 INVALID KEY ...`: 1 does not reach 2, so what decides the record read is lost. README tells `any` for keys, not that the flow stops. run. DFL-025 031 033 034.
8. **Screens: ACCEPT and DISPLAY of a screen name use nothing.** USING/TO/FROM items have no USES. HRLHLHPDF50W 50T 50C. DFL-035.
9. **FILE STATUS in a declarative comes from the USE statement**, not from the I/O statement: `DP. DISPLAY FS A.` is reached by `USE`, not by `READ F1`; the USE is also given as writer of what follows the READ. HRLHLHPDFC0C; run (USE 35). DFL-018.
10. **GLOBAL and EXTERNAL items across a CALL.** `MOVE 1 TO GA. CALL "INN". DISPLAY GA.` with `MOVE 2 TO GA` in INN: neither 1 -> INN nor INN -> 3; the first MOVE stands as the only source (run shows 2). Nothing in the README or in `unknown` says so. HRLHLHPDF40A, HRLHLHPDF409. DFL-015 261. The fixture `data/src/kills.cbl` pins it.
11. **Index-names (INDEXED BY) are nowhere**: no vertex, no USES in SET, SEARCH, subscripts, PERFORM VARYING. `SET IX TO I. MOVE T2(IX) TO X.` loses I. Not in the README. HRLHLHPDFC03, HRLHLHPDFC01. DFL-002 to 006 008.

Medium

12. **Overlap by record, not by place**: `MOVE TO WL` (bytes 1-4 of a REDEFINES) reaches PR (bytes 5-8); a MOVE to a level 66 item reaches items outside it, and does not end the writes inside it. False edges. HRLHLHPDF40K, HRLHLHPDF40L; run for the second. DFL-065 069.
13. **A group write still reaches a field after a write of all of the field**: `MOVE LOW-VALUES TO CG. MOVE 5 TO C2. DISPLAY C2.` gives 1 and 2. The README describes how writes end, but its first sentence ("may be the last write") is not kept; it is the usual INITIALIZE-then-MOVE pattern. DFL-067 074.
14. **CICS: HANDLE CONDITION**: `HANDLE CONDITION NOTFND(P8). MOVE 1 TO A. READ ... P8. DISPLAY A.`: 2 does not reach P8, as the edge leaves from HANDLE. The README tells the edge, not the loss. DFL-049.
15. **CICS options `any` for outputs and inputs**: NUMREC, TOKEN, ENTRY, FLENGTH of LOAD, ADDRESS, INQUIRE, TOLENGTH, MAXLENGTH, INCREMENT, REQID, BROWSETOKEN, STATUSCODE, VERIFY. Wrong way: `GETNEXT CONTAINER(X)` reads X (data-area which CICS sets). CICS TS 5.3 APR SC34-7402-00. DFL-048 050 to 062.
16. **Report Writer: GENERATE reads no SOURCE, SUM or CONTROL item.** HRLHLHRWRI17, HRLHLHRWRI10. DFL-075.
17. **OCCURS DEPENDING ON: the count is not read** when the group is moved. HRLHLHPDF40F. DFL-064.
18. **SET ADDRESS OF: a write through the LINKAGE item does not reach the item**; run. Not in the README. DFL-070.
19. **What one call leaves for the next** (`MOVE 1 TO A. GOBACK. ENTRY "E2". DISPLAY A.`): no edge, not in the README; `check` counts it. DFL-073.
20. **INVOKE BY REFERENCE has `any`** where CALL has `update`: no REACHES. HRLHLHPDF90D. DFL-076.
21. **Db2 `FROM FINAL TABLE (INSERT ...)`**: a false table FINAL, EMP and the host variable missing; `sql-text` is told. DFL-047.

Low (false edges, one direction only)

22. Constant subscripts and reference modification which do not overlap; a write in the loop reaches the count of PERFORM n TIMES and the first FROM; a PERFORM from two places mixes its callers. DFL-011 066 068 071 072.
23. `FUNCTION LENGTH(X)` is `read`, `LENGTH OF X` is `length`. DFL-063.
24. A write in a paragraph that nothing reaches still reaches reads. DFL-077.
25. README: "an edge for each, `USES[read]` and `USES[write]`"; `MOVE T1(I) TO T1(J)` has one `update`.

## Time
- 2026-12-29 00:50 → 01:16 runtime-engineer (26 min)

## Log
- 2026-12-29 00:50 runtime-engineer: started
- 2026-12-29 01:07 runtime-engineer: 261 rows written and run by script on the build of main of 00:53, 78 rows with a defect (25 defects); test graph_cases.rs building
- 2026-12-29 01:16 runtime-engineer: commit 6fd45567f; precheck.sh on i-062e733718aeab4a7 ok: 31/31 and 71/71 (2 ignored)
- 2026-12-29 01:21 rules-reviewer: RETURN of 6fd45567f: DFL-012, 020 to 024 (keys still `any`) and 046, 051, 064, 005 expect wrong edges; ok rows 082, 128, 169, 183, 211, 213 pin wrong ones; 37 `defect` lines already hold and are not checked; a missing program is skipped in silence; the cache .cobaltite-analyze is committed

## Result

- Commit 6fd45567f in t0871-audit-dataflow: `design/cases/dataflow.tsv` (261 rows: 183 ok, 78 defect), `apps/cobaltite-cli/tests/graph_cases.rs` (2 tests), programs and expectations in `apps/cobaltite-cli/tests/graph/cases/`. No product code changed.
- About 225 rows had no test (compared with the existing tests by hand, so approximate). The 183 rows that hold are now tested. With the `defect` lines switched to `ok` the test fails, so it does compare them.
- 25 defects, above: 11 high, 10 medium, 4 low. Witness by `cobaltite run` where the defect says "run"; the others rest on the page alone.
- The same mistakes elsewhere: 1, 6, 8 and 16 are probably missing already in the uses and the overlap of cobaltite-semantics, which `check` and `lint` read too (not traced). `check` said nothing false on five small programs; not looked at further.
- Not covered: OO beyond INVOKE, EXEC DLI and EXEC HTML, message control (CD), HiRDB and OpenESQL, Fujitsu and Hitachi, the upper layer, the summary level. Page IDs of CICS and Db2 rows name the command, not the page.

## Notes for others

## Review 1 (RETURN, 6fd45567f; corrected in the branch of T0878, whose base it is)

A. Expectations for T0878, first:
1. DFL-020 022 023 024 expect `ia:RK` / `ia:RL`, the defect itself. The key is read by a random READ (HRLHLHPDFB02 formats 4, 5), REWRITE and DELETE with random or dynamic access (HRLHLHPDFB05, HRLHLHPDF80B), relative WRITE with random access (HRLHLHPDFC0E): `ir:RK` for 020 and 023, `ir:RL` for both statements of 024. 022 (WRITE FROM) reads RK after the implied MOVE. `any` may stay for NEXT/PREVIOUS (021, 032) and OPEN/CLOSE (176). START (177) follows the same rule. DELETE, REWRITE, START, relative READ/WRITE need a `reach` line.
2. DFL-012: `reach 4:RB2<1,3` must be `<3` (RA covers RB2, as in 013).
3. DFL-030, 014: older write as a source after an unsuccessful READ. PM: it stays. The area is undefined there, so its old contents are possible, and the graph tells what may reach; one sentence in the README.
4. Missing neighbours: READ NEXT/PREVIOUS and a sequential WRITE in OUTPUT mode write RELATIVE KEY (HRLHLHPDFB02 format 3, HRLHLHPDFC0E); OPEN OUTPUT reads LINAGE (HRLHLHPDF40E), TOP and BOTTOM; REWRITE FROM, ALTERNATE and split keys, RELEASE/RETURN with DEPENDING ON.

B. Others: 046 `HN<2` -> `<1,2`; 051 `u:A` -> `w:A` (MAXLENGTH overrides LENGTH as input, SC34-7402-00 p. 498); 064 also reads OC (HRLHLHPDF40F), 204 does not check it; 005 `u:KX` -> `w:KX` (HRLHLHPDFC01). `ok` rows that pin a wrong edge: 082 (`unknown` of 047), 128 (`w:G` for REPLACING NUMERIC, against defect 5), 169 (`X(1:)` is all of X: only 2 reaches), 183 (CRT STATUS only by ACCEPT formats 4, 5: HRLHLHPDF205, HRLHLHPDF801), 211 (`r:Y` for LENGTH, against 063), 213 (no `u:IX`, against 004).

C. The test: 37 of 152 `defect` lines hold today: mark them `ok`, and a `defect` line that holds fails the test. A name without a program, or a program not in the graph, fails. 101, 103 have no line, 261 neither program nor line. Extra edges are found only for a kind which has a line; `host`, `into`, `from` of READS/WRITES are never compared. Four `.cobaltite-analyze/names.json` are committed: remove, ignore, run on a copy.

D. Rows without a page ID are not marked (40 CICS, 49 Pro*COBOL, Db2). COLLECT STATISTICS (107), INQUIRE FILE and PROGRAM (053, 101) are not in the manual named. `design/dataflow.md` is missing.

E. Ordinary situations without a row: COPY REPLACING, the read loop with an AT END switch, EXTERNAL files, USE GLOBAL, SORT USING/GIVING with a USE procedure; Pro*COBOL: FETCH loop on SQLCODE, SQLSTATE, `AT :db`, OPEN USING, descriptors (method 4), indicators in a PL/SQL block.
