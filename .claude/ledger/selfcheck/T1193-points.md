# T1193 review points: valid Micro Focus forms refused

From studies/T1193.md and selfcheck/T1193-matrix.tsv, by the author of the study, before the check of the study; its checker completes them.

P1 Each line of the matrix without `none:` has a row, with run, compiled, Java (executed, not only translated), check, lint and graph.
P2 Slice 1: ENTRY with C0, C1X, PASCAL1, STDCALL2 behind the literal, with USING, GIVING, RETURNING and alone; ADDRESS OF PROGRAM1, PROCEDURE1, FUNCTION1 in SET, IF, CALL BY REFERENCE and BY VALUE; MF, IBM, GC.
P3 Slice 1: what still has to work: WITH C LINKAGE and `"E" C` of Fujitsu, ADDRESS OF PROGRAM "S" and PROGRAM S1, ENTER C, words with digits (POINTER-32), 1E5 and BINARY_FLOAT in SQL, a name continued on the next line. Golden full, the Java Koopa comparison, both read.
P4 Slice 1: the list of all quoted words before a name (about 90) is in the self-check with the answer for each kind; a change in one place alone tells why the others need none.
P5 GnuCOBOL: `ENTRY "E1" C1` is an error of cobc 3.2; it is refused with words of its own, not as an incomplete parse, and not accepted.
P6 Slice 2: level 11 against 12 for INITIALIZE and EVALUATE (PGA-013, 014); a name in an item, a literal, a program that is not there (NULL and its warning), CASE; DATA-POINTER BY ADDRESS OF PROGRAM is refused as SET is.
P7 Slice 2: EVALUATE as subject, object, NOT, ALSO, with a second WHEN; the address is looked up when the WHEN is reached, not before; unequal and NULL; THRU is refused.
P8 Slice 2: INVOKE and CALL with the form stay refused with words which name the statement (PGA-062, 063, 098), and no longer as an incomplete parse where the grammar takes them.
P9 Slice 3: the constant keeps its bytes: first, middle, last and only item; OCCURS; nested group; ALL TO VALUE, REPLACING its category and another, DEFAULT, WITH FILLER; G in LINKAGE. INITIALIZE of the constant itself, and MOVE to G, stay refused.
P10 Slice 3: a REDEFINES over the constant stays refused, as its storage would change (c12.cbl). UDT075 (group types) is not decided by this change.
P11 Slice 3: the five places which answer "what gets a value" agree: semantics/initialize.rs, types.rs, ir/strings.rs, ir/bits.rs, java/areas.rs; the graph has no write to the constant; DAT001 and DAT003 for it.
P12 Slice 4: `01 T CONSTANT TYPEDEF.`, EXTERNAL, GLOBAL, each order of the clauses, with items below; `01 K CONSTANT AS 5.` of ISO and GnuCOBOL still a constant; in MF told.
P13 Slice 4: the words for `01 CONSTANT` name the table and REMOVE"CONSTANT", tried as written; below level 21 the name runs; no change for GC, whose list has the word.
P14 Slice 5: on the state after T1212: IN, INPUT, INOUT, OUT, OUTPUT, keyword parameters, a result, FOR, a cursor, WITH RECOMPILE, no parameter, an expression in its own parentheses `(1 + 2)`, `P (:A), :B`. The text sent through ODBC is the same with and without; dataflow in and out.
P15 told: design/mf-program-address.md, mf-names-of-programs.md, data-descriptions.md (guide and design), compatibility tables, "not yet" in DAT-637, 638, CALLS-1054, PGA-052, 134; en, zh, ja.
P16 (check) Slice 1: a name which goes on with `_` too: ADDRESS OF PROGRAM_X; and `'BINARY' ++ '_'`, `1.5E3`, `X"41"`, `B#101` still match.
P17 (check) Slice 5: `call_of` takes the parentheses off: `P(?)` without a space, `(?, ?)`, `(?), ?`, `(1 + 2)`, `() WITH RECOMPILE`.
P18 (design review 1, binding for the code) KGFILE-023 is a condition of the hand-over: golden full with the comparison to Java Koopa, and the rule with ALL 1,540 words over IBM, GC, Hitachi, RM and ISO 85, the case tables (free format) in GC and IBM too. The runs with all words so far are MF and Fujitsu; IBM and GC lacked 72 words, Hitachi, RM and ISO 85 have none. A tree which differs beyond the named rows goes back to the design.
P19 (design review 1, binding for the code) `CALL P CURSOR` and `CALL P :N, CURSOR` without parentheses: CURSOR is a parameter by dbesql.htm; as with parentheses today it is read as a name and sent. One row: both forms do the same; literals and 5 as parameters too.
P20 (design review 1, binding for the code) Matrix: the reasons of the lines for GC and IBM of `EVALUATE P WHEN Q` and `01 CONSTANT` belong to other lines (GC has no level 21).
