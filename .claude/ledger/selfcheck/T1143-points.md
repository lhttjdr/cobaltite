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
