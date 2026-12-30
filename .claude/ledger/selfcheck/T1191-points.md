# T1191 review points (corrected by the checker of the study, 2026-12-30)

From studies/T1191.md and selfcheck/T1191-matrix.tsv.

P1 Each kind of CALL of the matrix has a row, for `find` and for `export`, with `run` as the control in the same test (HRLHLHCLANU008, HRLHLHPDF804).
P2 The rule is taken from cobaltite-semantics (`within`), not written a fourth time; `within` gives each name with what it finds, in order, and only a program with a parent counts as contained.
P3 A separate INNER beside a contained one: MAIN gets the separate one, OUTER its own.
P4 Two programs INNER in two files: `find callees INNER` and `find path` do not mix them; the output says which is which.
P5 COMMON, RECURSIVE, INNER calling itself, SIB beside it; GnuCOBOL finds a contained program inside itself always.
P6 A CALL of an item with several values, one contained and one not: `found` and `known` of each row; `unknown` as documented.
P7 LINK and XCTL reach no contained program.
P8 Names in lower case, after AS, with CASE, ENTRY: as T1221 has them.
P9 `external.csv` has no program which the CALL reaches in its own file, and still has those which it cannot name.
P10 The columns: old readers still find the old ones in their places; compatibility page in en, zh, ja.
P11 `called_from`: the desktop runs with the separate program where a file already taken has a contained one of the name.
P12 Language server: go to definition from MAIN does not end in a contained program which it cannot name.
P13 An index kept before the change is made anew.
P14 `export` into the folder of an earlier version is not refused by the new first row (`Made::Shape`).
P15 `call-graph.csv` tells two callers of one name apart; `find` takes OUTER/INNER.

## Design review, round 1 (9ba84f44b, 2026-12-30): RETURN. Programs in ~/.cobaltite/scratch-moved/T1187/review

P16 (cause: refusal) "The old columns, without the end of the line" lets export write over a table of somebody else. Tried: calls.csv with a tenth column `owner` is refused today; by the design it is lost. Ask for one of the two WHOLE first rows, line end included. IDX-023 with that program, for calls.csv and call-graph.csv.
P17 (cause: question) `find path MAIN INNER`, where MAIN calls INNER and only OUTER contains one: the page says both that INNER stands for each program of the name and that a name without file can be the end of a chain. Today MAIN, INNER, status 0. Say which, with a row; and `find path MAIN OUTER/INNER` beside it.
P18 (cause: question; missing dimension: the program AROUND is there twice) OUTER with INNER in two files (iy): both are OUTER/INNER, so call-graph.csv joins their rows, and find callers/callees OUTER/INNER gives both. A row, and the limit named in the page and the guide.
P19 (cause: claim) Rows without a value: IDX-008 "IBM as Linker::find has it" (is_seen_inside: only with RECURSIVE), IDX-012 "as run". Write what is expected.

## Design review, round 2 (216a11914, 2026-12-30): PASS. P16 to P19 answered. Binding for the code: the guide (en, zh, ja) names the limits of IDX-032, 033 and 034.
