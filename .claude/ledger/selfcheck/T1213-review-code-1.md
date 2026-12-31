# T1213, code round 1 (staged on 83f15aaea = T1213-logs/code-written.patch, checked identical): RETURN, for three points

Read: the stage, CopyStatement and Level78, preprocessing/debugging.rs, both parsers, semantics, ir, cli, the tests and programs, the guide in en, zh and ja. The worktree files of design/ were changed by the designer meanwhile: judged is what is staged. The branch was not compiled or run by me. "Today" below was run with target/debug/cobaltite of main (12:41); "the branch" is by reading. Programs: ~/.cobaltite/scratch-moved/T1213/review-code. G1 to G4 are not judged.

## Holds the run

1. **A comment of SQL in column 8 of a debugging line stops a program which is accepted today, with an untrue cause.** crates/cobaltite-parser/src/preprocessing/debugging.rs, `Finder::see`, the arm `true if self.at == At::Space || text.starts_with("*>")`.
   Clause, `D    DISPLAY "D"`, then in EXEC SQL a line `D-- a note` (b1.cbl) or `D/* note */` (b2.cbl), or a hint `D--+ ...` (n1.cbl). `ir` of main takes them (MF, status 0; b2 also IBM, GC, RM). In the branch SqlComments makes the text a comment with no space before it, so it counts as a line that was lost: W2, "REPLACE or COPY REPLACING makes WITH DEBUGGING MODE", in MF, IBM, ISO and RM. The clause is written in the source; the remedy cannot help.
   With a space behind the D it is right (b3.cbl), and so is a line inside an open `/*`: only the line which begins the comment is missed.
   Untrue with it: the `valid` line "a line of a comment of SQL is no misread line" of T1213-code.tsv, and "nor is one which has only ... a line of an SQL comment" of the design. The test only_a_comment_on_the_line has the space in its first line.
   Kind: valid, claim. Rows for `--`, `/*` and `--+` in column 8.

2. **The rest of the line behind a COPY is seen before the copybook, and then a second time.** crates/cobaltite-cobol/src/sources/debugging_mode.rs, `nxt1`. CopyInclude reads the whole line (`get_line`), then puts what is behind the statement back on the bottom of the stack (`handle_copy_statement`), so those tokens pass the stage twice.
   `COPY BODY. END PROGRAM M.` on one line, BODY with a debugging line (g1.cbl, g2.cbl; free format g4.cbl; `EXEC SQL INCLUDE BODY END-EXEC. END PROGRAM M.` g3.cbl). Today: D, B (g1, g2 in MF, IBM, ISO 1985; g3, g4 in MF). In the branch END PROGRAM ends the clause before BODY is read: its lines are comments, W2 with the untrue cause again.
   From the same cause PROGRAM-ID or END PROGRAM behind a COPY is counted twice in `same`: the clause can end too early or never.
   The sentence of the design "nothing which runs is lost by a mistake here" is not true for it.
   Kind: reader (who else hands tokens back below the stage), valid. A row for COPY and one for INCLUDE.

3. **Comment-entries: a result which changes and is not told.** The stage leaves out the words of comment-entries, the old one did not. `AUTHOR. ME.` and behind it ENVIRONMENT DIVISION, CONFIGURATION SECTION and the clause from column 12 on (a1.cbl), or REMARKS and the clause (c1.cbl).
   Today GC and RM show D, M; in the branch M. MF, IBM and ISO 1985 refuse both today and will show M. cobc 3.2 shows M for both (-std=default, ibm, rm, mf), so the new result is right for GnuCOBOL.
   Missing: the line in other-results.md (en, zh, ja), the line in "What changes for a program" of the design, and a row with its program (GC with the measurement, RM, MF). Nothing tests this condition; names_of_the_program and the `control` lines do not have it.
   Kind: told, control.

## Binding for the commit, does not hold the run

4. Speed: `debugging_lines` in semantics/src/build.rs calls `unread_clause(&unit)` for each method, OBJECT and FACTORY, with the unit of the class: the whole class is walked once for each method, also in files without a debugging line, and `Tree::children` copies the list of each node. Take it from the class, as `misread` is taken. Then time `check` on a large file without the clause, before and after: the stage now puts together the words of every file, and no log has a figure.
5. If `END PROGRAM.` without a name leaves the clause of a first program on, a second one with its own clause ends rightly and a third has a debugging line, W4 (`rfind`) points to the second one, where nothing is wrong. Refused today too. Goes with G2.
6. No row has $IF or >>IF around the clause, or around debugging lines. By reading it is right: a branch left out is one comment without an indicator, which neither the stage nor `Finder` counts. e1.cbl gives D1, D3, M with DBG(1) and M with DBG(2) today. Make it a row.

## Answered

- P1, P2: one stage in both chains; Text, Analysis and Execution are set as the design says; messages still ask `executing`. Sample of the self-check: the makers of ParserConfig and ParseOptions, complete.
- Sample: is_blank_text, complete; the uses left are about words.
- P3, P4, P21, P27 to P29: by reading right. A name of several tokens, or with a character which is no letter, is cut alike in PROGRAM-ID and END PROGRAM, so the count stays even.
- P5, P22, P24: right but for point 2. Columns 1 to 6 and 73 to 80 end a word and are no text.
- P6, P8, P19, P25: T1 to T3 are told by check, lint, the graph and the editor.
- P12: parse, query, batch, dialects and format do not get the stage.
- P13: right but for point 1.
- P15, LSP: the parse which is kept compares the tags of the tokens, so a changed clause renews the units behind it.
- Level78 with CopyStatement: compared branch by branch with the old one, the same.
- Copybook without a line end at its end: the end of the COPY line follows it, so the clause is on in time (by reading; f1.cbl shows D, E today).
- Guide: en, zh and ja say the same; missing is point 3. Cargo.lock needs no change (cobaltite-parser was a dev-dependency). No comparison with a vendor compiler.
