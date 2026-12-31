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

Added by the design review (045fdd7c62, returned):

P14 (missed before) `SET V AS KIND2 TO U` and `SET P2 AS TYPE1 TO P1`, where the name IS a TYPEDEF, run today at MF:VC-2.1 (all levels below 23): step 2 of `types_match` stops them. Also `SET V AS NOPE TO U` below level 23, and with IBM and GC, where it runs today. Which of them stop, and does the guide say so for each version and dialect?
P15 For the coder: the English MOVE page of Visual COBOL 11.0 (coCjRdkXPXzYULBDaoBD8g) has no sentence on data pointers either, as that of 12.0; both keep the one on program-pointers. The Japanese page of 11.0 has it.
P16 For the coder: after step 1 the sender is `sending` > `addressOf` without `identifier`: `gift` (calls.rs:2194), `move_statement` (types.rs:777) and `change` (texts.rs:331) look for `identifier` there. The rows DAT-941, 959 and 972 cover them.

Added by the second design review (e7f334e409, passed), for the coder:

P17 No MOVE was built yet (A1): run DAT-940 to 945 in the three ways first. If `Point` from a MOVE differs from that of SET, it goes back to the design.
P18 DAT-973 to 975 pin SET as it is: their expected results are in selfcheck/T1309-logs/set-as.log and must be the same after the change, words too.

Design review of the addition DAT-976 (7a85decf4d), 2027-01-01, passed; gate.py takes no second pass while the design counts as passed:

P19 The page refuses both: "the types must match" (orn0QZ4XgkL2ETAB_kfGIw), and AS is "changing the type of a pointer", of a receiver too: `set p1 as type2 to address of grp2` "would produce syntax errors without the AS" (SxqxYvQ3NfNo9YB4zwNvCw). In `SET Q2 P2 AS TYPE1 TO P1` Q2 has no AS and stays KIND2, as in `SET Q2 TO P1`, refused before. Words as DAT-948. The code was not reviewed here.

Added by the code review of 7a85decf4d:

P19 (missed before) `MOVE PO TO PX` where PX REDEFINES PO (both POINTER): `check` says "the manual calls the result undefined, and the run stops here by default (URR061)" (semantics/src/overlaps.rs:24), but run, compiled and Java go on, exit 0. The design is silent: is the point asked for `Point` from a MOVE, or is `check` silent as for SET? Rows with REDEFINES of the whole pointer, and with a sender and a receiver of one table, in run, compiled, Java and check, at the default and at `unguaranteed` if it is asked.
