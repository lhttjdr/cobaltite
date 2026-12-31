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

## Code review, round 1 (rules-reviewer, slices 0 and 1, by reading; trials with the binary of main in the scratchpad). R = returns the code, B = binding for the commit

P19 (R, crash) `texts::part` adds `start + length` without a check, and slice 0 now asks it for every MOVE to a part of an item which a CALL names: `MOVE "B" TO I (4:18446744073709551615). CALL I.` overflows (debug: panic; release: Some((3, usize::MAX)), and `fit` then fills up to usize::MAX characters). Function tried alone, both builds. check of main tells "is not within I" and ends with 1. checked_add, and a row beside CALLS-1621.
P20 (R, told) What slice 0 changes in every dialect is told nowhere as a change. Commonest form: PFX and SFX with VALUE SPACES, one MOVE to each, CALL of the group: main: "SUBA uses 5 bytes of L, but X has only 2 bytes", status 1, and CALLS; by line 5 now CAL001, status 0, no CALLS. The rule is right; an indexer loses edges without a word. lint.md tells only what holds now. Missing: rows in the second table of graph-export/README.md, "A graph written by an older version" (older version of Cobaltite | now): no CALLS and `call-target` for parts of two places or prefix and suffix; CALLS to SUBB, and none to B, for a part of one place; and who, old, new, what to do for check and lint (status 1 becomes 0, and 0 becomes 1 for MOVE SPACE TO I (4:1)). en, zh, ja. A row for the form with VALUE SPACES: CALLS-1648 has no VALUE.
P21 (R, told) program-names.md:36 says of a small name in a table "in every dialect ... Correct the arguments"; for GnuCOBOL with PROGRAM-ID "SUBB" and "subb" in the table nothing is to be corrected, as run calls none. The graph guide has the table only under "CASE (Micro Focus)": for IBM and GnuCOBOL "subb" in a table gets CALLS where there was none: not told.
P22 (B) CALLS-1654, the question of the PM: acceptable, no regression to be corrected here: the table now behaves as the item (CALLS-1643) and the literal (CALLS-1426) of GnuCOBOL, and without it the true finding for "subb" and for IBM is lost. But it is a new false finding with status 1: a row of its own with state `defect`, not a part of a row which is `ok`.
P23 (B) An item which REDEFINES one with a VALUE: `01 A VALUE "SUBA". 01 I REDEFINES A. CALL I. MOVE "SUBB" TO I. CALL I`: run enters SUBA and stops at its parameter; check: status 0, known SUBB alone, no reason. So on main too, not a regression, but the page says "known (all of them)" and calls the bytes unset. Take the VALUE of what it redefines (`entries_of` does, by `under`), or a reason, or a defect row and Known limits.
P24 (B) GRF-140 is a refusal: state `refused` as GRF-124.

## Code review, round 2 (rules-reviewer, slice1..round2 without cobaltite-java, by reading): PASS. P19 to P24 are answered. Binding for the commit:

B1 The defect rows go into calls.tsv as CALLS-1764 (GnuCOBOL, "subb" beside SUBB) and CALLS-1765 (an item which redefines a table with VALUEs); the row of graph_cases.rs:1785 and that of tests/calls.rs "Not yet: the VALUE of the items of a table" get these ids, now 1654 and 1646.
B2 `Held::read` works out `value_of` of each VALUE of the storage for each elementary item, and copies the list for each question: with 2000 items with a VALUE in a record which is moved to a name, 4 million literals are read. Work the texts out once, before the loop over the items (or keep them in `values`).
B3 The run of CALLS-1621 with the largest number needs the new binary: on main `run` panics at sqlca.rs:189 (code-rows-run-round2.log). First thing to look at in the pool; the second new row (18446744073709551615:1) too.
