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

Added by the design review (2027-01-01):

P14 (return; could have been named before) No program that Java compiles today under HOST-NUMMOVE may end with "code too large". Two programs: a group `T OCCURS 1200` with `X PIC X(4)` and `Z PIC 9(4)`, `INITIALIZE G REPLACING ALPHANUMERIC BY S NUMERIC BY N`; and `X PIC X(4) OCCURS 2500` in LINKAGE, `REPLACING ALPHANUMERIC BY S`, S in WORKING-STORAGE. Rows for both, in three ways. (`~/.cobaltite/scratch-moved/T1272/review/`: `u.py`, `l.py`, `guards.log`)
P15 (return) The page of `TRUNC"ACU"` in the sentence of the design and in MDR-700 to 709 is one that says what it does.
P16 For the coder: whatever remembers that a sender was asked forgets it at a receiver that can be the same storage; MDR-715, 715c, and two parameters which the CALL gives the same item.
P17 For the coder: `moved.rs` with T1369: `is_comp_5` and `packed_number` exist once, `Traits` and `cut_number` ask them; `check_moved` keeps its name, `add_steps` and `move_to_screen` call only it.
P18 For the coder: HRLHLHPDF50C says "moves data", not MOVE; ACCEPTREFRESH (HRCDRHCDIR10) says "implicit MOVE" for USING. Name both pages for the screen.

Second round (81e9f26926): P14 and P15 answered; for the coder:

P19 The rule "once for each sender" was tried only with guards written into the Java of today by hand (`guards-once.log`), not in the IR. MDR-715 (all three), 716, 726, 727 and 728 are run first, in three ways; 728 in Java shows that `has_aliases` is asked, 727 that it does not ask too much.
P20 Every step takes senders out of `asked`, not only `Step::Move`: `Fill`, `Constant`, `Copy`, `Bits`, `Point`, `Object`; in Java the same operations.
