# T1351 review points (feasibility-checker, 2027-01-01)

From studies/T1350.md, "Feasibility", points 9 to 13. Programs: `~/.cobaltite/scratch-moved/T1350-feas/programs/`.

P1 `alter`: 2 P1, 2 P3, 1 P2 in run, compiled and Java; a program called again after it came back keeps the change (`alter2x`, `alter2ls`: P1 P2).
P2 `seg`: 2 P1, 1 P2. In run neither the CALL nor the return renews the segment (interp/lib.rs:827); a jump into the segment from elsewhere still does.
P3 Each way out gives the state back: `wexit`, `wgob`, `wend`, `wempty`, `wcan`, `wdecl`; EXIT METHOD in run and compiled; an abend, XCTL and RETURN of CICS (`leaves_level`, `cbl_came_back` in emit/cics.rs).
P4 Compiled: the table of `cbl_alters` exists without CICS, and CICS links still keep their own (native/levels.rs:238).
P5 Java: the segment field too; methods need nothing, as each invocation is an object.
P6 IBM: ALTER in RECURSIVE and in a method is refused before anything runs, with the page, in run, compiled, Java and check; not in a program without RECURSIVE. Is there a remedy in the message, and was it tried? THREAD?
P7 Functions of the user (`activate`) still start with GO TO as written, and the caller keeps its own.
P8 The contradiction of the pages (D2) is in `docs/evidence/`, with what was searched on the web.
