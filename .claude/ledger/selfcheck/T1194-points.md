# T1194 review points: what a block returns

Rule: a host variable which a block only reads, or gives only to parameters IN, gets nothing: no blanks (4-8), no ORA-01405 (14-30). Written with the study, by its author; the checker adds to them.

P1 Each cell of the matrix marked WRONG or -1405 has a row, with the item, the indicator and SQLCODE, in each way that runs it.
P2 The question is answered in one place (`raw_reads` and what it calls), for the interpreter and for the database; no second rule in `give_back` or `null_into`.
P3 The three states of the item sent: NULL by the indicator, all blanks with PICX=VARCHAR2, length 0 of a VARYING; each with an indicator and without.
P4 IN, OUT, IN OUT, assignment, SELECT INTO, a function's argument, DBMS_OUTPUT, a packaged and an overloaded procedure, a default parameter, named notation.
P5 One variable at two places: IN and IN, IN and IN OUT, read and assigned; what USQ125 says stays.
P6 A branch which is not executed: `IF FALSE THEN P_IO(:V:I)`: does the interpreter answer by the text or by what ran? The database answers by the text; both must agree or the row says why.
P7 A block which ends with an exception, handled inside or not: what is returned then.
P8 Elements of a host table: one NULL and one not; ARRAYLEN; an element behind the last one given back.
P9 ORA-01405 still comes where a NULL is returned without an indicator: OUT, IN OUT, `:V := NULL`, NULL function result.
P10 USQ034, USQ056, USQ068, USQ078 and UPL002 give the same results as before for blocks which do write.
P11 Database: the extra question is asked only for an empty or NULL text given to a call; its error is no error of the program.
P12 Java has the same change as Rust and the same row; the Java string for an empty text is not null.
P13 PICX=CHARF, VAR IS VARCHAR2, CHAR, STRING, PIC N and numbers: unchanged, one row each or the reason.
P14 No sentence claims that Oracle Database Free proves what SQLLIB does; the reading is told as ours.
P15 Guide sqlca.md (NULL in host variables) and design line 69 no longer say that with the interpreter an argument counts as returned, in en, zh and ja; the change of -1405 has who, old, new and what to do.
P16 The prepared CALL which gives nothing back is not hidden by this change: its own task, or its own rows.
P17 With an indicator of 0 an empty text to a parameter IN leaves it 0 (page 6-2 can be read otherwise): is it told as ours?
P18 An inner block of EXECUTE IMMEDIATE does not overwrite the answer of the outer one.
