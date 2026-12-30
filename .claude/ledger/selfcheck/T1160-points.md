# T1160 review points: SET ... TO ENTRY of a routine of the run-time system tells what it is

Rule: a pointer set TO ENTRY of a routine which Cobaltite executes only for a CALL of its name tells that, not that a program is missing. Part 1 of the task (Java and the namesake) is done: PGA-119. From studies/T1160.md, before design and code; the PM decides D1 (end at the SET, or at the CALL) first.

P1 One list and one text: `routines` and `no_address` of `services.rs` serve both statements, with the name of the statement as a parameter; Java gets it from the same source. Is ADDRESS OF PROGRAM still word for word as in PGA-034?
P2 One routine of each family: MFU_ASSERT_FAIL, CBLTDLI, SQLADR, an OpenTP1 one, MQCONN. As a literal and in an item, in run, compiled and Java.
P3 Who comes first: a program or an ENTRY of that name; an answer in `[[calls]]` (LIB-051); a routine of the library (LIB-049); an open program with CASE (UCA082). Each as today, with a row.
P4 Not touched: a missing user program gets the error procedure and is not NULL (CALLS-250, 193, 382). The words "there was no program" stay for it alone.
P5 Valid programs: the pointer is set and never called, compared with NULL, compared with another pointer, then `CALL "MQCONN"` by name. By D1 they run or stop; if they stop, the report says so and the guide tells the remedy, tried.
P6 Small letters, spaces behind the name, Z"MQCONN", a level 78, CHARSET"EBCDIC". The same answer as for ADDRESS OF PROGRAM.
P7 With `[mq]`, `[ims]` or `[opentp1]` in the description of the input, and for Pro*COBOL: the CALL by name works there, the pointer does not. The message is true in both cases.
P8 ON EXCEPTION at the CALL of the pointer: not executed, as today, and the reason is in the row (HRLHLHPDFC03).
P9 IBM and GnuCOBOL: unchanged, a row or a named test; nothing of them is claimed from a page of Micro Focus.
P10 The guide ("SET TO ENTRY of a missing program" in program-names.md, line 249 beside it) in en, zh and ja, with the message quoted and tested; `check --for` tells it or the text says that it does not.
