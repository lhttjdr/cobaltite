# T1317: review points (feasibility-checker, 2026-12-31; study section 9)

P1 `VARYING TO @` alone (records of 2 and 4, @ = 4 and 10): does it run with the literal AND the constant, in MF, IBM, ISO 1985 and GnuCOBOL (X01, X02)? A change of the constant alone stops programs which run today.
P2 `record_bounds` or its like: are FROM and TO told by the tokens of the tree, with the tokens without text between them? `CONTAINS 2 TO KK` in IBM and ISO must stay of different lengths (X10), not become fixed.
P3 `VARYING TO 10` with a longest record of 4: do `describe_file` and `longest_by_clause` give the same length (area, header 10), also for SD, for a report (`reports.rs:777`) and USE FOR DEBUGGING (`debugging.rs:213`)?
P4 `$SET CONSTANT LK"4"` is alphanumeric and refused, `LK(4)` is 4 (HRCDRHCDIR24): is there a row for each? The study's A34 has it wrong.
P5 Constants which are integers by other ways: `H"04"`, `2 + 2`, `a + 2`, `VALUE LENGTH OF w`, `+4`, 0, GLOBAL of the program around: a row or the reason for none?
P6 Refused: LENGTH OF in the clause, a data item, `-4`, `"4"`, `4.0`, `X"04"`, `VALUE NEXT`: before anything runs, in run, compiled, Java and `check`, with the words of HRLHLHCLANU014F005, and once, not once for each reader of the clause? VALUE NEXT keeps the message of its own point (UDT047)?
P7 The remedy in the message of LENGTH OF (a level 78 with VALUE LENGTH OF, before the FD) is tried exactly as written; does the order of the entries allow it (DAT-551)?
P8 IBM and ISO 1985 change too (X07: headers today, fixed then; X11: `2 * 2` stops with IBM). Does the design say so, with rows and in the guide, and not "Micro Focus and GnuCOBOL"?
P9 Do the rows compare the BYTES of the file and not only what READ INTO shows? FILES-1090 and 1091 were green with the fault.
P10 `VARYING FROM 2 TO KK DEPENDING ON N` with N = 3: status 00 and the record written (A28), in GnuCOBOL as cobc.
P11 Is FILES-1090 out of `KNOWN` (`interp/tests/mf_plain_write.rs`) and the last point of `design/files.md` on it gone, on a tree with T1298?
P12 Guide (en, zh, ja): a file written before has headers and gives 36 records without an error status (A6). Is the conversion a program that is run by a test, and does it read the old file with the clause it was written with?
P13 Relative, indexed, RECMODE "V", "OSVS", "RMCOBOL" and EXTERNAL with the constant in one program and the literal in the other (A3, A4, A80): the same as with the literal?
