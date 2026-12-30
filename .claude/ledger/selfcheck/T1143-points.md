# T1143 slice 1 review points: numbers of every binary and packed USAGE in user functions (Micro Focus)

Rule: a number of any binary or packed USAGE is a result and a parameter. From studies/T1143.md, section 4, before design and code. Decision 1 there (BINARY-LONG against COMP-5) comes first.

P1 One answer to "is it a number": lines 581, 1189 and 1236 of `user_functions.rs` ask the PICTURE, which BINARY-LONG has not. With a parameter BINARY-LONG: `F (10)`, `F (X + 1)`, `F (FUNCTION LENGTH (A))` run, `F ("AB")` and `F (SPACES)` are refused as for PIC 9.
P2 A result BINARY-LONG or COMP-5: DISPLAY, MOVE to PIC X and to a group, `= "0006"`, `NUMERIC`, `(1:2)` are refused in the words of 065, 304, 305, 306 and 282, not computed and not shown.
P3 Table over USAGE x {parameter, result} x {signed, unsigned, decimals}: COMP, COMP-3, COMP-5, COMP-X (PIC 9 and PIC X), BINARY-CHAR, SHORT, LONG, DOUBLE with UNSIGNED, COMP-6 if the dialect has it. Each is a row or refused by name; COMP-1, COMP-2, INDEX, POINTER stay refused.
P4 Values at the edge: negative, the greatest of the bytes, more than the PICTURE (NOTRUNC, COMP-5), 18 digits, decimals `S9(5)V99`. In COMPUTE, IF, MOVE to an edited item, ADD ... GIVING. Run and compiled show the same.
P5 Same description or not: BINARY-LONG and BINARY-LONG UNSIGNED; COMP and COMP-5; with IBMCOMP; BINARY-LONG and S9(9) COMP-5 by decision 1. The message shows a description for an item without PICTURE, and its remedy `(X + 0)` was run as it is written.
P6 A function which changes its BINARY-LONG parameter changes the item of the program; a literal is not changed; the next activation gets the new value.
P7 UCA081 for each kind: refused at the look; with `unguaranteed` zero, not spaces, in run and compiled. A COMP-3 result of which no byte was set gives this point and not "not numeric".
P8 Directives which change the bytes: COMP"UNPACKED", COMP-5"1", TRUNC; `platform` for the order of the bytes. Function and program under different directives.
P9 Gate rows MUF-281 and 282 lose exactly these forms; the guide (en, zh, ja: "Parameters and results", "A result is a number in DISPLAY or PIC X") and MUF-134 say what holds now.
P10 The vendor's `factorial` stays refused for recursion alone (084, 091); the same function written with a loop, BINARY-LONG on both sides, runs at VC 2.3 U2 and 12.0.
P11 `PIC X(2) COMP-X` and `PIC X(2) COMP-5` as parameter and result: numbers though the PICTURE is alphanumeric (line 577 lets them pass). `F (X + 1)`, `F ("AB")`, DISPLAY of the result as for PIC 9.
P12 `BINARY-LONG SIGNED` as argument for `BINARY-LONG`, and the reverse: the same description, runs. UNSIGNED: refused.
P13 Slice 2: `MOVE F (X)` of a group result to S9(7) COMP-3, PIC 9(6), XX/XX, PIC X and a group gives the bytes, as the same MOVE from a group item; a PIC X result still converts. The hidden item has no item to ask (`move_to`, `is_plain_group`).
P14 Slice 2: a result with OCCURS DEPENDING ON of which only the occurrences there are were filled: refused at the MOVE (UCA081), told in the guide with a remedy which was run. A level 88 in the group: refused by name.
- P15 `cobaltite uses` does not list BINARY-LONG items in ADD CORRESPONDING (is_number, semantics/src/uses.rs:1129; trial corr.cbl in scratch-moved/feas-1143): the same question "is this item a number"; one answer, corrected here with slice 1.
P16 (review 1) Each caller of is_plain_group with a PIC X result, before and after: DBCS comparison, DBSPACE"MIXED" (`IF F (X) = SPACES`, result X"8140"), ZEROLENGTHFALSE, MOVE. What stops or changes is told in design and guide, each with a row.
P17 (review 1) A group result passed to a CALL in F (slice 1b with 1d): behind INITIALIZE with a FILLER, and behind MOVE SPACES. A row each.
P18 (review 1) The pairs of ADD CORRESPONDING in `uses` and the graph have a row, not only run, compiled and Java.
- P19 (review of the code, could have been named before) CORRESPONDING with PIC X(n) COMP-5 and COMP-X in each dialect which has the usage: does the lowering take the item as a number too? GnuCOBOL: cobc adds the pair.
- P20 (review 2 of the code) A remedy which gives another description: has it the same bytes? PIC X(n) COMP-5 is not PIC 9(n) COMP-5 with the same n.
