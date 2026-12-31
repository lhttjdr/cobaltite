# T1309 review points: MOVE of a pointer, also AS a typedef (Micro Focus)

Study: `studies/T1309.md`, sections 8 and 9. The danger: MOVE runs, but the analyses still know SET alone; and a valid SET stops.

P1 `graph/address.rs:303`: `move address of A to P / move P to address of L / move "bbbb" to L / display A` gives the same DEFINES_INTO and REACHES as with SET; also with SET and MOVE mixed, both ways.
P2 `uses.rs:1300, :1338`: MOVE TO ADDRESS OF L is no value for L, and the sender's A is "set or used", as with SET.
P3 `one_storage.rs:186`: MOVE TO ADDRESS OF a record that shares storage with a parameter (two parameters: UCA078; STICKY-LINKAGE) is decided as SET is, before anything runs; the receiver goes through `registers_of`, with the records that move along.
P4 `given.rs:540`, `forbidden.rs:859`, `cics.rs:1206`: a row or a reason for each: L without storage, the address of a CONSTANT item, a CICS program.
P5 One comparison of types for SET and MOVE, no copy. Two receivers where only the second does not match; AS behind the first receiver alone; PIC X types on either side; typed to untyped.
P6 The message for two types names AS: was each remedy run (AS behind the sender, behind the receiver, behind ADDRESS OF)?
P7 Unknown name: is it asked with `is_typedef` and not with "`type_of_operand` gives nothing"? Program: `SET P9 AS KIND9 TO P1`, KIND9 a typedef of the program before, runs today and must go on (`loc/s.py`).
P8 The programs that stop (P24; `SET Q TO O AS KC` with CLASS-CONTROL): the guide in en, zh, ja with message, remedy and tested example. Is the second worth stopping a program that runs?
P9 Version: Server Express and Net Express refuse MOVE with their page; ED 2.1 to 4.0 take it, and the text tells that the Japanese page forbids it; VC 12.0 is silent. AS only from level 23.
P10 NULL, program-pointer and entry-pointer; program-pointer to pointer is refused; pointer to group, number and PIC X, and the other way, stay refused, and a MOVE of groups that hold pointers still runs.
P11 `MOVE P TO ADDRESS OF L P2(I)` and a receiver whose subscript or storage the first receiver changes: the same order in run, compiled and Java (Java goes through `move_statement`, not the way of SET).
P12 FROM of WRITE, REWRITE and RELEASE with a pointer (`move_one`): what happens, and a row.
P13 `check`: PRT001 gone for pointer to pointer in MF only; the comment of `move_address` and `design/data-descriptions.md:629` no longer say "only GnuCOBOL" and "not yet".
