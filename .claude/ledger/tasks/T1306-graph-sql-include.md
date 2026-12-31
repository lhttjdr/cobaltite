---
id: T1306
title: Graph: EXEC SQL INCLUDE makes no Copybook node and no COPIES edge
short: 流程图缺少 EXEC SQL INCLUDE 引入的 copybook
state: merge-queue
updated: 2027-01-01 06:16
priority: high
size: M
estimate_h: 6
owner: runtime-engineer
worktree: /home/demo/Workspaces/koopa-rs-t1306
branch: t1306
batch: 311
depends: [T1213, T1178, T1316]
claims: []
progress: 100
sprint: 2027-01-01
---

## Brief

Found 2026-12-31 beside the review of T1213, tried on the main binary of 12-30 (/home/demo/tmp/incl: src/P.cbl with EXEC SQL INCLUDE HVARS and COPY CVARS): graph.ndjson has a Copybook node and a COPIES edge for CVARS and none for HVARS, and says nothing of it; the DataItem HV has its file but no property copy, CV has one. find copybooks, find copies and the manifest (incremental) have both. The user's indexer reads the graph, and Pro*COBOL code uses INCLUDE everywhere. Also to settle: -INC and ++INCLUDE; an INCLUDE which was not found (found: false, as for COPY); SQLCA and SQLDA; nested INCLUDE and COPY; the line and column of the statement; schema and docs/ai/graph-export (en, zh, ja), changed ids in the incremental lists.

## Log

- 2027-01-01 08:25 runtime-engineer: return of the unit test answered, tests only: 4b57c47f28 in t1306 (GRI-014 new, GRI-057 with a REPLACE behind the INCLUDE); each turns red without its rule (controls.log); precheck ok. Not in delivery 311 if that joined 324b211dc0.

- 2026-12-31 19:32 pm: design passed (0be8ea259c, slice 2). Code waits for T1316, T1213 (307) and T1178 in main; level 1 of -INC and ++INCLUDE must not come in through the new list (GRI-043); left_as_words keeps the exemptions of SQLCA, SQLDA and COPY RESOURCE.


Decisions of the PM on section 8 of studies/T1306.md (2026-12-31 18:00):
- D1 (b): the edge tells the form (COPY, INCLUDE, -INC, ++INCLUDE), as Pro*COBOL reads their texts differently; one change of the format together with that of T1268 if that raises it too.
- D2 (a): a missing INCLUDE as a missing COPY, one vertex for one missing name.
- D3 (b): found: false for the one without a directive, nothing where the directive says to ignore it.
- D4 (a): an inclusion before a program belongs to the program behind it, one behind the last to the last; the edge says that it stands outside.
- D5 (a): the double id in slice 1. D6 (b): slice 4 (find copybooks, find copies) is a task of its own. D7 (b): a task of its own when A8 holds.
- Code starts on a tree with T1213 (delivery 307).

- 2026-12-31 17:56 task-investigator: study in studies/T1306.md (pages, programs tried in four runs of the pool, readers, neighbours, 9 assumptions, 4 slices, 7 decisions). Size is M, not S: about 6 h against 3. INCLUDE done leaves no node in the tree; -INC and ++INCLUDE leave one which the graph does not read. Beside the brief: wrong `copy` after a COPY of the same book, two COPIES edges with one id, COPY outside a program not told.
- 2026-12-31 17:56 task-investigator: one trial (places in messages of run, ir and Java) not run: the pool machine i-0cf5d474bea9efec0 has 5 GB free. Own folder there removed.
- 2026-12-31 18:13 feasibility-checker: study passed (section 9). A5 proved without a node in the tree; A8 proved and worse: Java refuses a member which is included twice. Cut: `copy` from the token first, then vertex and edge; D7 as a task of its own. Review points: selfcheck/T1306-points.md. Trial code taken out of the worktree, nothing committed.

