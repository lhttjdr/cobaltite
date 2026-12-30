# T1268 review points (from those of T1187, by the author of its design, 2026-12-30; the reviewer corrects them)

From studies/T1187.md, design/reads.md on t1268-places, the returns P21 to P28 of T1187. Not the reviewer's own yet.

P1 The walk closes the kind: `RETRY FOR id id SECONDS`, `UNSTRING ... [LEFTOVER IN id]` and `[LEFTOVER id]` each give one place more, which is named; the lines of TALLYING IN taken out are named; an arm with a wrong access is red (T1187 P11, P21).
P2 `any` has only the meanings which the guide gives it, in en, zh, ja (T1187 P12).
P3 No open place is silent: open-places.tsv is exactly what by_place has no answer for, for each statement, and `form` tells it; no program of the tests has `form` but those about it (T1187 P25).
P4 Direction by page for each new arm: WAIT, SORT, OPEN of a mutex, RETRY, CHAIN, ON, SET LENGTH, ENCODING, CATCH (T1187 P13).
P5 DAT001 and DAT003 which appear are right, each with a program; the guide tells them (T1187 P14).
P6 WAIT with an undefined name is told by check; WAIT FOR T(1) and P OF G parse; what is parsed else does not change; golden full once, the diagrams of WAIT (T1187 P15, P20).
P7 Text which the grammar skips: told as `form`, not inside of EXEC SQL (T1187 P26).
P8 SORT and MERGE: USING, GIVING, INPUT and OUTPUT PROCEDURE by RECORD VARYING of SD and FD, RELATIVE KEY, LINAGE, record keys; IBM by its own pages (T1187 P24).
P9 Lines of known.tsv: that of SORT gets `write`, none is made wider (T1187 P18).
P10 (T1187 P28) A place with a right answer today keeps it: V1 (DFL-1050), and each of the 133 which no program of the tests shows. The answers before and after are compared, not only the graphs of the tests.
P11 The same rule in two statements: the walk asks by_place for each way from the statement down; timeLimit in START and READ, retryPhrase in five.
P12 The two answers of today which change (BEFORE TIME of RECEIVE, SET LENGTH OF) have a page and a row; no third one changes without being told.
P13 Who else asks `access`: check, lint, Java translation, texts.rs, the refusal of a constant as a receiver (design/data-descriptions.md): nothing of it changes for a place with an answer.
