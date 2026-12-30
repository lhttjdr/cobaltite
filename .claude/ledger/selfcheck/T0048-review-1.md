# T0048 slice 1 design (ba3906167), review 1: RETURN; the PM cuts it
Run and compiled are right (also the departure from the study). **Java keeps today's rule and words in this slice ("not yet", rows java = no with what it says today); its new rule is T1232.** So no list which Java reads (`call_forgotten`, `read_by_looks`, looks.rs:380) changes for Java: a program that runs in Java today (retsub.cbl) goes on: a row.
For T1232, from the review:
1. RETURNING E(I) in PERFORM VARYING: `call_forgotten` tells looks.rs which loop variables become fields.
2. A parameter passed on: follow the argument by parameter number from this CALL (otherpar.cbl), what counts for a name in an item (UKC-098, passother_f.cbl) and for a length known only to the run (partn.cbl); a message true in each case.
3. `parameter_sizes[n]` with `USING A A`: the second has no record: say the value (needed for run and compiled too, where `taken` answers).
Smaller, here: condition 2: marks of READ are only in records of files because a program with a CALL carries none (`carries_marks`): write the reason. ENTRY: one row "refused for IBM before the run". A parameter that is Area::Based needs none, as refused_calls comes first.
Points P15, P16 in T0048-points.md.
