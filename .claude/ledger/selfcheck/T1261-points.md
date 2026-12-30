# T1261 review points: the number of bytes of a group with RM/COBOL and DIALECT"RM"

By feasibility-checker, before design and code. Pages: RM/COBOL LRM 12, p. 141 (the same words in 7.5, 8.0 and 9); HRLHLHDRMF01U909 (ED 2.3 to 11.0); against it HRLHLHPDF40Q from 4.0 on.

P1 `01 G BINARY (4). 05 A PIC 9(2). 05 B PIC 9(2) BINARY.`: A has 4 bytes, B 2 with `--dialect RM`; B has 4 with MF and no directive. Is the length of G (6) in run, compiled, Java, layout and graph?
P2 A group in the group with a USAGE and no n (`05 H BINARY`): its items without USAGE have the configured bytes; a group in it without USAGE (`05 H.`) passes the 4 bytes on.
P3 An item with its own n keeps it, in both rules; COMP-4 and COMP-5 as BINARY; OCCURS, and a REDEFINES behind the group.
P4 COMP-1 of RM/COBOL is made `COMP-4(2)` in `build.rs`: does `05 B PIC 9(9) BINARY` in a group with COMP-1 still get two bytes from it?
P5 Who tells the rule: one key of the rule files, set by RM and by the list of DIALECT"RM"; what does `IBMCOMP` behind DIALECT"RM" do to it, what a DIALECT"MF" behind it, what a user's rule file without the key?
P6 A program with DIALECT"RM" does not run (`Settings::why_not_run`): is the MF half tested where it can be seen (check, layout, graph) and with a rule file in run and Java, as the other storage of DIALECT"RM"?
P7 releases: DIALECT"RM" at 2.3 takes BINARY (n), COMP-4 (n), COMP-5 (n); at 2.2 the form is refused by the grammar, as before.
P8 `docs/using/other-results.md` names RM/COBOL (files with such records) and says that with DIALECT"RM" only what reads the program changes; en, zh, ja.
P9 (design review 1) UBY-010 with MF and the key alone: B PIC 9(2) BINARY has 1 byte there (the table of MF), so LENGTH OF G is 8, not 9; 9 is the rule file with the storage of DIALECT"RM". Each expected length names the table of bytes it rests on.
P10 (design review 1) The bytes of the group against the digits of the item with its own USAGE: `01 G BINARY (1). 05 N PIC 9(4) BINARY` and `01 G COMP-1. 05 B PIC 9(9) BINARY` are refused today (UDT046) and run then: a row and a sentence of the guide.
P11 (design review 1) An old file: read with BINARY (4) at the item, written with the new description: a row with both programs; the guide says these steps.
P12 (design review 2, binding for the code, no new round) (a) UBY-014, the old file read with the new description: 1 0 512, then 6608 11 0, then 9/018 (r-wrong of round1.log); the test expects all of it. (b) Guide, first RM row: COMP-1 goes to the second row (refused before, runs now): with up to 4 digits N had 2 bytes and has 2, with more it was refused. (c) Step 1 of the conversion: "the binary items (and groups) which have a USAGE and no number". (d) UBY-016: MOVE of the group with RM, the CALL with the rule file, which Java can run: two rows or the column java says it.
