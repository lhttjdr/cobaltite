# T1175 review points: EXEC SQL and host variables from REPLACING or REPLACE

Written with studies/T1175.md, before a design. R, E, D and V are its programs.

P1 Is it asked of EVERY word from `EXEC` to `END-EXEC`, not only of the first? R2, R3 (EXEC or EXEC SQL by REPLACING), R6 (`COPY TAB.` inside a block of the program), R7 (END-EXEC by REPLACING), R17 (COPY in a PL/SQL block).
P2 Every kind of block: SELECT, DECLARE CURSOR, BEGIN/END DECLARE SECTION (R9: are the items then declared?), WHENEVER (R10), VAR, EXEC ORACLE OPTION (R11), TOOLS, IAF, and INCLUDE by REPLACING (R8, today "something is missing here").
P3 One place: `compiler_directives.rs:424` (lines), `replaced_in_sql` and `CopyStatements` answer the same question. Which one decides, and is a program with two of the causes told once, with the right one?
P4 E3: REPLACE makes the block over a word of a copybook. Is it refused at every level, as PHC-052 for an entry, and no longer run by `USR013=unguaranteed`? E1 and E2 stay `USR013`.
P5 D1, D2, D3: REPLACE writes PIC, the name or only the VALUE of the program's own entry of P. Which code, which text; does `unguaranteed` keep the result; is VALUE treated as in USQ140? D6: the same with USAGE and COMP5=YES.
P6 The valid ones run, each with a row: R12 (literal), R14 (nothing matches), R19, R20, E4, V1, D4, V2, `EXEC SQL LOB COPY`, `COPY` in an SQL literal, a comment in the pseudo-text.
P7 Is the message true for each form (T1165 returned for this)? "EXEC SQL in a copybook" is false for R1, whose block stands in the program. It names the COPY or REPLACE, and its way out is tried as told: written out, and as a member, in run, compiled and Java.
P8 Does the design say what the pages leave open (EXEC SQL in a pseudo-text) and that the refusal rests on "Copy statements are not parsed"? Do USR013 and both evidence pages have bugs 706521, 903909 and 7288085, and does `searched` name only what was searched?
P9 Only Pro*COBOL and COBSQL: R1 with OpenESQL and Db2 runs as before; CICS and DL/I untouched; MF, IBM and GC alike. R1 in a member of INCLUDE (R16) and in a nested COPY is refused.
P10 run, compile, java, check, lint and `check --json --for` tell it once, before anything runs or is written; guide (en, zh, ja) and other-results.md have old, new and way out for blocks and for entries.
