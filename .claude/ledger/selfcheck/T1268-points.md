# T1268 review points (draft of the author, corrected by the reviewer of the study, 2026-12-30)

From studies/T1187.md (3, 4, 12), selfcheck/T1268-logs/count.txt, the returns P21 to P28 of T1187. Programs: ~/.cobaltite/scratch-moved/T1187/review.

P1 The walk closes the kind: `RETRY FOR id id SECONDS`, `UNSTRING ... [LEFTOVER IN id]` and `[LEFTOVER id]` each give one place more, which is named; the lines of TALLYING IN taken out are named; an arm with a wrong access is red (T1187 P11, P21).
P2 `any` has only the meanings which the guide gives it, in en, zh, ja. An `Any` which is MEANT gets no `form`: ADD, SUBTRACT and MOVE CORRESPONDING, ADDRESS OF, CALL and INVOKE by reference, ACCEPT FROM WINDOW if it stays. A row for one of each kind.
P3 No open place is silent: open-places.tsv is exactly what by_place has no answer for, for each STATEMENT (11 of the 195 have an answer in one statement and none in another), and `form` tells it; no program of the tests has `form` but those about it (T1187 P25).
P4 Direction by page for each new arm: WAIT, SORT, OPEN of a mutex, RETRY, CHAIN, ON, SET LENGTH, ENCODING, CATCH (T1187 P13). RETRY has no page of Micro Focus: the row says so.
P5 DAT001 and DAT003 which appear are right, each with a program; the guide tells them (T1187 P14).
P6 WAIT with an undefined name is a new problem of check: who is affected is told in the guide. WAIT FOR T(1) and P OF G parse; nothing else is parsed differently: golden full once, the diagrams of WAIT. The study left this open (assumption 9): it is proved at the code, before anything rests on it (T1187 P15, P20).
P7 Text which the grammar skips (`MOVE A TO B 5 C`): told as `form`, not inside of EXEC SQL, CICS and HTML; a node `unknown` without a word or a number, as an empty group, does not (T1187 P26).
P8 SORT and MERGE: USING, GIVING, INPUT and OUTPUT PROCEDURE by RECORD VARYING of SD and FD, RELATIVE KEY, LINAGE, record keys; IBM by its own pages (T1187 P24). No edge from SORT to a RELEASE of its INPUT PROCEDURE.
P9 Lines of known.tsv: that of SORT gets `write`, none is made wider (T1187 P18).
P10 (T1187 P28) A place with a right answer today keeps it: V1 (DFL-1050), and each of the 133 which no program of the tests shows. Compared are the answers of the real `decided` before and after, not of its copy in Python, and not only the graphs of the tests.
P11 The same rule in several statements: the walk asks by_place for each way from the statement down; timeLimit in START and READ, retryPhrase in five, startingPhrase in START and WRITE.
P12 Every answer of today which changes has a page, a row and a line in the guide. "Two" is not right: beside BEFORE TIME of RECEIVE and SET LENGTH OF also SET SIZE OF ... TO changes, from `write` to `update` (S2, tried: today no read of the old value, and the MOVE before ends there). RDS-025 names all of them.
P13 Who else asks `access`: check, lint, Java translation, texts.rs, the refusal of a constant as a receiver (design/data-descriptions.md): nothing of it changes for a place with an answer. For one which gets its first answer: does a constant or a literal there become a refusal?
P14 `form` is a new value in `unknown`: which FORMAT has it? 28 only if it comes in the same batch as T1187; else a graph of 28 without `form` looks complete. The guide (list of `unknown`, table of older graphs) and --base say the same.
P15 A write which may keep (WAIT RETURNING, CATCH, SORT) ends no earlier write: a row with a MOVE before and a read behind, so that `iw` alone is not what is compared.
