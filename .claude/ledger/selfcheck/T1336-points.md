# T1336 review points (short last record of a fixed file in Java, GC and ISO:1985)

P1 A record of text fields alone (`w1`: A XX, B XXX, C XXX) is a class without `text()`: is the method made for it, also where only one field is used (`w3`) and for a table (`w5`)?
P2 A record which only INTO reads has no field and no `over` (`w4`, `w6`): `ijkDEFGH`, and X"00" where the first READ is short. Which code keeps the area there?
P3 `REWRITE R FROM x` (and `WRITE R FROM x`, CLOSE, OPEN INPUT) between two READ INTO: the rest is that of x (`y1`: `ijkTUVWX`). Does the kept area follow it?
P4 The program changes the record between two READs, by MOVE to a field, to the group, or in a nested program with GLOBAL (`w2`, `w9`, `y2`): the rest is the changed one, not the last record read.
P5 No program which is translated today is refused now: a record with FILLER, unused parts, pointer, national or REDEFINES. Which log shows it, given that `text_method` can fail with "a group with this item is used as a whole"?
P6 IBM and Micro Focus: is the Java source for the same program unchanged byte for byte, and does the runtime touch nothing before `hasOnlyWhole`? Micro Focus `9`, X"12", area unchanged; IBM 04 and spaces.
P7 A READ which finds the end, or waits for a lock (`read()` sets `area = before`), must leave no old area for the next READ.
P8 Status: ISO:1985 04, GC 00, with and without FILE STATUS, with AT END and in a declarative; the READ after it is 10.
P9 REWRITE of the short record: 44 in run, compiled and Java (`wa`); the last line of `wa` is not taken from cobc.
P10 READ REVERSED of such a file: Java must still do what UFI066 decides, now that the stop is gone.
P11 Told: `onlyWhole` in `java/tests/gnucobol.rs:247` and the comment at `CobolFile.java:534`; is the word "ends" gone everywhere, and does no sentence claim that ISO defines the rest (VII-47, rule 13: undefined)?
P12 SORT USING of the short file stays `EF` and spaces (`sr/SG`); files with several lengths keep their `over` as it is.
P13 Two records of one file, one of text named only by FROM (it goes past the program), the other a number or JUSTIFIED and so with a field: REWRITE A FROM X, then a short READ: does the kept area have X?
