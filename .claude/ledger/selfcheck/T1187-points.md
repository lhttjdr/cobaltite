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
