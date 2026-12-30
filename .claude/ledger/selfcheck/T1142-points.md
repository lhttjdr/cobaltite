# T1142 slice 1 review points: CALL in a function of the user (Micro Focus)

Rule: the statement CALL is taken in a function; nothing else of the gate opens. From studies/T1142.md, section 4, before design and code. Decision 1 there (RETURN-CODE) comes first.

P1 What can the function reach now? `COMPUTE Z = E + F (X)` with E EXTERNAL, changed by the program which F calls; E whose address a program called earlier kept; E in the subscript of a receiver, `MOVE F (X) TO T (E)`. Refused or right, never the old or new value without a word. The same through two CALLs, and with the name in an item.
P2 Is the condition of P1 no wider: a function without CALL beside an EXTERNAL item runs as today (row), and `COMPUTE E = F (X)`, only stored into, runs.
P3 (decided: refused only in the run, at the second activation; a path not taken runs) Reached again: F calls S by a literal, S refers to F (104); through G; S in a unit contained in another program; by an item (103); by a pointer from SET TO ENTRY. Before the run, or at the second activation, with nothing of the second one executed. Same words in run and compiled. A program which only could reach F on a path not taken: which of the two?
P4 RETURN-CODE: set by the called program to 4; to the value the caller has; the caller has 4 before and F's CALL gives 0; the CALL on a path not taken while the caller has 4 (must run); CALL ... RETURNING; the second activation, whose register still has the last value. "Set" is asked, not only "differs".
P5 Passing on: a parameter of F, a part of it `P (2:3)`, and the returning item R to the program by reference. R is set only by it: no UCA081. R passed and not set: UCA081 stays. BY CONTENT R before it has a value.
P6 Forms of CALL: ON EXCEPTION and NOT ON EXCEPTION with a missing program, BY VALUE, a routine `CBL_…`, a program in another source, `STOP RUN` in the called program, a call convention. Is each one a row, or refused by name? CANCEL stays refused.
P7 The slice-1 checks for parts and tables (MUF-290, 299) are for F only: can the called program go beyond the argument (`Q (1:N)`, longer description), and is a neighbour in the record then an operand which is reached?
P8 `check --for run,compile` says what run says, at the same line; Java still names the function and writes nothing (089). Graph: the edge starts at the statement in the function; `user-function` in `unknown` of the caller stays true.
P9 Gate row MUF-274 loses CALL and keeps the others; guide (en, zh, ja) loses CALL in "What is not there yet" and gains a tested example; `execution.md` and the compatibility README say the same.
P10 The example runs in the program form of most users: F calls a helper, the program uses `MOVE F (X) TO Z`; at VC 2.3 U2 and 12.0.
P11 The level 01 behind an argument: `COMPUTE Z = B + F (A)` with B behind A, where F gives P to a program whose LINKAGE item is longer. Refused, also if that program is in another source or its name in an item.
P12 "Can CALL" through another function: F has no CALL but refers to G, which has one; `E + F (X)` with E EXTERNAL is refused.
P13 An item which was passed BY REFERENCE elsewhere in the caller (to a program of another source file, which keeps its address by a pointer or STICKY-LINKAGE) beside F: refused. One which is never passed nor addressed: runs.
P14 R passed BY REFERENCE before it has a value, and the program called sets it: refused at the CALL with the remedy MOVE to R first, which runs (decided). Never let through with the mark dropped before the CALL (`call_forgotten`): then a program which does not set R gives a result without a word.
P15 The register of F left over: first activation gets 4 from its CALL with 4 in the caller, then the caller has 0 and the second activation calls nothing: runs. STOP RUN in F without a CALL keeps the status of today, 0.
P16 (review 1) Registers beside F in a unit which can be called again: LINAGE-COUNTER, JSON-CODE and each other register which can be an operand, not only RETURN-CODE and an index. Refused by rule 4, each a row.
P17 (review 1) F calls, but passes none of its parameters (own items, or BY CONTENT): is B behind the argument reached? One answer in the page, and a row.
P18 (review 1) The register of the unit with the reference has a number which is not told (failed CBL_ routine before, UCA053 / UCA051), and F has the mark: what is compared? A row.
