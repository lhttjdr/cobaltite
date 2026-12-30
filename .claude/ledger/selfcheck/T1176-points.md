# T1176 review points: words of a block which the preprocessor takes for its own

Programs: `~/.cobaltite/scratch-moved/T1176` (`g.py`, `r.py`, `r2.py`), run with the main binary of 29 December. `CopyInclude::nxt1` (copy_include.rs) takes any word COPY, wherever it stands, up to the next period; it does not know blocks.

P1 LOB COPY as the guide has it: `EXEC SQL [AT [:]db] LOB COPY :amt FROM :src [AT :src_offset] TO :dst [AT :dst_offset] END-EXEC` (26, 13.4.4; 10.2, 13-9), on one line, with COPY first on its line, with AT: is it understood with `--preprocess` as without, and does it run (tests in oracle.rs)?
P2 The word COPY as a name: `SELECT COPY INTO`, `FROM COPY WHERE K=1`, `FROM COPY END-EXEC.` (today "Missing copybook END-EXEC"), `T.COPY` and `:COPY-X` (fine today). Is each decided by one rule, or only LOB?
P3 The worst case: the text up to the next period is taken with it: `EXEC SQL … COPY … END-EXEC` without a period and then a real `COPY SHOW.`. Today that COPY is not done and the program is refused with a false reason ("the text which COPY REPLACING or REPLACE makes must have no COPY"). Is it done now? The end of a COPY in a block is END-EXEC or the period, whichever comes first.
P4 What tells a real COPY: `COPY TAB.` parses as a copyStatement and has its period before END-EXEC. T1175 refuses it (PHC-072, also empty, in PL/SQL, missing copybook, REPLACING). `FROM COPY T.` followed by END-EXEC fits both readings: which one, by which page, and is it told?
P5 `COPY TAB` without a period before END-EXEC: "Could not parse" and the program runs today, with COPY sent as SQL. Refused, or SQL text? With a message either way.
P6 Per precompiler and block: Pro*COBOL and COBSQL refuse a real COPY; OpenESQL and Db2 carry it out (runs today, PHC-086): it must stay so, while LOB COPY and names are theirs too. EXEC CICS, DLI, ORACLE, TOOLS, IAF: each has a row, `EXEC CICS … COPY T2` is told "Could not parse" today.
P7 The other words, each tried inside a block, in MF, IBM and GC: REPLACE (function, CREATE OR REPLACE, and `REPLACE ==A== BY ==B==.`), INCLUDE, SKIP LOCKED also first on its line, SKIP1, EJECT, TITLE as a column alone on its line (is the word lost from the SQL sent? `check` says nothing either way), ++INCLUDE and -INC (real ones: refused as COPY by T1175?).
P8 Who else looks for the word COPY: replace.rs, old_copy.rs, level_78.rs, left.rs, compiler_directives.rs, formatter, `--project` copybook lists and the graph. A row for a program where LOB COPY must not appear as a missing copybook; PHC-088 becomes a row which runs.

## Unit review round 2, 2026-12-30 13:15 (a50c87d264b59912c, RETURN; no wrong result)
U1 Pages: source_cases.json 104d-h still HRDBRHESQL0J; 104a, b (OpenESQL) cite Db2, 104c, n, q cite Oracle; SC27-8845-02 COPY is p. 288 (not 287); 104m: the coprocessor only.
U2 The remedy in procobol-options.md:418 (en, zh, ja) fails with Pro*COBOL (the next refusal, PHC-072) and `-I` alone changes nothing without --preprocess: Pro*COBOL: text in the block or EXEC SQL INCLUDE; OpenESQL: --preprocess with -I. other-results.md the same.
U3 `yes` without a comparison: PHC-108 (compiled, java; answer `SELECT N ...`), 101n (`EXECUTE ...`), 100 (LOB COPY never executed; Oracle with --preprocess for run only).
U4 No row or control: Entries in compiler_directives.rs; `-- END-EXEC` then -INC; REPLACE in a SQL comment; COPY in free format; copy_left_in_block for CICS and DLI; switch 4 off turned nothing red: run it again with the new answers.
U5 OpenESQL: the web search (PM does it now).
