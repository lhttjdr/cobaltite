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
