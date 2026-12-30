# T1257: what the review of design and code will ask (from the study)

P1 MOVE of the item to a number and DISPLAY of that number (`000000-`) has a row, not only the edited item: it is the wrong output without a word.
P2 Each way to the bytes: group, inner group, OCCURS (both), hexadecimal, ALL, COMP-3, LEADING, SEPARATE both ways, V, LOCAL-STORAGE. One row may hold several.
P3 The condition asks for the rule `sign-of-zero`, not for the name of a dialect; IBM and GC keep `000000+`; what of a rule file with `kept`, and of KeptByMove?
P4 A table where one occurrence is a negative zero and the others are numbers.
P5 No. 2 with MF, IBM and GC, for `abcd`, `12.4`, `000p`; readers: MOVE, comparison, WRITE, CALL of the group; each compared byte by byte.
P6 The other nine `in_use` without the filter: for each, why the list cannot be empty, or the same function.
P7 A program without such bytes is translated to the same Java as before (three_ways, or a comparison of the text).
P8 HIT-199 turns `ok` in Java; design/hitachi-execution.md:407 names the right place.
P9 Guide in en, zh, ja: who is affected, old and new result, "translate again"; the example has a test.
P10 Controls: drop the sign condition, drop the filter: which row turns red?
P11 An unused redefinition whose number is not the first description (A PIC X(4), R PIC 9(4)): no area, the same Java as before.

## Design review, round 1 (12e1d3a02, 2026-12-30): RETURN. Programs in ~/.cobaltite/scratch-moved/T1257/review

P12 (cause: question; missing dimension: the LENGTH of the redefinition beside that of the first description) "Two cases are not so yet" is not true, there is a third, silent too: D3 `01 G VALUE "abcdef". 05 A PIC S9(4). 05 R REDEFINES A PIC X(6).`, R named: run abcdef for G and R, Java abcd for both (MF and IBM tried; C3 in GC too). The area is made with six bytes and four characters: `new Cobol.Area(6, "abcd")`. The members are [R], not empty, so neither rule of the design cures it. Right today: the first description PIC X(4) (D2), and values set by a statement (D5). Cells: redefinition shorter, equal, longer x first description a number, characters, a group x named: none, A, R, both x G, R, A read. Cure it here (own rule, own commit) or name it as not yet in the page with a `defect` row and a task: it loses data without a word, so here is better.
   Root (by reading): `declare_area` in areas.rs fills `bytes[..end]`, the length of the first description; what is behind it is taken from the storage only where a subscript can reach it or for a longer record area of a file. It is so for every area whose size is above that of its first description.
P13 (cause: valid) C1, C4: the longer redefinition, neither named: Java refuses today ("a part of it only by the item which REDEFINES it, or not at all"). A row: after rule 1 it is still refused, or right; not `abcd` and spaces.
P14 Wording, binding for the code: (a) readers which take the field by MOVE and have no cell: MOVE CORRESPONDING and INITIALIZE REPLACING NUMERIC BY the item (B2: Java + for both, run -), into HIT-201. (b) CALL BY CONTENT and BY VALUE of the item itself are right today (B1, B3) and get a line in HIT-203 or a cell. (c) `members_of(.., own)`: `own` is not always `first`; each place keeps the one which it has.
Answered: P1 to P6, P8, P10, P11. P9: the guide comes with the code; the plan has both texts.

## Design review, round 2 (ac5404328, 2026-12-30): PASS. P12 to P14 answered. Binding for the code

B1 The exception "at level 01 with the rules of Micro Focus spaces stay" is only for areas which have spaces there today. Records of a file are of level 01 too: where `is_reached` or `has_longer_area` holds the bytes come from the storage as now, in Micro Focus as well (FILES rows on a longer record area stay as they are).
