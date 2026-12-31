# T1272 review points: slice 1, INITIALIZE, SOURCE, screen FROM and ACCEPT FROM DATE store as MOVE does

Study: `studies/T1272.md`, section "Checked". The danger: a program that runs today stops for another reason than the page's, or Java keeps the old way.

P1 INITIALIZE BY an item goes through `move_checked` (`initialize.rs`, `Step::Move`): is the guard asked once for each receiver, with held subscripts (`X(I)` BY `S(I)`, I inside the group)?
P2 INITIALIZE BY a literal with TRUNC"ACU": is the cut made in `initial` (`strings.rs:675`)? `INITIALIZE G REPLACING NUMERIC DATA BY 1234567` with OCCURS DEPENDING ON runs today and must run, cut, in run, compiled and Java. By `initialize_by_moves` it is refused.
P3 The literal cut by P2 equals MOVE of the same literal: negative, with decimals, into S9(3)V9 COMP-5, unsigned, and through a group with a table; COMP, BINARY and COMP-X beside it are not cut.
P4 HOST-NUMMOVE, 1a2b and spaces in 9(4): INITIALIZE ALPHANUMERIC BY S, SOURCE S and screen FROM S into X stop with the words of MOVE; into 9(4) and ZZZ9, which stopped with error 163, the row says which words now.
P5 What must go on under HOST-NUMMOVE: valid numbers, `S(1:2)`, PAGE-COUNTER, SUM, control items in a CONTROL FOOTING, a group as SOURCE, GROUP INDICATE where the item is not printed.
P6 `$SET HOST-NUMMOVE` behind the REPORT SECTION does not count for SOURCE, before it does; for a screen the place is the DISPLAY or ACCEPT statement (`check_moved(&from, s)`): does the design say so, with a row for each?
P7 ACCEPT FROM DATE, DATE YYYYMMDD, DAY, DAY YYYYDDD, DAY-OF-WEEK, TIME into S9(5) COMP-5, also subscripted: the expected value is computed from a second ACCEPT into 9(8), not from our output, and does not fail at midnight. Is only `Input::clock()` changed, not a typed line or INDD?
P8 Java: does INITIALIZE call `host_num_move_guard` and declare the packed number, does `accept` take `Accept` followed by `Move`, and is no other `Operation::Fail` of INITIALIZE skipped without a word?
P9 Java: the stop at SOURCE has no `file:line:column` (`reports.rs:208`), run and compiled have it: corrected, or a row and a line in `differences.tsv`?
P10 SPZERO with HOST-NUMMOVE in each of the three statements: the second refusal of `check_moved` has a row (run only).
P11 ACCEPT of a screen with ACCEPTREFRESH and USING takes `move_to_screen` too: is it driven with 1a2b?
P12 The guide (en, zh, ja) names who stops: ENTCOBOL, OS390 and COBOL370, alphanumeric receivers; not "reports over blank numeric fields", which stopped before in 9 and Z. Its example runs. `option-effects.md:771, 863` and `other-results.md` say the same, and PERFORM VARYING FROM is told as not cut, after the web search.
P13 `results_of_run`: which programs change, each with its line? The trial had 11 IBM programs with COPY go from "refused" to "stopped" (`~/.cobaltite/scratch-moved/T1272/fc/mine.txt`): explained, not left out.
