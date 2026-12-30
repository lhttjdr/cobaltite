# T1253 review points: PIC X(n) COMP-5 of GnuCOBOL

By the author of the study (P1 to P3) and by the checker (P4 to P9), before design and code. Measured with cobc 3.2.0: `~/.cobaltite/scratch-moved/T1253` (`m.py`, `eq.py`, `lv.py`, `c2.py`, `ours9.py` and their logs).

P1 `PIC X(n) COMP-5`, n = 1, 2, 3, 4, 5, 8, 9, in GC, GC+MF, GC+IBM, GC+ACU: bytes, order and digits shown by cobc 3.2.0; MOVE from and to numbers, text, figurative constants, arithmetic, SIZE ERROR, CORRESPONDING, comparison, class, INITIALIZE with REPLACING NUMERIC and ALPHANUMERIC, TIMES, subscript, DEPENDING ON, VALUE with a number and with text, ACCEPT, INSPECT, STRING, `N (1:1)`, CALL both ways, functions.
P2 each value is from cobc, not from ours; what cobc does and ours does not is refused before the run and told. Java compiles and gives the same, also CORRESPONDING. The programs whose result changes are in `docs/using/other-results.md`.
P3 `is_number`, `lower.rs`, `data.rs` and `types.rs` give one answer; Micro Focus keeps its digits (2, 4, 7, 9 ...), and COMP-X of GnuCOBOL stays refused with words that name the usage.
P4 An item with a level 88 directly under it stays characters for cobc (`5 /00005`, X"3520"), alone and in a group with COMP-5; ours is right there today and must stay so in every statement.
P5 The digits are 2, 4, 7, 9, 12, 14, 16, 18, not those which DISPLAY shows: MOVE N TO X(8) gives `0065`, MOVE to 9(3) of 1234 gives 234, FUNCTION TRIM gives `0065`.
P6 `IF N NUMERIC` is right today by luck (65 is X"3635") and has to stay right: always true for cobc, and ALPHABETIC goes by the bytes. Which other programs are right today and would be refused? Each is named, with the reason.
P7 What `9(m) COMP-5` of ours refuses and cobc does (HIGH-VALUES, comparison with a text, `N (1:1)`, STRING INTO N, INSPECT N, VALUE "AB"): refused before the run, with words for this item, and a remedy that was tried.
P8 GC+IBM: MOVE of a text which is no number gives 188 with cobc and 0 with ours, for 9(4) too: a finding of its own, not a row with the wrong value.
P9 JUSTIFIED, SYNC, EXTERNAL, REDEFINES, OCCURS, TYPEDEF, level 66 of such an item; a sort key orders by the number (3, 200, 256).
P10 (design review 1) A result below zero in the item itself: SUBTRACT 1 FROM N, ADD -3 TO N, SET N DOWN BY 1, SUBTRACT CORRESPONDING: cobc 65535, 65534, 65535, 65533; ours for 9(4) COMP-5 gives 1, 2, 1, 3. Refused today for X(2): no silent wrong value may come. Log: ~/.cobaltite/scratch-moved/T1253-review/negative.log.
P11 (design review 1) `kind` in types.rs for X(n) with COMP-X of GnuCOBOL and with COMP-X and COMP-5 of ACUCOBOL-GT (EVENT-TYPE PIC X(4) COMP-X): check may not call them alphanumeric.
P12 (design review 1) What check, lint and graph say for each group of statements, with a level 88 and without: rows, not "by is_number".
P13 (design review 1) Where the item is: record of a file, RECORD KEY, SD key, SEARCH ALL, JSON and XML GENERATE, MOVE of the group. Log: where-and-forms.log.
P14 (design review 1) Every form that is refused then and runs today, each named: comparison with HIGH-VALUES, LOW-VALUES, SPACES (right today), EVALUATE WHEN '65', MOVE ALL '1', INSPECT CONVERTING, REVERSE, UPPER-CASE, NUMVAL. Log: forms2.log.
P15 (design review 1) SAME AS an item with a level 88 is characters too; of two redefinitions only the one with the level 88.
P16 (design review 2; PM: what runs today with the result of cobc goes on) VALUE 'AB' at N: DISPLAY N is wrong today (AB for 16961), but a program which uses the bytes through a redefinition or its group is right today (R = 'AB', DISPLAY R): it may not stop. The VALUE puts the bytes there.
P17 (design review 2) FUNCTION MAX and MIN of N and characters: right today where the text is the result (MAX (N 'A') is A; MAX ('B' 'A' N); IF MAX (N 'A') = 'A'), wrong where N is (65 for 00065). So it may not be refused. The result has the kind of the argument which wins: N by its digits; MOVE to X gives 0065.
P18 (design review 2) DISPLAY FUNCTION TRIM (N): 65 for 00065 today, 12 for 01234: wrong in each trial, so "not yet" is allowed.
P19 (design review 2) STRING of a part, STRING N (1:1) 'z' ... INTO X: cobc refuses it (STRING item 'N' must be USAGE DISPLAY); "a part, in any statement" has this exception. STRING FUNCTION TRIM (N) INTO X gives the byte A and X"00", not the digits: rule 3 does not tell it. A row for each.
P20 (design review 3, binding for the code) The code comes after rule 1 of T1270 (GCX-026). GCX-096 and 091 get one nested form: UPPER-CASE (MIN (N 'A')) shows 00065 (tried with cobc), so the reading goes on through a function in a function. MIN (N '00') is 00, MAX (N ' ') is N: 00065.
