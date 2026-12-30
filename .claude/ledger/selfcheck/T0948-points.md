# T0948 review points, slice 1: INTO of a file with one description sends that description

Rule: with one record description INTO follows MOVE by the kind of that record; the length read shortens only a sender which is characters. From studies/T0948.md, before design and code. Pages: Enterprise COBOL 6.5 LR pp. 438, 444; 4.2 LR pp. 423, 431.

P1 Kinds of the record: 9V9, S9V9 COMP-3, COMP, edited, signed DISPLAY, COMP-1 where the dialect has it. Into a number, an edited item, X, X JUSTIFIED and a group. FILES-321 and 322 become `ok`.
P2 Characters stay as they are: PIC X, a group, a national record (the inner `match` on `has_national`), a group with ODO at the end (C1.cbl: 00000012). A short record is still cut to what was read.
P3 A record in the file which is shorter than its one numeric description: nothing is converted from bytes which READ left undefined. The run tells it as it does for DISPLAY of the record, in run, compiled and Java.
P4 Micro Focus with HOSTFD goes through the same arm (A1: 123.00, A2: error 163). The result is that of NOHOSTFD. Rows for both; UFI041 stays for what it is for.
P5 RECORD VARYING stays a group move (FILES-303, 304, 313, 314, 324, 326), and it is the word of the clause: `RECORD CONTAINS VARYING-L CHARACTERS` with a constant is no VARYING. Both places, :527 and :1803, take it from the tree.
P6 READ with NEXT, KEY, AT END, INVALID KEY; relative, indexed, sequential, RECORDING MODE F and V, line sequential. INTO still does nothing after an unsuccessful READ.
P7 Every reader of `length_read`, also `java/src/unknown.rs:52, 184` and `shared.rs:409`: does the pair of storages, or what is known, change when INTO sends the description? check, lint and graph: say what was searched.
P8 Told: design/files.md:116 (the limit goes, that on several descriptions is written there instead), docs/using/other-results.md with old and new number, who is affected and a tested example, en, zh and ja. GnuCOBOL (FILES-309 to 312) and ISO unchanged. `Changed-results:` lines.
P9 (feasibility) Short record with ONE description: `tracks` has no marks there. F2, F4, F7, K1 of feas-1230/a: refused before anything is converted, the same words in run, compiled and Java; COMP does not become 892739616.
P10 (feasibility) The arm for an area longer than the description (files.rs:1794): RECORD CONTAINS 10 with `9(3)V9`, IBM, ISO:1985, MF with and without HOSTFD (G1, G2, G7).
P11 (review, missed before) The whole Table 51 for INTO, also alphabetic -> number and number -> alphabetic: today refused for MOVE only by semantics/types.rs (IBM, MF), so INTO runs. One table for MOVE and INTO, in run, compiled, Java and check.
P12 (review, missed before) A short record of a value into a receiver which is no number (group, X): 9(4) and Z,ZZ9.99 with 2 bytes give `56      ` today in run and Java, IBM.
P13 (review, missed before) RETURN INTO: SORT USING a file with a record shorter than the one numeric description of the SD (p. 444: undefined).
P14 (review, missed before) UFI041 for the sender of INTO in Java: after READ only `into_checks` of the receiver is written.
P15 (review 2; for IBM missed before) RECORD CONTAINS 10, record 9(4) or edited, into X and into a group: IBM is cut to the description (p. 439: 0123); MF with and without HOSTFD and ISO:1985 give one result, item or area, and a row says which.
P16 (code review 1, missed before) Every branch of `move_to` with a sender from INTO: SIGNDISCARD, BINARY-LONG, DBCS with a cut, RETURN-CODE without a platform (its own `Fail`, also in Java), national-edited receiver. HOSTFD gives what NOHOSTFD and the written MOVE give.
P17 (code review 1, missed before) `check` of RM, FUJITSU and HITACHI for INTO: page, row and guide, or not asked there.
P18 (code review 2; point 1 is new with the correction) A record of characters or a group, short or with OCCURS DEPENDING ON, into EVERY kind of receiver (DBCS, national, a part of one): only a value may stop for its length, and the greatest size of a table is not its length.
