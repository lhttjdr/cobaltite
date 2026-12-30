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

## Design review, round 1 (2026-12-30): RETURN. Programs: ~/.cobaltite/scratch-moved/T1236/review

P15 (cause: reader; missing dimension: the sender is looked at twice) `item_values` gives an EMPTY list without a reason for an item which `seen` has, and nothing takes it out again (`seen.insert`, calls.rs). For whole MOVEs of one item that is right, for a part it is not: P is empty or too small and result line 1 says "known". Tried with run and check, MF (the first also IBM and GC): `MOVE I TO J. MOVE J TO I (4:1)` (I "SUBA": run SUBS stops at its parameter, check 0 and silent; selfvia.cbl); `MOVE J TO I (4:1). MOVE J TO I (4:)` (rot.cbl: the second J gives nothing, so P has one value of two); `MOVE J TO I. MOVE J TO I (4:)` (twice.cbl); `MOVE J TO G (1:4)` with G of G1 and G2: G2 is the second leaf and gets nothing of J (grpone.cbl). Say what an item gives which is being looked at (a reason) and which was looked at before (its values), and a row for each of the four. CALLS-1609 has literals alone.
P16 (cause: claim) Result line 2, "one w and one p: known w, and w with p", is a false certain name where w comes from a MOVE and I has no VALUE: `MOVE "B" TO I (4:1). MOVE "SUBA" TO I` (before.cbl), and IF with one MOVE in each branch (branch.cbl): SUBB is never there, and check would fail a valid program for it. The page itself says that such a name must not be among the known. w has to be there from the start (VALUE), or the reason of line 4. Rows for both programs, and for w by a VALUE of a group around I.
P17 (cause: question) `MOVE J TO G` as a whole, G1 "SUB", G2 "A", J "SUBB" (grpitem.cbl, MF, IBM, GC): run calls SUBB, check knows SUBA alone and is silent; with a literal (grplit.cbl) it knows SUBB. Same cause as P15. Correct it with P15, or name it under "Known limits" with a defect row beside CALLS-1622 and give it to T1264; the page tells only of false names there, not of lost ones.
P18 (cause: when) "A name in a table in small letters" and the words "it can name sub" change in every dialect by the rule as written (GnuCOBOL: the letters count, so its words change too), but CALLS-1632 and 1639 name MF alone. Rows with IBM and GC, or the condition in the rule.
Slice 1 otherwise: read against the readers of `Call::wanted`, no further finding.
