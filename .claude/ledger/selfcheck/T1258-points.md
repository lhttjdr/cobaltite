# T1258: what the review of design and code will ask (from the study)

P1 The bytes of the file are compared, not the status: sequential, relative, indexed; WRITE, WRITE FROM item and literal, REWRITE.
P2 MF without a clause, with RECORDING MODE F, with RECORD CONTAINS; IBM and ISO 1985 with RECORD CONTAINS.
P3 REWRITE after READ: the end of the old record stays (`AA345678`).
P4 Two WRITEs with N growing (`12345678` twice).
P5 A second, longer record of the same FD; an item of the record used elsewhere; the record as fields and as an area (A2).
P6 EXTERNAL file, OPEN EXTEND.
P7 Must stay: MODE V, records of several lengths (status 44), GC, line sequential, LINAGE, WRITE with ADVANCING, NCHAR and COMP-3 in the table.
P8 RELEASE and SORT GIVING with such a record: tried and said.
P9 Together with writeWhole of T1217: a file with mixed WRITEs has the same bytes in both ways.
P10 Bytes never set (FDCLEAR, records with undefined marks, HOSTFD): what does the area give, and does a refusal of `run` stay one?
P11 Guide in en, zh, ja with the remedy tried; design/files.md has the sentence once.
P12 Control: drop the cut from the condition; which row turns red?
P13 The line sequential file of IBM and ISO 1985 keeps the short record.
