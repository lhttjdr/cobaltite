# T1323: points of the review (feasibility-checker, from the study and its section 9)

P1 REPLACE then REPLACE, then REPLACE OFF, three on a line, one over several lines (`r/r_1line`, `r_off_1line`, `feas/three`, `multi`): done in MF, IBM and GC, with the second one's operands unchanged by the first?
P2 `REPLACE …. END PROGRAM T.` on one line (`feas/endsame2.cbl`, MF): does REPLACE end there (`wxyz`, not `oops`), in run, compiled and Java?
P3 `REPLACE …. EXEC SQL` and `CREATE OR REPLACE …` on the next line (`feas/execsame.cbl`): no "Could not parse REPLACE VIEW"?
P4 `REPLACE` in columns 73 to 79 at the end of a line, behind an entry (`feas/id73n.cbl`) and behind a REPLACE (`id73rn.cbl`): no message and nothing changed? Does `Replace` ask for PROGRAM_TEXT_AREA?
P5 Is a second REPLACE which runs past column 72 (`feas/past72.cbl`) cut as before, and one which ends in column 72 (`col72`) done?
P6 `REPLACE ….REPLACE …` without a space (`feas/nospace.cbl`): is it decided per dialect, with page (HRLHLHCOMP03 wants a space) or measurement (cobc takes it), and has it a row?
P7 A REPLACE which is refused, then a valid one (`feas/refthen.cbl`): one message, for the first, and the program still stops?
P8 INCLUDE not done (missing, recursive, name not understood, SQLDA), then INCLUDE B: are the items of B there in check, and B in the graph and in find copybooks? Is COPY behind it done too?
P9 Is the order of the text kept when INCLUDE B behind a missing one has text behind it (`feas/incorder.cbl`: B before A1)?
P10 A comment-entry behind REPLACE on the line (`feas/cmt.cbl`), and REPLACE in a comment-entry (RPL-010): as before?
P11 Does the program still refuse a REPLACE which the text of a replacement makes (RPL-008, CPR-042), and is that reason in `parser.rs:766` told only there?
P12 The last line without a line end, and a copybook whose last line has none (`feas/cpnonl.cbl`): done, and nothing lost or read twice?
P13 Is each word of the rest counted once by `block`, `places` and `DebuggingMode` (a debugging line with two REPLACE)?
P14 Golden full once, since the preprocessor changes: are the counts those of main?
P15 (design review) Has every dialect of `DIALECTS` which gets `replace_ends_with_unit() == true` its page and row, ILE and TANDEM too? ILE has two pages which differ (7.5, p. 18 and p. 562).
P16 (design review) A header of a comment-entry behind REPLACE where a word stands before REPLACE on the line (`PROGRAM-ID. T. REPLACE …. AUTHOR. ME. REPLACE OFF.`): does it still run? `Places::on_line` is not reset by putting the rest back.
P17 (for the coder) The Tests list of the design ends at RPL-089: RPL-090 and 091 (check) and RPL-092 and 093 (source_cases; 093 has two programs) need their tests too. Is `begins_line` called on both `Places`, of `Replace` and of its `Block`, done and refused alike?
P18 (code review, 2027-01-01) One REPLACE with the header of a comment-entry behind it on its line, and a REPLACE in the comment on the next line in area B (`REPLACE OFF. AUTHOR. ME.` / `    REPLACE =="abcd"== BY =="zzzz"==.`): with Micro Focus too it was done (zzzz) and is a comment now (abcd). Is it told in the guide and other-results (en, zh, ja) and in the design's table, with a row?
