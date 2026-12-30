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

## Design round 1 (design-reviewer, 2026-12-30): RETURN. Programs: ~/.cobaltite/scratch-moved/T1203/review (gl.cbl, gl2.cbl, gl3.cbl, both.cbl, gw.cbl, rmg.cbl, rmg2.cbl, proto.cbl, first.cbl)

Missing dimensions of the matrix: **what each dialect says of an item of the container in USING** (cobc was not asked), and **how the CALL knows the program** (call prototype).

P16 (claim) f84d2c9df deletes ten rows of others, CALLS-150 to CALLS-159 (all `ok`, with tests). The page and the message do not tell it. Take them back; compare the sorted ids with the base before each hand-over.
P17 (valid, when) GnuCOBOL takes USING R, R GLOBAL in the LINKAGE SECTION of the container: cobc 3.2 compiles and runs it, default, -std=ibm and -std=mf: 042; called twice, as second parameter (002 00003, 003 00004), two levels (008), and where M has R as its own parameter ("002 005"). CALLS-1500, 1502 and 1508 refuse it for GC as `ours`. The result is certain by measurement: carry it out, or "not yet" with the measurement in the row, not "describe R in S". K in WORKING-STORAGE is refused by cobc: "'K' is not in LINKAGE SECTION" (row for GC, measured).
P18 (when) "For all dialects", but the rows have MF, IBM, GC. `check` panics with gl.cbl in RM, ACU, FUJITSU and HITACHI too, and in RM with `GIVING R` of the header (rmg2.cbl). `CHAINING R` panics as well (first.cbl). Rows for check in these, and for GIVING of RM.
P19 (valid) A contained program with RETURNING and a call prototype of it in the source (proto.cbl), refused today by the same line: no cell, no row.
P20 (refusal, claim) "Nested programs" is printed p. 264, PDF p. 292; p. 263 is PDF p. 291, where the sentence begins. The message, CALLS-1542 and the self-check ("PDF p. 292, printed p. 263") are wrong: "pp. 263-264".
P21 (refusal) MF: HRLHLHDPF602 does not say whose Linkage Section. The study says "not told" and searched for RETURNING only. A refusal for a silent page needs the search in docs/evidence/README.md, for USING with a GLOBAL item.
P22 (told) CALLS-1501: nothing tells that what S does with A is not known: check and lint are silent and the graph has no PASSES (an-using-in). By testing.md the graph says `unknown`; say where, or why not.
P23 (claim) States: CALLS-1542 is `no-test`, but its words change: `defect`. CALLS-1538 has java `yes`, but Java refuses in the translation, not yet: `no`, as in 1521, 1535, 1536. The cell RECURSIVE of a contained program names CALLS-1531, which has LOCAL-STORAGE only: a row for it, as HRLHLHPDFX02 forbids RECURSIVE there.

## Design round 2 (design-reviewer, 2026-12-30): PASS on b3b1a467f. P16 to P23 answered (P21: see B5). Binding for the code, each from a rule which is written already; write them on the page and in the rows with the code:

B1 `unknown: parameter` is a new value, so FORMAT rises (crates/cobaltite-graph/src/lib.rs: "It rises when a shape or a value is new"), with the headings and the table of changes in docs/ai/graph-export (en, zh, ja). The list of these statements is kept in the manifest beside `not_found`, so that `analyze --base` gives the same graph as a whole one: a test in which only the called program changes.
B2 RETURNING (CALLS-1505) and GIVING of the header (CALLS-1514): the graph is not named. `summary` leaves `returning` out when the item is not of the program, so `links` cannot tell it from a header without RETURNING. The entry has to say so, and `CALL "S" RETURNING A` gets `unknown: parameter` too.
B3 The reason is given only where a PASSES is missing: the argument is an item (`a["data"]` is there) and the parameter is null. Not for a literal, nor for DFHEIBLK, which neither program describes.
B4 The `uncertain` text for ENTRY "E" USING R (CALLS-1507) has "after USING of ENTRY", or the row says that nothing is told. A program with two headers for one step (`by_cics`) tells it once.
B5 docs/evidence/micro-focus.md says "Not searched: the web". evidence.md wants that before a refusal for a silent page. For the PM: the search, or the user's word that it is not needed.

## Code review 1 (2026-12-30): RETURN

P24 (claim) A parameter of the program itself which is below level 01, a condition-name or an index: `using` of the summary is null, and the graph tells `parameter`. Does the definition of the value fit?
