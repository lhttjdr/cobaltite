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
P19 (missed before) The question of the interpreter: which `Sql` does it get? The check of a block parses and describes its SQL (`run.rs:6276, 6489, 6535, 6612`). With `NoSql` a block `P_IN(:V:I); FOR R IN (SELECT ...)` is refused at the question, counts as returned, and V is blank again without a word (T1260/rev/loop.cbl).
P20 (missed before) Which host variables are BindKind::Text: VAR IS STRING of no characters to a parameter IN is -1405 today with PICX=CHARF too (T1260/rev/st.cbl); VAR IS VARCHAR, LONG VARCHAR. Each has its row, old and new.
P21 (missed before) Java: CALL with a value or an empty text for a parameter IN is refused by `calledBack`, after it ran; a block asks the parameter a second time in `keepEmpty`/`readsEmpty`. Which rows hold for a block only?

Code review, round 1 (rules-reviewer, by reading, nothing run). R = returns the code, B = binding for the commit.

P22 (R, claim) sql.md:425, en, zh, ja: "The interpreter of PL/SQL tells it itself. There such a VARRAW is USQ078 after the block": "There" now reads as the interpreter, where it is no longer so. Put the sentence of the interpreter after that of USQ078.
P23 (R, told) `joined` changes more than NULL and empty texts with the interpreter: a VARRAW whose length field is less than its data, to a parameter IN (stopped with USQ078, now keeps its data, `raw_kept`), and one item of USING for a parameter IN and one OUT of a BLOCK (stopped with USQ125, now the value of OUT, as PST-271). Neither has a row of the interpreter nor a line among the changed programs of sqlca.md (its VARRAW line is of a block with a host table). P10 asked for these points.
P24 (B) selfcheck/T1194-code.tsv, `told`: names sql.md as done; renew it with P22.
