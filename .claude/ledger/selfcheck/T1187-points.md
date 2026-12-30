# T1187 review points (corrected by the checker of the study, 2026-12-30)

From studies/T1187.md, selfcheck/T1187-matrix.tsv, returns.tsv of T1123, T1132, T1203. Points of a slice which is not taken are answered with that.

P1 Each line of the matrix which says "slice N" has a row; each "not tried" is tried before the design is handed in.
P2 PASSES by the dialect of the SOURCE: IBM, ILE, Fujitsu, Hitachi, ISO from 2002 back only (IBM LR 6.4 p. 323), RM both ways (LR 12 p. 283), Micro Focus as today, GnuCOBOL and the rest none with `parameter`. ACU and ILE with the rules of Micro Focus standing in are not Micro Focus (both ways today). A row for each direction which must NOT be there.
P3 One side alone: RM: ignored, nothing told (LR 12 pp. 190, 283); IBM: `parameter`, "must specify" (p. 323); Micro Focus: nothing for the standard convention, `parameter` for 1024 on one side.
P4 `PROCEDURE DIVISION GIVING Q` alone in RM: USING of the CALL is not joined with Q, `check` tells nothing false; with GIVING first, last and alone; ENTRY too. Nothing changes for Micro Focus.
P5 The item of RETURNING is T(I), a group, an item of a program around, GLOBAL, EXTERNAL, and also an argument of USING.
P6 (later slice 2) Actual length: IBM only. Micro Focus keeps the greatest length (HRLHLHPDF40F). Group last in its record: maximum; an item behind it: actual; UNBOUNDED: always actual (p. 206). What "followed" is with REDEFINES, level 66, a group around.
P7 (later slice 2) Each statement of the list on pp. 205 and 206 is asked, and one which is not on it.
P8 In data.rs AND in shared.rs (GLOBAL, EXTERNAL). The count is written: edges from the table's elements and from items behind it, in both orders, count up and down, a nested table. No earlier write is ended by one at another place.
P9 No false edge: the count has only its VALUE; Micro Focus without ODOSLIDE; a table last in its record; items before the table.
P10 `graph yes` compares something: the row fails when the edge is taken out (returned for T0374, T1151, T1175).
P11 The test over the grammar fails for a new statement and for a new operand of an old one: shown by taking a line out. It does not only look at programs which are lowered.
P12 Each `any` which is left has a line with its reason, and the guide says what `any` means, in en, zh, ja.
P13 Direction by page for each new arm: WAIT (HRLHLHPDFC0D), SORT with RECORD VARYING (HRLHLHPDFC04: SD and USING undefined after it, so may keep; GIVING no use, but GnuCOBOL reads it), OPEN of a mutex writes only (HRLHLHPDFA07).
P14 `any` which becomes `write` or `read`: the DAT001 and DAT003 which appear are right, each with a program; the guide tells them.
P15 WAIT with an undefined name is told by `check`; what is parsed does not change for a word which is no item; golden full once.
P16 (later slice 6; only the FORMAT now) `use-debugging` is told only WITH DEBUGGING MODE, at the statements which run the section; FORMAT rises once in the batch, and `--base` with an older one is refused.
P17 `--base`: the called program gets, changes and loses RETURNING, the caller unchanged: links as in a new base.
P18 Lines of `known.tsv` which are no longer so are out (after-a-table), and none was made wider; `returning` stays, as PASSES are not in the graph of one source.
P19 About 740 places of names: what has no line of forms.tsv is on the list of open places, none of a statement of Micro Focus or IBM which `run` executes.
P20 WAIT FOR T(1) and WAIT FOR P OF G parse after the change of the grammar; a name in the lists of FORMAT, in golden and in the diagrams stays.

## Design review, round 1 (9ba84f44b, 2026-12-30): RETURN. Programs in ~/.cobaltite/scratch-moved/T1187/review

P21 (cause: control) The key of a place (rule, last word, kind) does not close the kind. Tried on a copy of Cobol.kg with places.py: `RETRY FOR id id SECONDS` (the "second item" of RDS-014 itself) and `UNSTRING ... [LEFTOVER IN id]` give no new key; only a new last word does. UNSTRING has one key IN for DELIMITER IN, COUNT IN (write) and TALLYING IN (update). The key needs what `decided` asks: all words before the name in its rule (keywords_before), and which name it is since the last word (first, second, repeated). RDS-014 with each of the three: a second item without a word, a new phrase with an old last word, a new word. RDS-015 with TALLYING IN alone taken out.
P22 (cause: reader) `before` leaves the node itself out, so a write and the change of the count in ONE statement are lost without a word: R1 `MOVE 4 TO TAIL N. DISPLAY T(3)` (run shows 4), R5 `CALL "S5" USING TAIL N` (run shows z). Rows for MOVE, CALL by reference and one of STRING/UNSTRING/READ INTO; no row has it (DFL-1008 has only the other order).
P23 (cause: valid) False edges: (a) R2: "asked for all counts of a storage together": `MOVE "a" TO TAIL. MOVE 3 TO M. MOVE "b" TO TAIL. DISPLAY TAIL`, M the count of a table BEHIND TAIL: "a" would reach the DISPLAY (run: b; today right). `moved` has the counts of each item: ask only those of the two items. All records of an FD are one storage too. (b) R6: `MOVE TAIL TO N Y` reads TAIL before N changes, but "also writes something else" puts the node into `after`. Rows for both.
P24 (cause: question; missing dimension: form of SORT and MERGE, and clause) HRLHLHPDFC04: the item of the SD is undefined "for which the GIVING phrase is specified". With INPUT/OUTPUT PROCEDURE no write: else SORT reaches the RELEASE which reads L1, a false edge (O1). RELATIVE KEY of a USING and of a GIVING file: the same page tells them (1, 2, ..., then undefined), today `any` (O1: RU, RV), no cell, no row, no reason: against "any means one of three things". Cells: USING, GIVING, INPUT PROCEDURE, OUTPUT PROCEDURE x RECORD VARYING of SD/FD, LINAGE, RELATIVE KEY, for SORT and MERGE. DFL-1021 claims IBM with a page of Micro Focus only: a page of IBM, or its reason.
P25 (cause: control) "None of these is open" (statements of MF and IBM which run executes, SORT, MERGE) has no row and no test, and nobody can tell from the page which statements these are: name the list and what fails. Say how many of the about 550 open places it takes in; the 4 hours do not have them.
P26 (cause: told) `SkipTo` is not walked: a name in text which the grammar skips has no USES, and nothing tells it (W2: `MOVE A TO B 5 C`: C is missing in graph, manifest and check). Name it under Known limits and in the guide as not yet, with a row.
P27 (cause: question) Cost of slice 3: each write of a moving item asks `between` for each write of its storage, and each such read looks at all bits. A row or a measurement for a large record, as IDX-030.
