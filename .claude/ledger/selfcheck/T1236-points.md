# T1236 review points: letters of names in items, in the index and its readers

From studies/T1236.md and selfcheck/T1236-matrix.tsv, before design and code. Expected: what `run` calls.

P1 A MOVE to a part of the item (slice 0): literal, item and figurative sender; the part whole, first, last, with a variable; a group with the item in it; MF, IBM, GnuCOBOL. No name is certain which the item never has; `it can name` stays true.
P2 Each source of a value: VALUE, MOVE of a literal, of an item, of a group, level 78, X"..", Z"..", table with REDEFINES, EVALUATE with several MOVEs; each with a name whose letters decide.
P3 "sub" and "SUB" in one item: both programs are compared and joined. Every reader of `Call.wanted` (calls.rs:2015, 2311, 2500, 2567, graph calls.rs:303) asks all pairs of one key, not the first.
P4 The false error of `it.cbl` goes and its twin with "sub" stays an error; `twoitem.cbl` gets the error it lacks.
P5 Unchanged, each with a row or named test: NOCASE, FOLDCALLNAME, contained programs, CICS LINK, XCTL, START, IBM COMPAT; GnuCOBOL and LONGMIXED as `defect` rows.
P6 SET TO ENTRY and ADDRESS OF PROGRAM with an item, and `pointed` with FOLDCALLNAME"LOWER".
P7 Words: CAL001 "it can name SUB": letters or capitals, the same in check, lint, JSON and graph.
P8 `--base` of the format before: refused or right, never not-found for a name whose letters are missing (GRF-124).
P9 Index: `found`, `known`, `external.csv`, `call-graph.csv`, `find path`, `callers`, `callees`, `copybooks`, `unresolved`, with one and with two programs; both kinds of argument as decided in D1, D2; the columns stay.
P10 A missing program in other letters is a row of `external.csv`, and the graph and `check` say the same of it.
P11 An index cache from before the change is not taken; a project with NOCASE gives the same bytes as before.
P12 Language server: definition from a literal and from an item, two programs of one name, a program in another file and in the same, contained; a test drives it.
P13 SCP003 and SCP004: called by the same letters, by others, by an item, only by CICS, by itself; no new remark for NOCASE.
P14 Guide "Not yet" (program-names.md:395), json.md, compatibility README.md:177 in en, zh, ja tell the state after each slice, not after the last.
