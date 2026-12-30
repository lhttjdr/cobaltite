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
