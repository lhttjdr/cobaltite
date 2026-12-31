# T1242 review points: the operand's own reference modification

Rule: a part belongs to the identifier it follows (HRLHLHCLANU045F005); one in a subscript or in an argument is not the operand's. From studies/T1242.md and selfcheck/T1242-matrix.tsv, before design and code.

P1 Each line of the matrix which is not "right today" has a row, with check, lint, run, compiled, Java and graph where the line has them, in MF, IBM and GC where the form is valid.
P2 The four forms side by side for each place: `T (I)`, `T (I) (1:2)`, `T (@)`, `T (@) (1:2)`. The last one has its own part AND one in the subscript: the outer one is found, with its length.
P3 Subscript forms: FUNCTION NUMVAL, INTEGER (NUMVAL), LENGTH, ORD of `P (1:1)`; `LENGTH OF P (1:2)`; `I + FUNCTION ...` (not IBM); two dimensions with the part in the second; a part with a subscript in it, `A (I (1):1)`.
P4 A function as the operand: `FUNCTION TRIM (A) (1:3)`, `FUNCTION TRIM (A (1:3))`, both without FUNCTION (REPOSITORY, or the dialect), and a user function: own part or not, each right.
P5 `A (1)::B (1:2)`, `G::N (1:2)`, qualified `N OF G (@)`, `ADDRESS OF P (1:2)`, `LENGTH OF T (@) (1:2)`: own_part finds what the matrix says.
P6 No true finding is lost: for each place a program that is wrong with an own part and is still told (arithmetic with `T (I) (1:2)` stays refused).
P7 The refusals gone (`alphanumeric, so it cannot be used in arithmetic`, `has to be an integer`) are gone in ADD, COMPUTE from and to, SUBTRACT GIVING, TIMES, GO TO DEPENDING ON, nested subscripts, for DISPLAY, COMP-3, COMP, COMP-5; the results are those of `T (I)`.
P8 prototypes.rs:994: `T (FUNCTION NUMVAL (Q))` and `T (@)` against a prototype, fitting (runs) and too short (told), numeric and alphanumeric; a function as the whole argument stays unknown. After the check passes, does the lowering take it, in all three ways?
P9 uses.rs says_part: a name in the subscript of a part, a name in the part itself (`A (N:1)`), an argument of a function with a part behind it. For each: is it a part of that name?
P10 given.rs: the count shorter, equal and longer than the item; the words of DAT001, DAT003 and `unknown` in the graph both ways.
P11 New certain findings: a program which passed `check` and is a problem now is named in the guide (en, zh, ja) with the message and the remedy, both tested.
P12 `first_below (.., "referenceModifier")` is found nowhere in `semantics` afterwards; each such search in graph, ir, lint and backend has its reason in the self-check. The same search for "subscript", "function" and "qualifier" is listed.
P13 texts.rs has its rows in `crates/cobaltite-semantics/tests/dataflow.rs`: TRIM (A (1:15)) gives the table, also in `cobaltite sql`; T (@) gives as many unknown characters as the item has.
P14 On the merged state of batch 302: `has_part` exists once, as a use of the new function; the rows of T1196 stay green.

## Design round 1 (design-reviewer, 2026-12-30): RETURN. Programs: ~/.cobaltite/scratch-moved/T1242/review (gen.py, gen2.py, rr.cbl, stringgrp.cbl, stop3.cbl, p-*.cbl)

Missing dimension of the matrix: **statement and phrase x kind of the element** (numeric, alphabetic, edited, group, pointer, index, COMP, COMP-3, COMP-2). It has a number, X, LN and a pointer in few statements. `gen.py` and `gen2.py` give the plain form beside the inner one for about 90 of them.

