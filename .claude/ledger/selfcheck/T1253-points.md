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
