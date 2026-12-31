# T1306 review points: copies by EXEC SQL INCLUDE, -INC and ++INCLUDE in the graph

Study: `studies/T1306.md`, section 9. The dangers: an INCLUDE under the wrong program, a node in the tree which stops valid programs, two edges with one id.

P1 Is no node added to the tree for an INCLUDE (T1213 was returned for one)? The list goes beside the tree, through `ParseResults`, `ParseOutcome`, `Retained` and `cobaltite_graph::Source`; `flow_trace.rs` gives it too.
P2 The program of an INCLUDE is that of the first token of ANY kind behind it. Rows with an EMPTY member: before a second program without END PROGRAM, before a nested IDENTIFICATION DIVISION (it belongs to the outer one), before END PROGRAM of the inner and of the outer one, between two divisions. Each has the same program as with COPY.
P3 A member which has END PROGRAM and the next header, with an INCLUDE behind them, brought in by COPY ... REPLACING on one and on two lines (CMANY, CMANY2): the words of that COPY statement do not count as text behind.
P4 The same member twice in one program and in two programs of a file: one vertex, an edge for each statement, each with its own line, and the text of each with its own `copy`.
P5 Edge ids: N copied or included twice, N has COPY CV and INCLUDE HV: all ids of the file differ, and a test compares all of them. Which ids of today change, and do the incremental lists delete the old one?
P6 COPY B then INCLUDE B, INCLUDE B then COPY B, COPY CV then -INC CV: `copy` of each item is that of its own statement. COPY in an included member has both steps.
P7 COPY alone: `copy` of every vertex and edge is byte for byte that of before, also for words of REPLACING, nested REPLACING and REPLACE.
P8 `Places::of` for a statement which is not in the tree: where do `copy`, `end_line` and `end_column` of the edge come from?
P9 A missing INCLUDE (WORKING-STORAGE, below a group, LINKAGE, PROCEDURE DIVISION): `copybook:?NAME`, one vertex with a missing COPY NAME. SQLCA and SQLDA with `expand = false`, which `is_include` of `left.rs` leaves out: what is told? Behind PROGRAM-ID it is comment-entry text, and before the first header the file does not parse: named as limits.
P10 -INC and ++INCLUDE: done, missing, without the directive (`found: false`), level 1 (nothing: applied without a copybook), ++INCLUDE in a comment line. The name is without the comment behind it.
P11 Outside every program: COPY and INCLUDE before the first header, between END PROGRAM and the next header, behind the last one; the edge says so. A file which is not parsed to its end: what of the INCLUDEs behind the error (BROK)? Not the last program by guess.
P12 The form on the edge (D1): all four values in rows, FORMAT 29 with that of T1268 in one step, schema and README in en, zh, ja; the rows `copy`, `Copybook` and `COPIES` no longer say "COPY statement" alone.
P13 Built-in SQLCA, ORACA and SQLDA (db2) have `builtin: true` and the id which COPY SQLCA gives; the counts of COPIES in `docs/ai/ai-loop.md` are measured again.
P14 The tokens are searched once for all INCLUDEs of a file, not once for each: 80 INCLUDEs cost 2.5 s in the trial.
P15 Until ir and Java follow, coverage and `run --json` have another `copy` than the graph for text of an INCLUDE: does a page say they are equal (`coverage.rs`, `docs/using/json.md`)?
P16 (design review, round 1) A COPY which was not done and has no node `copyStatement`: in a block of EXEC SQL or EXEC CICS, in text which the grammar skips (`88 X COPY M.`, before FD, SPECIAL-NAMES): an edge with `found: false`, or named as a limit with where it is told?
P17 (design review, round 1) An upper layer: a unit with `unplaced_copies` which is reused from the base keeps the list; a program which the error cuts and the base has whole (`kept`) loses the edge of an inclusion which is new in it: where is that told?
P18 (code review, 2027-01-01) `expand = false` and a source which cannot be parsed to its end: what of a COPY or INCLUDE behind the error? No edge, no entry, no warning (tried), while the guide says that edges and `unplaced_copies` together have every statement.
P19 (code review, 2027-01-01) Outside every program with a book which is MISSING (GRI-050 has empty ones, which are found): between two programs and behind the last the parser makes a program `PROGRAM` of it, and the edge has no `outside`.
P20 (code review round 2) `expand = false` and an EXEC SQL without its END-EXEC: the next EXEC SQL INCLUDE stands in that block. Is it told, in the tree (`copies_left_in_block` gives COPY alone) and behind an error (`left_in_text`)? With preprocessing it is.
P21 (code review round 2) A missing book before a FUNCTION-ID or a CLASS-ID: the parser takes IDENTIFICATION DIVISION into the program which it makes. From which program is the edge, and does the guide say so?
