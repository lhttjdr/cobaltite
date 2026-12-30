# T1125 slices 1, 2, 4 (a7cbb83c6), review 1: RETURN
Rules A and B stay for MOVE and arithmetic. **First selfcheck/T1125-matrix.tsv: every statement with more than one operand x which operand an earlier one can move (item, length, address) x dialect rule (held, in-turn) x cause of unknown bytes x run, compiled, Java.**
1. GnuCOBOL INSPECT TALLYING and UNSTRING find operands in turn (run.string-subscripts = "in-turn"): TALZ, UTAZ, UNS0: rule A turns a stop of today into a wrong result; with K = 1 run is silent today (TALW, UTAW). `first_at_turn` gets them; rows for INSPECT, UNSTRING (INTO, DELIMITER, COUNT, TALLYING), STRING in run and Java, compiled where SQL leaves unknown bytes.
2. SET ADDRESS OF with a second receiver (MF): P1, P2: a receiver that is the address of a record moves every place in that record (`can_share`, held.rs:27 needs an item on both sides).
3. "Java has both rules" is not true by 1 and 2: `defect` rows and its correction in the same slice.
4. The probe: INSPECT, UNSTRING, SET ADDRESS OF, GnuCOBOL in TURNS; for IBM the part and the count in the short record; say what cannot be tried; an operand with unknown own bytes for each statement, or say so.
5. CHK-063, 064, 065: STRING is HRLHLHPDFC07.
6. CHK-057: only its first half here; the division by zero is T1241.
P16, P17 in T1125-points.md.