P15 (claim, when) "None that runs stops" and "Three messages are problems" are false. They run today (status 0) with `@` and are refused as with T (2) after the change: MF `STRING "abc" INTO GG (@)`, GG a group (HRLHLHPDFC07); MF, IBM, GC `MOVE N TO AL (@)` and `MOVE 12 TO AL (@)`, AL PIC A(3), `MOVE E (@) TO AA`, E edited, AA alphabetic; MF, IBM `FUNCTION UPPER-CASE (T (@))`, T a number; IBM `MOVE IDX (@) TO TX`, IDX an INDEX; GC `MOVE AA TO E (@)`. `check` goes from 0 to 1 for more: 16 forms in MF, 19 in IBM, 14 in GC (pointer, index, COMP-3 in STRING, REVERSE, TRIM, `INSPECT REPLACING ALL "a" BY X (@)`, MOVE ALL "a" TO T (@)). Each kind needs a row, and the guide and "What changes for users" say it.
P16 (valid) Valid programs refused today without a row: `PERFORM VARYING T (@)`, FROM and BY T (@); POINTER of STRING and UNSTRING; `INSPECT TALLYING T (@)`; `SET J UP BY T (@)`; `DIVIDE ... GIVING ... REMAINDER T (@)`; and with another message, "X (@) and X (1) have to be of the same length, not 1 and 3": INSPECT REPLACING ALL X (@) BY X (1), CONVERTING. cobc runs rr.cbl.
P17 (reader, control) Second missing dimension: **where the function or LENGTH OF stands: in a subscript, in the argument, or in the operand's OWN part**. `own_below` passes over `referenceModifier`, so with a prototype `W (FUNCTION NUMVAL (Q):3)`, `W (1:FUNCTION NUMVAL (Q))` for L PIC X, `X (2) (FUNCTION NUMVAL (Q):3)` run after the change; `W (FUNCTION NUMVAL (Q):2)` becomes UCA030; `W (1:LENGTH OF P)` gets "it is not known before the run whether it is at least as long". All are refused today with the words of OWP-020. No row, not on the page; the control for `referenceModifier` names OWP-052, which is `says_part` and not COMPUTED.
P18 (when) IBM: found.md says that its format of a subscript has no function (PDF pp. 102, 103). The rows for IBM call such programs valid and cite p. 104, which is about parts. Say `ours` in those rows: Cobaltite takes the function, and the row is only that the answer is that of T (FUNCTION NUMVAL (Q)).
P19 (claim) States: OWP-055 is `no-test` and says itself that today's text has another length; by the page's own rule it is `defect`, and the table of tests names a test for it. OWP-028 and 033 have java `yes`, but Java refuses, not yet: `no` (design/README.md).
P20 (claim) The decision on STRING and UNSTRING (`string_part`) has no row, and no built-in dialect reaches it: `no-parts` is ISO1985 and RM, where the grammar has no `functionWithoutKeyword`. Say that, or give a row with a rule file.

## Design round 2 (design-reviewer, 2026-12-30): PASS on 3f72cf66e. P15 to P20 answered. Binding for the code:

B1 OWP-091 says "refused with the plain form and with @". Some of its pairs are not refused by check in the plain form (MF `COMPUTE N = PT (@)` and `CALL E (@)`: a remark, status 0). Word it "the findings and refusals of the plain form, in its words", and let the test compare the status too.
B2 The table test for OWP-080 to 091 counts its pairs and names a pair which it does not find; the plain form is the expected side, so OWP-060 to 074 keep their own expected values and messages.

## Code review 1 (2026-12-30): RETURN

P21 (reader) types.rs `is_number` asks for the own function of an argument: `FUNCTION UPPER-CASE (GR::Y (FUNCTION NUMVAL (Q)))` in MF.
P22 (told) What reads a value which the changed function now gives: `Argument::size` of `X (@)` in the faults of library routines (CBL_CHECK_FILE_EXIST), check 0 to 1.
P23 (told) A function or LENGTH OF as the length of the own part of an argument stays refused with a prototype; the guide must not say that it runs.
