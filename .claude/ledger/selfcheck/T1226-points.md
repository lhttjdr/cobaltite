# T1226 review points: a group move by INTO or FROM keeps JUSTIFIED

Study: `studies/T1226.md`; table `T1226-matrix.tsv`. Pages: LR 6.5 pp. 203, 418; HRLHLHPDFA02; X3.23-1985 VI-105, IV-17.

P1 Every caller of `as_group`: got_record and record_of. The sender does not become right-justified by it.
P2 Records: group, X, 9(4), 9(3)V9, COMP-3, two descriptions: the bytes stay as they are, only the side changes; no conversion and no new refusal.
P3 Items: X longer and shorter than the record, A, in a table, in a group. An item with reference modification stays left. Numbers and edited items stay as today (FILES-303 to 325).
P4 Statements: READ sequential, relative, indexed; RETURN; NOIOCONV with READ INTO and WRITE FROM; REWRITE, RELEASE and RETURN with NOIOCONV convert as before.
P5 A short record: 2 of 4 bytes give `······12`, with DEPENDING ON and with two descriptions, IBM, ISO:1985, MF, HOSTFD; no undefined byte is taken.
P6 Line sequential files of MF with RECORD VARYING are no group move and stay right.
P7 GnuCOBOL does not change (measured).
P8 run, compiled, Java for each of these.
P9 FILES-326, 329, 332: new expected result, and the page which carries it, not only READ.
P10 Told: docs/using/read-into.md:16 and the example, en, zh, ja: who had the left side, old and new, remedy tried; `Changed-results:`.
P11 A national or DBCS JUSTIFIED item: INTO gives what the MOVE of a group gives today; the open question is a line, not decided in passing.
P12 Java, a short record into a JUSTIFIED item: `······12`, not `····12··` as main gives without RECORD VARYING (chk/j1.cbl); a row with 2 of 4 bytes in Java, IBM and HOSTFD.

Code review, round 1 of 5a4c471be (by reading; the readers tried on main with stand-ins): pass. Binding for the commit, words only, with the unit test:

P13 (told) RETURN INTO a JUSTIFIED item of a short record changes too: `12      ` before, `    12  ` now, neither is right. The table of read-into.md limits its line of 2 of 4 characters to READ, and "Not yet" does not give the old value. Add the old value there, en, zh, ja.
P14 (claim) crates/cobaltite-ir/src/lib.rs:599, `File::length_read`: "Only if the rest of the area is not cleared or undefined" is not true any more: plain Micro Focus has it with RECORD VARYING, where the rest is cleared. The same in design/files.md:72, whose list has only IBM, HOSTFD and ISO:1985.
P15 (told) design/files.md:174, "Affected", has no NOIOCONV without the clause with a short record (`12      ` before, `    12  ` now, FILES-1330): it was binding for the design table and the guide; only the guide has it.
