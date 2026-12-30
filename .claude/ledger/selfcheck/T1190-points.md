# T1190 review points: JUSTIFIED in the entry of a host variable

From studies/T1190.md and selfcheck/T1190-matrix.tsv, by the author of the study, before the check of the study; its checker completes them. REPLACE is done (USR013): no change there.

P1 The border is the release: refused with 8.0.5, 8.1.5 to 8.1.7, 9.0, 9.2, 10.1, 10.2, 11.1, 11.2; accepted with 12.1 and without a version. Rows at 11.2 and 12.1, and at 1.8 by decision 2.
P2 The page of each side is cited: PCB-00214 (Database Error Messages, by edition) and the release notes of 12.1, bug 9266470. The row and the message do not say "no page".
P3 The clause is found as JUSTIFIED, JUSTIFIED RIGHT, JUST and JUST RIGHT, and not in a comment, a name or a literal.
P4 `:A`, `:G.A`, `:G` with such an item in INTO and in VALUES, an element of a host table, an indicator, a block of PL/SQL, USING of a dynamic statement, CONNECT: each refused or told why not.
P5 Not refused: a JUSTIFIED item which no SQL uses, one in a group of which SQL uses another item, OpenESQL, Db2 and HiRDB, FD and LINKAGE items not in SQL.
P6 The refusal is seen by run, compiled, Java, check and lint, before anything runs; the same words, each item once.
P7 The remedy (an item without the clause and MOVE) is tried as the message says it, in the oldest and the newest release.
P8 With REPLACE or COPY which writes JUSTIFIED into the entry: one message, by USR013 or the refusal of COPY, not two which contradict.
P9 PHV-137 and tests/oracle/hostjust stay: from 12.1 on the text is at the left; "inferred" is said of the place of the text only.
P10 If PCB-00216 and 00218 come in: examples of the guides looked at first, as for INDEXED (docs/evidence/sql.md); no program of the vendor's samples stops.
P11 told: sqlca.md 196 and 219 in en, zh, ja, evidence/sql.md (English only), the Pro*COBOL version table with the border at 12.1.
P12 (check) An item in :G which redefines another is not substituted and not refused; an implicit VARCHAR (VARCHAR=YES) is one value; 1.8 stays accepted, with its source.

## Review of the design, round 1 (2026-12-30, design-reviewer): RETURN. Log: selfcheck/T1190-logs/review1.log

R1 (refusal; P7) The remedy stops for NULL, an empty text and no row: `A-SQL-ARR(1:0)` or `(1:8224) is not within its 5 characters`. In a FETCH loop a NULL after "AB" moves the old AB. Test SQLCODE, the indicator and LEN > 0 before the MOVE.
R2 (refusal; P4) The message gives the MOVE of a receiver for items which are sent (VALUES, WHERE, USING, CONNECT, PREPARE, IN) too. Say what to do for a sender, for an element of a table and for an item of :G, each tried.
R3 (claim; P12) PHV-429: the VARCHAR of level 49 with JUST at its text does not run today with VARCHAR=YES: `not supported: A`; without JUST it runs. check says nothing.
R4 (claim) Matrix, lines with "+": "taken" for all six ways, but the log has only run or check with MF. WHERE, USING, CALL, VARYING, level 49 and REPLACE or COPY are not in it; the block did not parse; the table ended with status 3.
R5 (when) 10.1 and 11.1 have no row, and the message would cite a book of theirs which does not have PCB-00214. Name the book for each release; rows also for 8.1.6, 8.1.7 and 9.0.
R6 (reader) Graph: the matrix has today's "whole" where the row says refused; page and PHV-420 do not say what the graph gives.
R7 (claim) A type with JUST (PHV-426) is accepted on the page of PCB-00214, which does not tell it: "ours", or a point.
R8 (told) docs/using/other-results.md, table of Pro*COBOL programs which stop, is not in the guide text (en, zh, ja).
R9 (question) `EXEC SQL VAR A IS ...` alone, with A JUST: is that a use? No row. Also a GLOBAL item used in a nested program.
