# T1260 review points: a prepared CALL

Rule: a CALL in dynamic SQL is the CALL of EXEC SQL (6-16, 9-22). Written with the study, by its author; the checker adds to them.

P1 Interpreter without `connect`: is the CALL executed, shown by an error of the procedure (-20001) and by -6576, not only by an OUT value?
P2 EXECUTE USING, EXECUTE IMMEDIATE and OPEN USING each have a row, with interpreter, database, answers and Java.
P3 OUT, IN OUT, NULL with and without an indicator, a number, a text longer than its item: the same as the static CALL?
P4 `CALL F(:A) INTO :B`: two place-holders for USING and for DESCRIBE; does `bound_dynamic` still cut the INTO of a SELECT?
P5 `plsql = "mock"` with `connect`: the CALL stays with the database; static CALL goes to the answers. Is that said?
P6 A descriptor: is a CALL whose parameters are all IN still executed, and one with OUT refused before it runs?
P7 A host table: refused with a remedy which was run.
P8 Answers with `other-sql` only: which programs stop now, and does the guide give the answer to add?
P9 One host variable for two place-holders: USQ125 as for a block.
P10 Every place which asks `is_plsql_block` in Rust and Java: changed, or named with why not.
P11 Db2 and OpenESQL (`dynamic_call`, `sets`) are unchanged.
P12 Java: a parameter IN with a value is refused by `calledBack` today too; no program stops newly.
P13 (missed before) Java with a database, each row by itself: a PIC X with PICX=CHARF (the default) for OUT is refused by `refuseCharfGiven`, a parameter IN with a value and an OUT set to NULL over a value by `calledBack`. No row says "runs" or -1405 for these.
P14 (missed before) A descriptor and a CALL which does not compile (`CALL NOSUCH(:A)`, a wrong number of arguments, no EXECUTE right): SQLCODE of the database as today, and not the refusal "gives a value".
P15 (missed before) OPEN with a descriptor or an SQLDA is an EXECUTE too (11-25): every row of EXECUTE USING DESCRIPTOR has it.
P16 (missed before) Answers and a host table: `CALL P(:A)` USING :T:TI runs today with `other-sql`; what does it do afterwards, with an answer, with `sets` of `T(1)`, and without?
P17 (missed before) Kinds of the item: PICX=CHARF with a longer value (USQ051), VARYING, VAR RAW and VARRAW, DATE, LOB locator, PIC N, COMP-3, each as with the static CALL, or the reason.

Code review, round 1 (rules-reviewer, by reading, nothing run). R = returns the code, B = binding for the commit, D = doubt, one row in the pool settles it.

P18 (R, told) Answers, a descriptor or an SQLDA and only `other-sql`: ran with the SQLCODE of `other-sql`, now stops with "has no answer for" (PCN-018, PCN-034), also where all parameters are IN. databases.md tells it only for "host variables in USING"; its row of the descriptor gives a remedy which stops too (name the host variables). Table of refusals, table of changed programs, sql.md:41, design "Who is affected"; en, zh, ja. Remedy: an answer without `sets`.
P19 (R, claim) PLS-00363 of a literal: `CALL P(1, :A)`, first parameter OUT, :A IN, by a descriptor: refused with "gives the place-holder :A a value", which is untrue, and the SQLCODE of the database is lost, against PCN-032 and P14. The interpreter gives an SQLCODE there (parameters_of_call: NotCompiled). In Java also a CHARF at :A. `as_expression` / `mode_of` and `modeOf`: after IsAssigned ask the question with a variable for each bind; not compiled there: NotCompiled. A row for each way; the design says it otherwise and is corrected with it.
P20 (R, told) A prepared CALL which gives a VARYING (or VARCHAR of VAR) more than its length field had: ran with the value lost, now stops with USQ096; one item for two parameters OUT: USQ125. The guide says "the item has the value". Tell both with the remedy (move the declared length before; an item for each), and a row with the length field 0.
P21 (R, claim) Cursor variable of a strong type: design line 85 "does not compile as SYS_REFCURSOR" against docs/evidence/plsql.md:696 "a weak cursor variable and a strong one fit each other ... measured". One is untrue. If the first holds, Java stops `CALL P(:N, :CUR)` with a value in N after it ran (executeBlock, compiledKinds "Cursor": the third question fails too, NOT_COMPILED), where an OUT with a value ran before. Measure; a Java row with a weak and a strong cursor beside a value.
P22 (D) A function which only SQL has, in a CALL: `CALL P(DECODE(1, 1, 2), :A)`. PL/SQL has PLS-00204 for DECODE, DUMP, VSIZE (measured, plsql.md:167), so the question says NotCompiled; if the CALL of SQL takes it, a descriptor and Java stop after it ran. One row at Oracle.
P23 (B) can_ask: no test has two connections, one with the right and one without; Java's removal at CONNECT (Jdbc.connect) has none at all, as the probe keeps the answer itself.
P24 (B) Java: OUT set to NULL over a value stopped before and goes on now (PCN-028): not in the table of changed programs.
P25 (B) selfcheck/T1260-code.tsv still has PCN-012 as "unsettled, without a test"; the task file "all rows but PCN-012".

Code review, round 2 (rules-reviewer, by reading, nothing run). P26 to P27 were visible in round 1: missed before. R = returns the code, B = binding for the commit.

P26 (R, told, missed before) docs/using/input/interpreters.md:46 (en), docs/zh/using/input/interpreters.md:38, docs/ja/using/input/interpreters.md:39: "EXECUTE IMMEDIATE of a CALL of a unit which the program created is refused; call it in the block itself." A program-level `EXECUTE IMMEDIATE 'CALL P()'` with `plsql = "interpreter"` now runs P (PCN-010 of `a_prepared_call_by_the_interpreter_6_16_9_22`; databases.md:601), and line 39 of the same page says so. Only inside a block is it refused (design/procobol-calls-and-nulls.md:131); the sentence must say so in three languages, and design/plsql-interpreter-database.md:82 likewise.
P27 (R, told, missed before) docs/using/input/databases.md "A prepared CALL" (the DECODE bullet and the refusal rows for a descriptor and for a NULL text / short VARRAW; zh and ja the same): they quote the refusals without "with a database". With `plsql = "interpreter"` (with or without `connect`) `parameters_of_call` gives `NotCompiled` (design line 47), so the CALL runs and gives ORA-06550 PLS-00204 (SQLCODE -6550), not the quoted message: `CALL P(DECODE(1, 1, 2), :A)` with a descriptor under `plsql = "interpreter"`. Qualify the rows and the bullet as the compatibility row does ("where the database must tell its parameters"), or tell what the interpreter gives.
P28 (B) design/procobol-calls-and-nulls.md:63 "and for blocks in Java": a CALL in Java keeps its IN parameter too (line 54 of the same page, pcn-027, PCN-026).
P29 (B) selfcheck/T1260-code.tsv line 20 `cause` still says "this is the first hand-over of the code": after the return of round 1 it needs the common cause of P18 to P25 (guide and design sentences and a place of the same question not found by the search).
