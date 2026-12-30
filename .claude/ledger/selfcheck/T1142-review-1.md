# T1142 slice 1b (062280cef) and T1143 slices 1c, 1d (375c9fda9), review 1: RETURN; decisions of the PM in bold
**First selfcheck/T1142-matrix.tsv and T1143-matrix.tsv (T1142: kind of operand, registers included, x what the called program can reach x activation x order x way; T1143: usage or group x result or parameter x statement or reader x dialect x way).**
T1142
1. Rule 4 covers every register that can be an operand (LINAGE-COUNTER, JSON-CODE run today and change): rows.
2. Rule 2: **the level 01 of the argument counts as reached only if F passes its parameter on (`gives_away` of F); rule 3 leaves out the argument of this same reference.** QTY * PRICE (ITEM) goes on: a row.
3. RETURN-CODE of the referring unit after CBL_CLOSE_FILE with a bad handle (UCA053), never looked at, then F with a CALL: **runs as today: the comparison is asked only when RETURN-CODE is looked at later in the unit;** say what is compared, a row.
T1143
1. `is_plain_group` is also asked at conditions.rs:1536 (DBSPACE"MIXED"): `IF F (X) = SPACES` shows EQ today and would stop: decide by HRCDRHCDIR2J, keep it running if the page allows; go through EVERY caller of is_plain_group.
2. A group result passed to a CALL behind INITIALIZE R or MOVE SPACES TO R with a FILLER: a row and a word in the guide; **it should run: MUF-391 is in, and INITIALIZE or MOVE to the group makes its FILLER known where the page gives it a value (MOVE does; INITIALIZE leaves FILLER: then the CALL stops with the way out).**
3. CORRESPONDING in uses and graph: a row.
4. docs/using/functions.md:78 "(X + 0)" is for a number; log of the cobc result; BINARY-LONG in CORRESPONDING with IBM and RM: page or row. HRLHLHDBCS0ZU902 was not found for VC 2.3 U2 and 12.0: the row says so.
SHS-069 and design line 216 of shared-storage change with the code; T1127 is merged first.
P16 to P18 in both points files.
