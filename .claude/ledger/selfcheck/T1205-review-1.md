# T1205 design (5a3ed2a81), review 1: RETURN; decisions of the PM in bold
1. UDT078 must also cover the mainframe directives without DIALECT ($SET VSC2, OSVS, DOSVS, COBOL370): v1.cbl would run and show `123-`, though the KB names VSC2. **They count; a row each.**
2. `unguaranteed` of UDT078 shows `005-` against its only source ("the sign is no longer displayed"; KB of 2013, so before 2.2 and 3.0). **The form of DISPSIGN"COMPAT".** Correct "not known in which releases" and MDN-045, 046.
3. The note on assumed rules: a row for run, compiled, Java, also with DISPSIGN"ROCKET". **`java` prints it at the translation, as `compile` does, in this task (for every assumed rule, COMP-5 too).**
4. MDN-040: Java needs TRUNC, then the result is `-005`; NOTRUNC `-0005`: split the row, directives in it.
5. Rows: signed COMP-6 with COMP-6"2"; NUMERIC SIGN IS LEADING in SPECIAL-NAMES; COMP-3 with a sign and SIGN LEADING with 1, 18, 38 digits; RETURN-CODE and the other registers in the tables.
6. The refusal of COMP-X with a sign: the remedy (leave out the S) in its words.
7. The first `reader` line: interp/functions.rs:102, native/calls.rs:220, 295, java/functions.rs:229, java/rules.rs:51, java/places.rs:81, ir/functions.rs:1109: nothing changes there, say so.
COMP-X without a point: right; say that more than one byte follows from the rule of COMP-5, itself assumed.