- 2026-12-31 19:01 internal-designer: main merged. Design in two commits: 5eaca8d4a3 slice 1 (design/copied-text.md, CPT, is T1316 and the graph's `copy`), fd36a476ee slice 2 (design/graph-inclusions.md, GRI). Rule tried as a throwaway change in the pool, taken out; log selfcheck/T1306-logs/rule-against-rows.log.
- Settled: behind a parse error no edge, `unplaced_copies` in the manifest. BASIS needs no rule of its own, the BASIS statement gives no edge. ArcadeDB 26.12.1 imports a double id, then the unique index of schema.sql fails. delete.jsonl never names a COPIES edge.
- Against the study: a missing INCLUDE of a literal has no node includeStatement, so its words are asked. Appending to a coverage file of an older version would double statements: step 5 of slice 1.
- Found beside it: two EXEC SQL INCLUDE on one line, the second is not done and the file is not parsed (SAMEL). Java refuses a statement which REPLACE writes twice (CPT-020).
- 2026-12-31 19:28 internal-designer: return of 19:08 answered, 0be8ea259c. Statements which were not done come from the stages which parsed them, so each Missing has an edge or an entry (40 of 40 warnings over the test sources in four settings). Table of every place where a unit is made, reused, cut; levels and --program in rows and matrix (GRI-033 to 039, 064 to 068).
- 2027-01-01 01:32 runtime-engineer: t1316 af9ee2c4d6, t1178 through its join in delivery 309 (a7a6a3fab5, which has the conflicts resolved) and t1268-2 c05509b1f9 merged. Code, tests (tests/graph_inclusions.rs), guide in three languages, design and table written, uncommitted in the worktree; suites run in the pool. FORMAT 30, as 29 goes with 309.
- 2027-01-01 01:32 runtime-engineer: found while coding, two rows added to the design for the review: GRI-013 (a COPY which REPLACE writes twice gave two edges with one id, today too) and GRI-027 (last characters of the file).

## Time

- 2027-01-01 08:01 → 2027-01-01 08:25 runtime-engineer (tests, return of the unit test; mostly waiting for the pool)

- 2026-12-31 17:47 → 17:57 task-investigator (10 min)
- 2026-12-31 18:02 → 2026-12-31 18:13 feasibility-checker (from the first trial file; 11 min)

- 2026-12-31 18:13 → 2026-12-31 19:01 internal-designer
- 2026-12-31 19:08 → 2026-12-31 19:28 internal-designer (with T1316)
- 2027-01-01 01:07 → 2027-01-01 02:25 runtime-engineer (78 min)
- 2027-01-01 02:50 → 2027-01-01 03:24 runtime-engineer (return 1; 34 min)
- 2027-01-01 03:30 → 2027-01-01 04:56 runtime-engineer (return 2; 86 min, about half of it waiting for the pool)
- 2027-01-01 05:53 → 2027-01-01 06:45 runtime-engineer (return of the design, 52 min)

## Result

Study: studies/T1306.md. Trials: /home/demo/.cobaltite/scratch-moved/T1306/trials/.
Design: 5eaca8d4a3, fd36a476ee on t1306. Generators of the trials: ~/.cobaltite/scratch-moved/T1306/design.

Code: 3caf491590 on t1306, tip 3e66278abe (with T1268's 13aa61c26d, which corrects the threshold of ids_of_coverage_are_those_of_the_graph). FORMAT 30.
- Rows GRI-001 to 082 in tests/graph_inclusions.rs and graph.rs, GRI-083 no test (measured: 54 ms for 80 INCLUDEs). ArcadeDB 26.12.1 imported GRI-082.
- New in the design, for the reviewer: GRI-013 (a COPY which REPLACE writes twice is one edge; it had one id twice), GRI-027 (last characters of the file), GRI-044, GRI-069 (a new program in one which is kept has no `program`), VALUE COPY M.. in GRI-036.
- Logs: selfcheck/T1306-logs (precheck.log has the first run, red in one threshold test, then the reruns; tests.log; arcadedb.log; time.log).

Affected: programs run as before. The graph needs a new base layer; docs/ai/graph-export/README.md, "Format 30", says old, new and what to do. check with expand = false or without --preprocess has the one warning "was not read" also for a COPY or INCLUDE in a clause of an entry (SELECT … COPY M, 01 X PIC X EXEC SQL INCLUDE M); status as before (docs/using/copybooks.md).

Return 1 answered: e5737f8ccc. Behind an error and without a tree the statements are found by their words with expand = false (GRI-055, 056); a missing book outside every program is outside: true and goes to the next or last program (GRI-052, 053); level 1 as written (GRI-045); REPLACE left as words told in the guide (GRI-046); 6.6 s taken out of the design.
Found: where an INCLUDE is missing between two programs behind a COPY, the parser nests the next program, whose id is then program:PROGRAM/PB, as before; told in the guide, not changed.

Return 2 answered: a560513617, 17a3740c1. One search in the text (written_in) finds every COPY, INCLUDE and REPLACE; each find has an edge or an entry; the one warning counts them, also behind an error, and REPLACE before an FD (this replaces the note on REPLACE below). Rows GRI-033, 046 changed, 047, 048, 054, 057, 058 new. Design steps 2, 4, 6. Time for 48,000 items: search 0.16 s, places 0.19 s of 25 s on a loaded machine.
Affected beside return 1: check and lint without preprocessing give the warning "was not read" also for a source which cannot be parsed, for a COPY in a comment-entry of IBM and for a REPLACE before an FD; status as before.

Return of the design (P22 to P24) answered: 221aeb056f joins batch310 (e2476ef2b1), 027254a17b the rule, dbd8baa441 golden, f6e4047ff1 the DOSVS sentence of the guide, 324b211dc0 P25 and P26 (tip). COPY in a comment-entry is text by the page of the dialect: Micro Focus but with OSVS or DOSVS, IBM, ILE, GnuCOBOL (measured), ISO 1985, Fujitsu (B1WD-3442-06, PDF p. 445), RM/COBOL (12, p. 53), NonStop (p. 525), and without a dialect; done for ACUCOBOL-GT, Hitachi and ISO from 2002. CPR-092, 093, GRI-039, 047, 049, 058, CPL-038. Golden and NIST at full size: one file changes, SM103A, which has COPY behind SECURITY; its corrected row was changed.
Affected: run and check of programs with AUTHOR. COPY X. in these dialects but Micro Focus without OSVS and DOSVS, and Micro Focus with DOSVS, which now does the COPY; docs/using/copybooks.md, "A COPY in a comment-entry", and other-results.md.

## Notes for others
- For T1323 (design/copy-replace.md, "In a comment-entry"): the page of Hitachi which it cites for REPLACE, 3021-3-602-50 PDF p. 807, says so only with -Compati85,IDParag. Not changed here.
- 2027-01-01 01:07 pm: T1316 and T1178 have passed: code given out, for delivery 310.
