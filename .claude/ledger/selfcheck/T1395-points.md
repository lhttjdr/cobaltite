P1 `EXEC SQL INCLUDE NOPE END-EXEC.` before IDENTIFICATION DIVISION, before PROGRAM-ID alone, and between IDENTIFICATION DIVISION and PROGRAM-ID, with and without --preprocess: do run, compile and java each refuse at the INCLUDE with status 1 (compile, java too), and print nothing of the program? The third trial still ran the last form.
P2 The same with INCLUDE SQLCA and SQLDA: refused without preprocessing, as the source is not parsed with it (`included_by_sql`, not `is_include`)?
P3 COPY NOPE, INCLUDE NOPE, COPY NOPF before a program: are all told, once each, in the order of the source?
P4 COPY NOPE, REPLACE OFF before DATA, ENVIRONMENT and PROCEDURE DIVISION without PROGRAM-ID: does `check` still end as on main (the old `(copyStatement)+` branch of `programDefinition` is kept)?
P5 COPY before PROGRAM-ID. P IS EXTERNAL, IS PROTOTYPE and FUNCTION-ID ... IS PROTOTYPE, with and without the header (PROTO, PONLY, PROGT, COPYIDPROTO, FUNCPROTO, FUNCNOID of MLF-123): tree and words as on main?
P6 A COPY before a class which is a member of another class: does it stay with the outer class, that is, is the rule at `sourceUnit` and not in `classDefinition`?
P7 Do the marks (`%except`) of FUNCTION-ID, CLASS-ID and the managed kinds still warn in strict mode behind a COPY or INCLUDE?
P8 `format` with COPY, REPLACE and INCLUDE before IDENTIFICATION DIVISION: does the header stay in column 8 (`is_area_a_node` in format.rs)?
P9 `analyze --base` with the book coming and going, for C, I, CI, IC, CIC before program, PROGRAM-ID alone, function and class: is only the vertex of the book deleted, and the CALL to PB still joined?
P10 GRI-034 and GRI-056 test a source which gives no tree: do they have another source now, so that `incomplete` and `unplaced_copies` stay tested? Are GRI-052, CPL-016 and MLF-123 changed only where the study says so?
P11 A statement alone in a source, or behind the last program: as on main, with the vertex PROGRAM (decision of the PM)?
P12 Does graph-export (en, zh, ja) lose the sentence on `PROGRAM/PB`, and say that an INCLUDE before a program without any heading or before a prototype is not parsed and `incomplete`?
P13 Is it built on T1390's code, and does INCLUDE NOPE in area A behind `AUTHOR. ME.` get the message of a missing book, not "it is no header" (`textBehindComment`)?
P14 Full runs on the joined tree: golden full, NIST compiled and Java, three_ways; and as many result lines as test binaries in the crates (the trial had 73 against 74)?
