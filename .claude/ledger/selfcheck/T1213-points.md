# T1213 review points: debugging lines read alike by all commands

Study: `studies/T1213.md`. Programs: `~/.cobaltite/scratch-moved/T1213/p`. The danger: a false finding goes and another comes, or a line is lost without a word.

P1 One rule, one place: do run, compiled, Java, check, lint, uses, flow, layout, graph, export, find, LSP and desktop take the lines from the same source stage? Name each caller of `ParserConfig` and `ParseOptions` and what it sets.
P2 The new switch is not `executing`: no message of check changes from warning to error, and COPY without `--preprocess` is told as before.
P3 Two programs in one file, only the first with the clause: MF, IBM and ISO comments in the second (HRLHLHPDF203), GC text (cobc 3.2). In run, compiled and Java, not only in check. FUNCTION-ID, CLASS-ID and METHOD-ID as the unit that ends.
P4 Contained program: under the clause of the outer one text; after its END PROGRAM the outer program goes on with text. A contained program with a clause of its own (MF): the outer one stays without.
P5 The end of a program is found before COPY. What if END PROGRAM or PROGRAM-ID stands in a copybook, in a comment, in a literal or on a D line?
P6 The clause in a copybook: read (`--preprocess`, `expand = true`) and not read. Where it is not read, is it told that the D lines are not known, in check and in the graph?
P7 The clause made by REPLACE, and a D line before the clause: run refuses today. What do check, lint and the graph say, and is the message true?
P8 Hitachi: the clause is only a note (3021-3-602-50, PDF page 784). No text by the clause.
P9 Without the clause nothing changes: wrong syntax on a D line, COPY on a D line (no line of the copybook), a missing copybook on a D line.
P10 With the clause wrong syntax on a D line is told by check as by run, with the place of the D line.
P11 Fixed, free (`D` and a space in column 1), variable, `$SET SOURCEFORMAT` in the middle, `>>D`, lower-case `d`, tabs before column 7.
P12 `format` leaves D lines as they are, and does not join them with the lines around, with the clause too. `parse`, `query`, `batch` and golden give the same bytes as before.
P13 EXEC SQL: a D line inside a statement, a whole statement on D lines, EXEC SQL INCLUDE on a D line, with and without the clause: graph and lint see what `ir` has.
P14 The graph of `a.cbl` has ADD, PERFORM, the edge to P1 and the uses of X; no FLW001; no DAT rule about N told falsely. Ids of the statements after a D line: is the change told in the export guide?
P15 `--base`: a unit with the clause written by the older version is written anew.
P16 OLC-082: the exception in `source_cases.rs` is gone, not moved. STR-057 and CPR-016 to 019 have their columns for check and graph filled by a run.
P17 Suppression comments and `cobaltite-lint: allow` on or beside a D line; coverage counts of D lines in run and in the report.
P18 USE FOR DEBUGGING without the clause stays what it is here; it is not made worse.
P19 A copybook with D lines checked alone: no false problem, and not silent.
P20 Guide in en, zh, ja: who gets new findings or another exit status, and why.
P21 Sibling contained programs, the first with the clause, the second without (`check/sib.cbl`): comments in the second. Only the contained program has the clause, the outer one with and without D lines (`m_inner`, `inner_only.cbl`): run, compiled and Java execute it; `ir/src/debugging.rs:97` no longer counts lines of contained programs.
P22 (design review 1) The stage counts words before COPY and REPLACE: END PROGRAM, PROGRAM-ID and WITH DEBUGGING MODE inside pseudo-text of REPLACE or COPY REPLACING, behind the clause, before it, and in the SOURCE-COMPUTER paragraph. `pseudo_end.cbl` runs today in MF and IBM (run, compiled, Java: D, M) and must go on running.
P23 (design review 1) REPLACE or COPY REPLACING takes the clause away (`rm_clause.cbl`, `repl_copy.cbl`): valid for IBM and ISO; is the message true and does its remedy work? cobc 3.2 shows D, M.
P24 (design review 1) The token before CLASS-ID, METHOD-ID, FUNCTION-ID: a comment line, an inline comment, $SET, columns 1 to 6 and 73 to 80 between the period and the word.
P25 (design review 1) The COPY which was not read stands in the program around, or for GnuCOBOL in a program before: are the lines of the contained program told as unknown (`outer_unread.cbl`)?
P26 (design review 1) The reason of an empty cell holds for its way: "run refuses CALL" and "is not executed" say nothing about check, lint and graph.
Programs of the review: `~/.cobaltite/scratch-moved/T1213/review`.
P27 (design review 2) A contained program with the name of the owner of the clause (`review/s.cbl`, runs today: DJ, J): its END PROGRAM must not end the clause (HRLHLHPDF102 pairs END markers of one name).
P28 (design review 2) PROGRAM-ID, CLASS-ID without the period behind it (the grammar has it optional), END CLASS without a name, and an owner which is a class or function: is the name found, and does the text of W4 name the right words?
P29 (design review 3, binding for the code) END without a name ends the clause only for CLASS, INTERFACE and METHOD, which cannot stand in one of their own kind. `END PROGRAM.` without a name leaves it on, as it can be that of a contained program (`review/nn.cbl`: M with the clause, I ended by `END PROGRAM.`, J with a D line; run shows DJ, J today in MF, IBM, ISO 1985, and must go on). A row for it.
P30 (code review 1) A comment of SQL which begins in column 8 of a debugging line (`D-- x`, `D/* x */`, `D--+ x`), with the clause: no lost line, so nothing is refused.
P31 (code review 1) What stands behind COPY or EXEC SQL INCLUDE on the same line passes the stage before the copybook and again after it: END PROGRAM and PROGRAM-ID there count once, and behind the lines of the copybook.
P32 (code review 1) The clause inside a comment-entry (also ENVIRONMENT DIVISION in area B behind AUTHOR): GC and RM change their result; told in the guide, with a row.
P33 (code review 3, missed before) RM/COBOL: "RM/COBOL allows debugging lines anywhere; debugging lines before the OBJECT-COMPUTER paragraph will be compiled only if the D Compile Command Option ... is specified" (RM/COBOL 12 Language Reference, pp. 31, 32). So a line before the clause is a comment there and the program runs (DBL-052 refuses it, W1 with a false reason); and a line between the clause and OBJECT-COMPUTER is a comment too, which the stage takes for text. A row for each, in run, compiled, check, lint and graph.
P34 (code review 3, missed before) What the guide, the design and Affected say of RM/COBOL programs behind one with the clause: did these lines ever run? CALL is refused there at every level (URR042), so a second program of a file is never executed; main shows D1 for two programs and D1, 1 for DBL-062.
P35 (code review 3) Each `yes` of DBL-070 to 072, 075 and 082: does the test call that way? `ir` is not `run`.
P36 (design review 4) RM/COBOL, the look ahead of step 5: an ordinary line with COPY or REPLACE between the debugging line and an OBJECT-COMPUTER paragraph which is in the source (`review4/ordrep.cbl`, `ordcopy.cbl`: valid by p. 48, run right on main): is the line a comment, and the program not refused with W5, whose words "comes from a copybook or REPLACE" are false there? Also paragraphs in another order, which the grammar takes (`special.cbl`, `order.cbl`), and OBJECT-COMPUTER which REPLACE takes away (`taken.cbl`).
P37 (design review 4) W5 and the paragraph from a copybook in the copybook of the COPY on that line (`review4/nested.cbl`, D 1 on main): it is the paragraph itself, as in DBL-121.
P38 (design review 4, missed before) ISO 1985: "After all COPY and REPLACE statements have been processed" a debugging line is a comment (X3.23-1985, VI-141), and "Under the rules of third Standard COBOL, the REPLACING phrase is executed" without the clause (XVII-59, 60). `review4/norep.cbl` (D REPLACE, no clause) shows 1 without a word; `xyz.cbl` (COPY XYZ / D REPLACING) is refused. A row for each, also for IBM.
P39 (design review 4) Is a clause which REPLACE makes or takes away valid for RM/COBOL (rows 051, 064, 067, 085, 118, 123, Known limits) or not told by its pages (Decisions)? One answer, with the page.
Programs of the review: `~/.cobaltite/scratch-moved/T1213/review4`.
P40 (code review 4) W3 for a statement which was carried out is said of COPY, REPLACE and EXEC SQL INCLUDE (guide, design), and stops programs which run on main. Is there a program for each of the three, from column 8 too, in run, compiled, Java, check and graph? DBL-122 and 123 have COPY from column 12 alone.
P41 (code review 5) The new node execSqlIncludeStatement of an INCLUDE on a debugging line, with the clause in force: who takes it for a statement of the program? Each reader which names copyStatement and not this one, or asks only for exec...Statement: user_functions.rs (statements_of), sections.rs (ways_from), lower.rs (area_check), dialects.rs (NOT_KEYWORDS). A row for each which can be reached: the FUNCTION-ID program /home/demo/tmp/T1213-review/fun.cbl shows 7 on main in MF.
P42 (code review 5) DBL-142: is `C / M` what the pages give? DBL-123, the same with COPY, has M, and by the cited pages the line is a comment once the clause is away.
