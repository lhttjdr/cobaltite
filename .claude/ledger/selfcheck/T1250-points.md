# T1250 review points: byte order behind an SQLDA

Rule: OpenESQL has COMP-5 behind SQLDATA and SQLIND; 8192 says the item is COMP, 4096 the indicator (cck1742952470485, BKDBDBDATAS021). Written with the study, by its author; the checker adds to them.

P1 Each cell of the matrix which is not "stays" has a row, sent and fetched, in run, compiled and Java, or the decision which leaves it out.
P2 500, 496, 492, each even and odd, with values which show the order: 1, 256, -2, the largest and the smallest. 7 and -1 alone do not prove it.
P3 8192 alone, 4096 alone, both together, 4096 on an even SQLTYPE, 8192 on 452, 484, 480 and 448: each runs or is refused, by a page or a point.
P4 The indicator by itself: COMP-5 item with COMP indicator and the reverse; a positive length of a cut text (ODBC), not only -1 and 0.
P5 Big-endian rules (`run.byte-order`, dialect IBM, the default of the tests): COMP and COMP-5 are one; the flags change nothing.
P6 Db2 and OpenESQL are told apart at one place; Db2 with the rules of IBM gives the same bytes as before.
P7 Tables in an SQLDA (flag X'0001' in SQLNAME): each element and each indicator, not only the first.
P8 DESCRIBE, then FETCH and OPEN with what it wrote, unchanged by the program: right for INTEGER, SMALLINT and BIGINT.
P9 ODBC: 492 goes as BIGINT for COMP-5 and as numeric for COMP, as the static host variables do; a function whose type tells the routine is found.
P10 The two bytes of SQLLEN of a DECIMAL stay as they are, in both orders.
P11 A COMP item with a plain 500 changes without a message: the guide names who, old and new, and the remedy, tried exactly as written; is there a place which can warn?
P12 The IR has a new field: Java reads it, compiled programs too, and no other maker of `Descriptor` is left.
P13 Each point (Db2, length at level 49) is refused where it happens, before anything is sent or fetched, at the default and at another level, and names what was searched.
P14 Tests which run with COMP items in an SQLDA stay as they are; if one is changed, the page says why.
P15 Guide, compatibility row and evidence say the same in en, zh and ja; openesql.md on USING DESCRIPTOR tells the flags.
P16 `--sql hirdb` and no `--sql`: the same point as Db2, with the remedy to name OpenESQL.
P17 The warning: never for an item which is not certain (REDEFINES, computed address), and the guide says where it cannot come.
P18 Db2 (only Db2) in the order of the machine, by the type table of IBM (r0006152 of 11.5) and dbedb2.htm: 500, 496, 492 and the indicator; the pages kept in reference/. A COMP item is right today and swapped afterwards: warning, who is affected, and a remedy WITHOUT 8192 or 4096, which Db2 does not have.
P19 (missed before) The warning where another program of the run filled the SQLDA (caller fills, called program fetches, and the reverse), and where the pointer is computed within the record of a named item (SET P UP BY): the run knows these items. Else a program changes its data without a word.
P20 (missed before) Dialect as a dimension: GC with --sql db2, openesql, hirdb and none (little-endian, tried: 117440512 for 7); rules whose `run.byte-order` is unknown or missing (GCOS, COBOL85, RM): `needs` before the order is taken.
P21 (missed before) DESCRIBE of a VARCHAR column writes 448, then FETCH: USQ143 and its remedy (the program sets 452).
