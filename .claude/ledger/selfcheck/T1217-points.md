# T1217 review points: bytes of a file with mixed WRITEs (Micro Focus)

Study: `studies/T1217.md`; table `T1217-matrix.tsv`. The danger: a file which is right today changes, or two of run, compiled and Java differ.

P1 The page of the new value: HRLHLHPDFC0E says "list device", system-reference-2-54 "no additional control characters". Is the comment at `MF-run.toml:357` corrected, not only the value?
P2 Every order of the table by bytes, in run, compiled and Java: plain first, in the middle, last; BEFORE and AFTER with 0, 1, 2, an item, PAGE, a mnemonic-name; WRITE FROM.
P3 PRINTER with and without a name, PRINTER-1, LINE ADVANCING FILE and SEQUENTIAL"ADVANCING" keep every byte: there the plain WRITE is AFTER 1. The published printer file (`tcp.cbl`) stays equal.
P4 LINAGE keeps every byte, and LINAGE-COUNTER adds one.
P5 LINE SEQUENTIAL and SEQUENTIAL"LINE" keep every byte; UFI042 is asked as before.
P6 Other dialects: IBM, ISO 1985, RM and GC do not change; DIALECT"ENTCOBOL" of MF: which rule, with its page.
P7 The WRITE with the phrase is never reached: the file has only its records.
P8 The LF at CLOSE: after a last AFTER as today; after AFTER and then a plain record; after BEFORE and plain. Each is a row, and it is said that no page tells it. CLOSE and OPEN EXTEND, then a plain WRITE.
P9 EXTERNAL: one program; two programs, plain in the first or in the second; UFI052 retired and its code not used again; Java runs what run does and does not refuse with other words. A program which ran with `UFI052=unguaranteed` does not stop, and the setting of a retired code is told.
P10 GLOBAL: the contained program has the phrase, the outer one not, and the other way.
P11 Records of two lengths, RECORDING MODE V, NOADV or ADV as directive, a control character in the record, spaces at the end: they stay.
P12 A failed WRITE (disk full) leaves the state of the line as it was (`after_writing`).
P13 Reading back: record sequential with the same length, line sequential; what the rows show is also what the guide says.
P14 No byte is written on Windows other than on UNIX without a page; what is not told is in the evidence file and in D3, not in a sentence as if it were known.
P15 Published results of others are named as such, with their date, and not as the ground of the rule; nothing of libcob source is cited.
P16 The guide (en, zh, ja): who is affected (heading AFTER PAGE, lines without the phrase), old and new bytes, what to write; the examples are run by a test. `docs/using/compiled.md` no longer tells AFTER 1 for the plain WRITE of Micro Focus, but does for IBM.
P17 Which tests of today pinned the LF: list them with the reason each expected result changed.
P18 `three_ways` results: a line `Changed-results:` for each program.
P19 Records of 4 and 8 bytes in a fixed file: a plain WRITE beside ADVANCING writes as many bytes as in the file without ADVANCING (2-54, "same length as the maximum length record"), in run, compiled and Java; GC as measured.
P20 RECORDING MODE V, RECMODE"V", RECORD VARYING with mixed WRITEs, and with the ADVANCING never reached: by D6, not by the fixed-format page.
P21 Which files are fixed: records of 4 and 8 alone, RECORDING MODE F and RECORD CONTAINS 4 TO 8 are; RECORDING MODE V, RECMODE"V" and RECORD VARYING are not. Is the condition the format before ADVANCING made the file `Print`, and the same in run, compiled and Java?
P22 The bytes behind a short plain record are those of the record area, not spaces of our own.
P23 The length of a short record with the phrase is as the PM decided in D7, also where every WRITE has the phrase.
P24 Variable format keeps today's bytes in every order, also where the phrase is never reached, and reading it back gives 39 as today: it is told in the guide or the evidence that no page tells it.
P25 The LF at CLOSE after a last plain record is as today, with a row which says that no page tells it.
P26 (design review 1) EXTERNAL, one program of variable, the other of fixed format, the phrase in either, first or second: UFI052 as today, not written without a word (`review/g4.py`).
P27 (design review 1) Every maker of variable format: RECMODE"OSVS", "ENTCOBOL", "RMCOBOL" and the others, DIALECT"ENTCOBOL" with several lengths, OCCURS DEPENDING ON without RECORDING MODE (file.1 of COBOL 3.2: variable with NOODOSLIDE).
P28 (design review 1) Every kind of ASSIGN: item, DYNAMIC, EXTERNAL word, DISK, PRINTER and PRINTER-1 without a name, PRINTER with an item, "LPT1", :CO:, /dev/stdout, a pipe to a command, FILE-ID.
P29 (design review 1) Two SELECTs of one path, one with the phrase and one without, OUTPUT then EXTEND, both orders.
P30 (design review 1) CHARSET"EBCDIC" and DIALECT"ENTCOBOL" with a phrase which is never reached: ASCII or EBCDIC; Java refuses.
Programs of the review: `~/.cobaltite/scratch-moved/T1217/review`.
P31 (design review 2) /dev/stdout redirected to a file is a regular file by its metadata: the bytes must not depend on the redirection.
P32 (design review 2) RECMODE"OSVS" with records of one length and ASCII: the only program which shows the RECMODE condition.
P33 (design review 2) "LPT1" with dd_LPT1: which name is compared, that of ASSIGN or that of the file opened?
P34 (design review 3, binding for the code) 16 rows of design/cases/files.tsv lost the spaces at the end of the last record (FILES-1170, 1172, 1174, 1182, 1184, 1198, 1199, 1201, 1203, 1206, 1213 to 1217, 1223): "CC" for "CC  ", FILES-1203 "CC      ". T1217-programs.txt is right: the programs are taken from there, the rows are put right before the code.
P35 (code review 1) Every sentence on EXTERNAL holds for the new state: the lead sentence and the table of `docs/using/compiled.md`, UFI052 in `docs/unspecified-behaviour.md`, the row EXTERNAL of the compatibility README, the words of the point; what Java refuses though run writes it (the program without the phrase reads the file too, or has it GLOBAL) is told and has a row.
P36 (code review 1) UFI052 on a device with fixed format in all programs, at `unguaranteed` too, in run, compiled and Java.
P37 (code review 3) UFI052 at `unguaranteed` in Java for a file which one program describes with fixed format and the other with RECORDING MODE V (FILES-1225, 1227): Java translates it and writes as AFTER 1. Has that branch (`Elsewhere::NextLine`) a row, and do design/files.md, docs/unspecified-behaviour.md and the comment in files_and_calls.rs say so?
P38 (code review 3) Pages which came with the merge of main (T1258): is "printer file (`LINAGE`, `REPORT` or `WRITE … ADVANCING`)" still true where the file also has a WRITE without the phrase (FILES-1212)?
P39 (code review 3, missed before) The length of a short record WITH the phrase: HRLHLHPDFC0E, "the entire record area", does not leave it out. Is it told as our choice beside the page, and not as something no page tells?
