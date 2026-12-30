# T1142 slice 1 review points: CALL in a function of the user (Micro Focus)

Rule: the statement CALL is taken in a function; nothing else of the gate opens. From studies/T1142.md, section 4, before design and code. Decision 1 there (RETURN-CODE) comes first.

P1 What can the function reach now? `COMPUTE Z = E + F (X)` with E EXTERNAL, changed by the program which F calls; E whose address a program called earlier kept; E in the subscript of a receiver, `MOVE F (X) TO T (E)`. Refused or right, never the old or new value without a word. The same through two CALLs, and with the name in an item.
P2 Is the condition of P1 no wider: a function without CALL beside an EXTERNAL item runs as today (row), and `COMPUTE E = F (X)`, only stored into, runs.
P3 Reached again: F calls S by a literal, S refers to F (104); through G; S in a unit contained in another program; by an item (103); by a pointer from SET TO ENTRY. Before the run, or at the second activation, with nothing of the second one executed. Same words in run and compiled. A program which only could reach F on a path not taken: which of the two?
P4 RETURN-CODE: set by the called program to 4; to the value the caller has; the caller has 4 before and F's CALL gives 0; the CALL on a path not taken while the caller has 4 (must run); CALL ... RETURNING; the second activation, whose register still has the last value. "Set" is asked, not only "differs".
P5 Passing on: a parameter of F, a part of it `P (2:3)`, and the returning item R to the program by reference. R is set only by it: no UCA081. R passed and not set: UCA081 stays. BY CONTENT R before it has a value.
P6 Forms of CALL: ON EXCEPTION and NOT ON EXCEPTION with a missing program, BY VALUE, a routine `CBL_…`, a program in another source, `STOP RUN` in the called program, a call convention. Is each one a row, or refused by name? CANCEL stays refused.
P7 The slice-1 checks for parts and tables (MUF-290, 299) are for F only: can the called program go beyond the argument (`Q (1:N)`, longer description), and is a neighbour in the record then an operand which is reached?
P8 `check --for run,compile` says what run says, at the same line; Java still names the function and writes nothing (089). Graph: the edge starts at the statement in the function; `user-function` in `unknown` of the caller stays true.
P9 Gate row MUF-274 loses CALL and keeps the others; guide (en, zh, ja) loses CALL in "What is not there yet" and gains a tested example; `execution.md` and the compatibility README say the same.
P10 The example runs in the program form of most users: F calls a helper, the program uses `MOVE F (X) TO Z`; at VC 2.3 U2 and 12.0.
