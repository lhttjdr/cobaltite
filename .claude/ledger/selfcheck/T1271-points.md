# T1271 review points (draft of the author of the design, corrected by the reviewer, 2026-12-30)

From E1 to E5 (tasks/T1187-graph-more-reads.md, Result) and P8 to P10, P22, P23, P27, P29, B1 to B4 of T1187.

P1 (E1) The rule run as a model against every row, with the expected value of the ROW and not one of the model's own (DFL-1044) and against random flows: selfcheck/T1271-logs/model.py; a run with bytes and values shows no edge which is missing. DFL-997 and 1060.
P2 (E1) The 319 flows with an edge too much of the pairs by the single change are explained and gone; with several counts the page says when one can be left.
P3 (E2) `placing` decides, `layout.moves` has to be in it; bytes which literals tell of an item in an element (DFL-1006); level 66 (DFL-1059).
P4 (E3) An address which is not known changes the count (DFL-1003, 1062).
P5 (E4) The next call of an INITIAL program (DFL-1058).
P6 (E5) SET of RM/COBOL with several groups (DFL-1057).
P7 (B1) Subscripts and reference modifiers of a receiver behind the count (DFL-1055).
P8 (B2) The exemption is of the operand, not of the statement (DFL-1056).
P9 (B3) INITIALIZE is told once for its receivers and once for the value of REPLACING.
P10 (B4) The edge too much within a statement is in Known limits and in the guide (en, zh, ja).
P11 Cost: what is kept for each count and not for each change; DFL-1031.
P12 GLOBAL and EXTERNAL: shared.rs, rows of DFL-1041 in the model too.
P13 No edge where nothing changes, and none by a count which moves neither item (DFL-998, 1029).

## Design review, round 1 (7e3b907bb, 2026-12-30): RETURN. The bit for "changed since" holds: joins, loops and PERFORM are right by it (or-ed, only growing). Programs: ~/.cobaltite/scratch-moved/T1271/review

P14 (cause: claim) DFL-1044 contradicts the rule, as DFL-997 did: the row wants `reach 3:TAIL<2`, the page says that a read of a statement without an order sees "what the statement writes", and the model expects {2, 3}. INSPECT ... REPLACING writes TAIL itself. The table of ROWS in model.py has expectations of its own: compare them with the tsv by a script. Say too whether each other statement without an order may get an edge to itself.
P15 (cause: claim) Page and model differ where no count has changed: the page counts "the bytes which the layout and literals tell", the model does so only if both items move by the same counts, else their rooms. By the page an edge is lost: Q2, `MOVE "z" TO C(2 1). DISPLAY P2`, M = 1, P2 a redefinition: run shows z, page none, model has it (today none too). The same for what a write with such known bytes ends (`Bits::ended`): C(2 1) must not end a write to the bytes which the greatest counts give it.
P16 (cause: reader) shared.rs: "a count which anything in the file changes, and one which is EXTERNAL" leaves out the way to the next call, which the table of the nodes has. Q3: a GLOBAL table in WORKING-STORAGE, the count in the LINKAGE SECTION, which no statement of the program sets: run shows [3] in the second call, by the page no edge. The whole table of nodes has to count for shared.rs, an address which is not known too. A row; DFL-1009 has own storage only.
P17 (cause: valid) A false edge where the graph is right today, and nothing tells it: Q1, `MOVE 4 TO N. MOVE "aaa" TO TAIL. MOVE 2 TO N. MOVE "bbb" TO TAIL. DISPLAY TAIL.`: today the second write alone, by the rule both. The known limit has only what was written to the TABLE. "The bits add none" is true against the ways, not against the bytes. Either one plane more, "can still be seen by its own name" (off when a sure write of the same item or of one around it comes, on again when a count of it changes, asked only for reads of that item or in it): tried in m1.py, Q1 is right then, and in 2000 random flows no edge of a run is missing; or the limit and the guide name it, with Q1 as a row.
Wording, binding for the code: MOVE to a group which has the count in it is a write and a change by ONE name: say in which order (DFL-1002).
Answered: P1 to P13 but for the points above. 994 and 1007 are 993 with another dialect, 999 has no item which moves, 1005 is 1003 with the CALL as the change, 1011 is of T1262, 1031 is measured: sound. E2 to E5: read in counts.rs, layout.rs, address.rs, again.rs and Cobol.kg, they hold. DFL-1059: an honest limit.

## Design review, round 2 (20c8fa5d8, 2026-12-30): PASS. P14 to P17 answered; 5,600 more random flows of the model (seeds 11 and 12, up to 13 nodes, u.py in the review folder): no edge of a run is missing. Binding for the code

B1 The marks "surely written whole" are intersected where ways meet, so the solver begins with ALL marks at a node which no way has reached yet, and with none at an entry of the program and at a node without a way to it. Begun with none everywhere a loop never gets them (an edge too much); without the empty entry an edge is lost. The page does not say it: one sentence, and DFL-1060 with a table write before the loop as a row.
B2 Only a write which is SURE sets a mark or takes "by its own name" away: not one which may keep (READ INTO, ACCEPT, STRING, with SIZE ERROR), not a part, not a subscript which is not known. A row with ACCEPT TAIL or ON SIZE ERROR in the place of the second MOVE of DFL-1068: both writes reach.
B3 The guide (en, zh, ja): the edge too much within one statement, for GLOBAL and EXTERNAL, and where ways meet (B4 of T1187).
B4 DFL-1031 is measured with the marks too, own storage and GLOBAL.
