# T1242 code, review round 1: RETURN (one condition, two gaps in what is told; the rest is right by reading)

Read: the staged tree on 3f72cf66e, every changed branch, rows, guide in en, zh, ja. Nothing of the new code was executed. With the executable of main (12:41): the 74 programs of own_part_checks.txt in the plain form, and about 60 programs of my own in `~/.cobaltite/scratch-moved/T1242/review-code`.

## To correct before the run

1. `reader`, a valid program stays refused: crates/cobaltite-semantics/src/types.rs:1728, `is_number`, takes the first `function` or `functionWithoutKeyword` anywhere below the argument for the argument's own. The same question as texts.rs:459, and the only place of its kind left in semantics. Micro Focus, run and check, Y PIC X(3):
   - `FUNCTION UPPER-CASE (GR::Y (FUNCTION NUMVAL (P (1:1))))`, the same with `(FUNCTION NUMVAL (Q))`, with a function in the own part `GR::Y (2) (FUNCTION NUMVAL (Q):1)`, `GG (FUNCTION NUMVAL (Q))::Y`, TRIM, LOWER-CASE, and `REVERSE (FUNCTION MAX (GR::Y (FUNCTION NUMVAL (Q)) W))`: "is a number, but the argument of UPPER-CASE has to be of letters or other characters". `GR::Y (2)` and `GG (2)::Y` run, and GnuCOBOL runs GR::Y with each. Programs a21 to a26, e73 to e76.
   - Do: `own_below (argument, &["function", "functionWithoutKeyword"])`. A row with these forms, run in three ways; the page's table of places gets the line. Try `GG (…)::Y` by itself, as its tree is another one.
2. `told`, the guide says more than runs: docs/using/other-results.md:820 (zh and ja line 822): a CALL with a prototype or by the header, "whose argument has a function or a length in its subscript or in its own reference modification", runs. As the LENGTH of the part it is still refused unless the parameter has one byte: `W (1:FUNCTION NUMVAL (Q))`, `W (1:LENGTH OF P)` for L PIC X(3) (OWP-018, 038, 039). Say: in the subscript or as the start of the part; as its length only where the length need not be known, and what to do (`W (1:3)`). In the lead, "Each statement does with it what it does with T(2)" is not true for IBM with `T (J + FUNCTION …)`, which stays refused (OWP-008): name it.
3. `told`, a silent change of `check`, status 0 to 1: `arguments` in calls.rs now knows the size of `X (@)`, so the faults of the library routines by size are told: `CALL "CBL_CHECK_FILE_EXIST" USING Y X (@)`, X PIC X(3): "with an item for file-details which is shorter than its 16 bytes (HRCLRHCALL1I); it is refused". Main tells it for X (2) and for X (FUNCTION NUMVAL (Q)), not for @ (d51, d54, d57). The run refuses it already. No row, and not in the tables of lint.md (en, zh, ja) or of the page. Go through all faults of `libraries::executed(…).fault` that read `size`.

Common cause of 1 and 3: the search was for the word `referenceModifier`; who asks for the own FUNCTION, and who reads a value which the changed function now gives (`Argument::size`), was not listed (P12 asked for the first).

## Binding for the commit, does not hold the run

- own_part_pairs.tsv, second line of the head: "See own_part.rs": there is no such file; it is tests/types.rs.
- row-ids.md has no OWP.
- When merged into batch 302: `grep 'first_below(.*"referenceModifier"'` in semantics again, as address_size.rs and types.rs changed there.

## The questions of the brief

- `first_below (…, "referenceModifier")`: none left in semantics. graph data.rs:632 and address.rs:309, ir cics.rs:1214: the condition beside it (table, subscript) gives the same answer. ir one_storage.rs:168: tried with a record with OCCURS, MF and IBM, three subscripts: the same. The rest of ir asks the direct child; java, llvm and lint ask nowhere.
- Text searches for "(" (calls.rs, overlaps.rs, sqlca.rs) say "not known" for any parenthesis, T (2) too.
- WITHIN against the grammar: functions with and without FUNCTION, nested ones, members, brackets of MF (`index` has `argument` below it), ADDRESS OF and LENGTH OF: right.
- `says_part`: from the name upwards, ends at WITHIN: right for P9.
- Newly stopping programs OWP-070 to 074: in the guide with a remedy, the same blocks in three languages, tested in the dialects named.
- B1, B2: done. Counts of the pairs computed again from the table: 1,330 and each row as the test has it. Rows and cases agree in both files.
- Samples of the self-check: own_part_checks.txt against main with the plain form: 74 tried, all equal but OWP-052 and 053, 9 programs, which have no plain form in them and are right by the page. Line 1 of the file is true; the line of P12 is missing for "function".

After 1 to 3 the patch is free for the run; I need to see only these places.
