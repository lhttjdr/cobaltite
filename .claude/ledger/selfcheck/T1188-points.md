# T1188: what the review of design and code will ask (from the study)

P1 Each of the 13 forms with each fault: subscript 0 and too large, part start and length, no address (01 and an item below it), OCCURS DEPENDING ON, number; MF, IBM, GC.
P2 The counterpart of each: the statement does come to the operand and stops with the fault of `run`, before a byte of the target changes that `run` leaves.
P3 One question for all five places; no second list of what can be missing.
P4 A1: a subscript which the STRING or UNSTRING itself changes keeps its value of before (MF, IBM), and in GC that of the turn: CHK-067, 131, SHS-116 stay green.
P5 POINTER: 0, larger than the target, a value which does not fit; the POINTER keeps its value.
P6 ON OVERFLOW and NOT ON OVERFLOW are taken as in `run`.
P7 UNSTRING: DELIMITER IN and COUNT IN of a receiver which gets no piece; TALLYING; no DELIMITED BY.
P8 Functions: MF and IBM stop as before; GC as decided (D1).
P9 National items, `area_text`, unknown bytes: the refusals of today stay where they are.
P14 TALLYING IN with an item which is not there, POINTER 0 (from the check).
P15 GC: a function as delimiter, two receivers, POINTER 0: evaluated only where the statement comes to it.
P10 A program whose operands are fixed has the same Java as before.
P11 Rows named in section 4 turn `ok`, none is left `defect` without a reason; `differences.tsv` loses their lines.
P12 The three guide pages say it in en, zh, ja; the remedy `IF K > 0` is no longer needed and is not told as needed.
P13 Controls: take subscript, part, address, cut out of the question one by one; which row turns red?

## Code review, round 1 (798837589, 2026-12-30, by reading; nothing of the new code has run): RETURN. Programs in ~/.cobaltite/scratch-moved/T1188/review-code; "main" is the executable of 12-30 12:41

P16 (cause: reader) A wrong result which main does not have: the target of STRING is a parameter of the first program, which was called without it. `STRING E(K) DELIMITED BY SIZE INTO L WITH POINTER PTR`, L in LINKAGE and in USING, K = 1 (valid), PTR = 0 (t1.cbl; t5.cbl: L GLOBAL, the STRING in a contained program). run, and Java of main: "L is used, but the program was called without it", status 3 (IBM, MF, GC). New: E(K) can fail, so `takes_in_turn` is true and string_by_items writes `put(l(), ...)` only within `if (!string.overflows())`. Nothing asks for L before: strings.rs:402 asks `can_be_nowhere(&into)`, which is false for a parameter; `target_is_first` asks only if ANOTHER operand is in a parameter; `reach_of_places` gives `Cobol.reach`, which passes for a parameter that is not there (calledWith is -1). Java shows "went on", status 0: the Java of main for t1.cbl, changed by hand to what the new code writes, does so. The place needs the same question as all others, `place_can_fail(&into)`. Rows: CALLS-1727 n (parameter of the program itself) and o (GLOBAL, contained program), each with K valid.
P17 (cause: claim) Untrue because of P16: design/string-subscripts.md:42 "The target is found first, as run does also with a POINTER which is not in it" and :48 "target_is_first and the looks at parameters stay, as they are only for the first program"; the last point of the new part of the guide (en, zh, ja) "The target of STRING ... have to be there in any case"; T1188-code.tsv, line reader P3 "target_is_first ... ask about parameters only and stay". True again with P16 corrected, but :48 has to say who asks for a target that is a parameter. The matrix lacks the target as a parameter which was not given.
B1 (binding) The gap of point 4 is not told. Guide string-subscripts.md has "Not yet" only for GC, where run stops. The other way is missing: characters which are not known, in an item which is there (`STRING FUNCTION TRIM(B) ... POINTER 0`; `STRING W DELIMITED BY SIZE B DELIMITED BY ','` behind an overflow): run goes on, Java stops with "B is used, but what is in it is not known" (unk1, unk3; MF). "They go on, as with run" is not true there. One "not yet" with the message and what to do (give B a value, or ask PTR before), in en, zh, ja; a row in calls.tsv as defect with its test; a line in the design. To correct it (can_fail counts them in a program which tracks unknown bytes) is a change of the design: a task of its own, not here.
B2 (binding, small) Two functions with a fault in one phrase, `once`: run evaluates the delimiter first, then the item (interp strings.rs, `first`); `late` is filled item first. t8.cbl, MF: run names subscript 7 (the delimiter), Java subscript 0. Java of main has the same other order, both stop. In `late` the delimiter goes first; or the row says that the words may differ.

Judged by the points: P1, P2 (but for P16), P4 to P8, P10, P12, P14, P15 answered by reading; P3 not: P16 is a place with a narrower question; P9 but for B1; P11 right (SHS-113, 114: Java refuses the CALL, tried); P13 by reading, to be seen in the run.
`can_fail`: TRIM, UPPER-CASE, LOWER-CASE and REVERSE, without a number and a part, cannot end the run once their operands are found; every other function counts. The 20 statements of string_waits_for_what_can_end_the_run show with run what the test expects in GC, MF and IBM (tried).
Beyond the design: `pieces.count() > 0` is right: with a POINTER there is no piece only where run stores nothing, and without one the counter is asked for as in run. The lengths are right: text or items of characters cannot be mixed with a national target in IBM (refused, tried), so only a figurative constant is wider there.
ISO 1985 goes the way of IBM (`once`); 1720 and 1723 have its rows, as bound.
