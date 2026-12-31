# T1320, S1: review points (feasibility-checker, 2026-12-31; study section 9)

P1 LINAGE-COUNTER has the size of integer-1 (HRLHLHCLANU020): `LINAGE K` with K VALUE 3, VALUE 066 (3 digits, as Mw066 shows `002`), an expression and `H"42"`: is DISPLAY of the counter compared with the literal in each, and is it never the length of the name?
P2 LINAGE-COUNTER under other rules (`pages_have_whole_lines`, 10 digits in GnuCOBOL): is that left as it is, with cobc as the evidence?
P3 Is `integer_value` of T1317 the one reader, for LINAGE, `reports.rs:218`, `calls.rs:1183` and `lower.rs:2551`, with no second parse of a constant's text? Are `Constant::unknown` (VALUE NEXT) and its own refusal kept?
P4 All callers of `integer` in reports: PAGE LIMIT, HEADING, FIRST and LAST DETAIL, FOOTING, LINE, LINE PLUS, COLUMN, NEXT GROUP, NEXT GROUP PLUS: a row each, comparing the bytes of the file with the literal's? `line_number` is a free function without the program: does it find a GLOBAL constant of the program around?
P5 Limits stay: a constant of 1000 or more, 0, `+3`, `-4`, `"4"`, 4.5 in a report, LINAGE 0 (told only at OPEN), SIZE 0: the same as with the literal, before anything runs where the literal is told so?
P6 `SIZE K` with a prototype: `semantics/src/prototypes.rs:1070` gives None for K and the comparison takes the size of an address. Is there a row with a prototype and K of another size than an address, in check and run?
P7 `VALUE "x" FROM (K) TO (K2)`: a data item there, K larger than OCCURS and a constant of text stay refused, with the words of today?
P8 A data item and a constant: `LINAGE IS N` with N an item is read at OPEN and at each page as today; a name that is neither is told as today (x/linundef; RM assumes an item, `build.rs:947`)?
P9 A constant described after its use: told once, with HRLHLHCLANU014F005, for LINAGE (latelin), and for a report and SIZE?
P10 IBM and ISO 1985 with level 78 take LINAGE and reports too (D4): rows, and the guide and compatibility tables do not say "Micro Focus and GnuCOBOL"?
P11 Each row in run, compiled and Java; graph and `uses`: K is no data item (as MRlinC today)?
P12 Section number, level number and SYMBOLIC CHARACTERS are still refused after S1: do guide and tables say "not yet", and does nothing claim every place of HRLHLHCLANU014F005?
