# T1203 review points: a contained program with RETURNING (Micro Focus)

Rule: HRLHLHDPF602 lets a program definition have RETURNING, a contained one too. From studies/T1203.md and selfcheck/T1203-matrix.tsv, before design and code.

P1 Each "contained" line of the matrix has a row, and its result is that of the separate program, in run, compiled and Java: number, characters, group of 4 bytes, COMP-5, COMP-3, COMP-2, edited, JUSTIFIED, pointer, object reference (Java refuses by name), level 77.
P2 Who calls: container; sister with IS COMMON; sister without (`there is no program`, as without RETURNING); two levels; from another source unit (not found, ON EXCEPTION works); itself by LOCAL-STORAGE; never called (the program runs).
P3 GLOBAL: the target of RETURNING is GLOBAL and the contained program changes it under its own name (042 / 043); `T (I)` with I GLOBAL and changed (the element of the CALL); the returned item is GLOBAL and a program below sets it. On the merged state of T1127: does URR061 stop one of them, and is that right?
P4 Groups and characters were not shown by the stand-in (call convention 1024 refuses them): they are run, not taken for granted.
P5 IBM stays refused, with the page ("Nested programs", Enterprise COBOL LR, "RETURNING phrase"); GnuCOBOL stays refused by its own reason; RM has its GIVING rule. A row for each.
P6 The condition in calls.rs:571 names the rule (whose storage, or the dialect), not only "Micro Focus": what does it do for a method, for 1024, for a program in a function?
P7 What a separate program is refused for stays refused in a contained one with the same words: level 05, REDEFINES, WORKING-STORAGE item, a parameter too, GOBACK GIVING another value, other description, CALL without RETURNING, ADDRESS OF in Java.
P8 No address: the run stops before the contained program runs, in Java too (needs T1215). ON EXCEPTION with no program: the item keeps its value.
P9 State: CANCEL, INITIAL, called twice; CALL "S" after CANCEL of the container.
P10 micro_focus.rs:742 is turned round, not deleted: its program is the GLOBAL subscript of P3.
P11 The graph (PASSES returning, both directions), check and coverage of a contained program have a row; check does not begin to tell something of a valid one.
P12 Slice 2: USING, RETURNING and ENTRY with an item of LINKAGE of the container, GLOBAL, item number in range and out of range of the inner program (crash; false "S uses 9 bytes of R"), MF, IBM, GC; check, lint, run, compile, java, analyze. The message names the item and says what to do, and the remedy was run.
P13 Slice 2: every reader of `Declared::item` and of the map in `headers` is listed; the same mistake (`Target { definition, .. }` without its program) is searched in calls.rs, given.rs, prototypes.rs and forbidden.rs.
P14 Guide and tables: `docs/dialects/compatibility/README.md` and `design/calls.md` say it, en, zh, ja; no page still says that a contained program cannot have RETURNING.
P15 ANY LENGTH after RETURNING of a contained program is still refused by name (ANL-077), with one message.
