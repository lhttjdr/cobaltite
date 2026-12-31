# T1316 review points: the chain of copies in ir, Java and the graph (slice 1)

Study: studies/T1306.md, section 9 (A8), whose points are selfcheck/T1306-points.md. Those which this slice has to answer are copied from there word for word, with their numbers (as T1290 from T0918).

P1 Is no node added to the tree for an INCLUDE (T1213 was returned for one)? The list goes beside the tree, through `ParseResults`, `ParseOutcome`, `Retained` and `cobaltite_graph::Source`; `flow_trace.rs` gives it too.
P4 The same member twice in one program and in two programs of a file: one vertex, an edge for each statement, each with its own line, and the text of each with its own `copy`.
P6 COPY B then INCLUDE B, INCLUDE B then COPY B, COPY CV then -INC CV: `copy` of each item is that of its own statement. COPY in an included member has both steps.
P7 COPY alone: `copy` of every vertex and edge is byte for byte that of before, also for words of REPLACING, nested REPLACING and REPLACE.
P15 Until ir and Java follow, coverage and `run --json` have another `copy` than the graph for text of an INCLUDE: does a page say they are equal (`coverage.rs`, `docs/using/json.md`)?
P16 (design review, round 1) A coverage file of an older version, where only a paragraph header, a WHEN or a condition came by INCLUDE and every statement stands in the program: the records differ in `procedures`, `branches` and `decisions` alone. Is it another record, or does each of these stand twice in one?
P17 (design review, round 1) The pages which tell of `copy` and of counts of an older version: docs/execution/coverage.md ("A file does not tell the format of its ids", the row on `copy`), units.md (`position` of `warnings`), the comment of coverage.rs: do they name INCLUDE, -INC and ++INCLUDE, in en, zh, ja?
P18 (code review, round 1) Which stages make a new token out of several (tokens::join: ContinuationOfLines after a closed literal, SqlComments::rest_after_quote, ReplaceTrailing, ReplaceLeading), and does that token keep its Replaced? The rule by file did not need it, the chain of the token does: COPY alone, run on the base and on the branch, in Java with a member copied twice.
