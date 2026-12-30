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
