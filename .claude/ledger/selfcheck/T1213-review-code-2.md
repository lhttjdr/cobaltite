# T1213, code round 2 (staged on 83f15aaea = T1213-logs/code-written.patch, checked identical): RETURN, for words only

The code and the tests have nothing which holds the run. The sentences of point 1 do, in the guide and the design. When they are corrected, the run can go: the words need no further review of the code.

Read: the stage, before_copybook and its three callers, preprocessing/debugging.rs, semantics, the rows DBL-044 to 049, 054, 062, 091 to 108 with their programs, the design lines, the guide in en, zh and ja. Not compiled or run by me; "today" is target/debug/cobaltite of main (12:41).

## Holds the run

1. **The guide says of Hitachi what is not so.** The question of the coordinator: no, the row "All dialects but GnuCOBOL" is not right. The clause is only a note for Hitachi (`DebuggingReach::Nothing`), so `misread` finds nothing there, and nothing is refused for a clause which REPLACE makes. Nor did such a program run: main says "it is not known how HITACHI executes programs". Fujitsu and ACUCOBOL do not run either. All places of this kind:
   - docs/using/other-results.md, the row on a clause which REPLACE or COPY REPLACING makes ("It ran ... Refused"): name the four which run and refuse, Micro Focus, IBM, ISO 1985 and RM/COBOL.
   - the row "All dialects but GnuCOBOL and RM/COBOL" on a program after, beside or around one with the clause: Micro Focus, IBM and ISO 1985. "Write the clause in each program" does nothing with Hitachi.
   - the section: its first sentence ("program text if ... WITH DEBUGGING MODE"), "With the other dialects write SOURCE-COMPUTER ...", and "Not with GnuCOBOL: these are refused before the run". One sentence near the top is enough: for Hitachi the clause is only a note, and these lines are comments here.
   - the same in docs/zh and docs/ja.
   - design/debugging-lines.md, "What changes for a program": "(not GnuCOBOL)" and "not GnuCOBOL: a clause which REPLACE ... makes".
   compatibility/execution.md names Hitachi and is right.
   Kind: when, claim.

## Binding for the commit, does not hold the run

2. design, "`DebuggingLines::of` goes through the tokens of the file once, and not at all where no line has the indicator `D`": it asks all tokens for the indicator first (`tokens_filtered`), and is made twice for a check, in the parse and in semantics. The self-check says the second. Say: "looks for the indicator `D` first, and goes on only where there is one". The figure for the branch comes with the pool script; main has 23 s and 8.5 s.
3. For the batch with T0614 (Hitachi runs): `run` then takes debugging lines of a program with the clause as comments, and only check, lint, the editor and analyze tell it (T3). Today no Hitachi program runs, so nothing is silent now. Whoever is merged second needs a row for it, and a decision whether run tells it.

## Points of round 1

- 1 (SQL comment in column 8): right. The sign alone is held until the next token, so `D- 1` still counts as a line; both sides have a test.
- 2 (rest of the line): right. The line counts when the next is asked for; COPY, -INC and ++INCLUDE, and EXEC SQL INCLUDE cut the rest out before the copybook. Gone through: a statement over several lines, two COPY on one line, a copybook without a line end, a COPY which is left, the next line read ahead.
- 3 (comment-entries): guide in three languages, design, DBL-102 and 103.
- 4: nothing is walked for each method any more.
- 5: W4 names both causes and points to no unit (DBL-104).
- 6: DBL-105 to 108.

## G1 to G4

- G1: the unit of the last word; behind an end marker that around. The new stop (W2 for lines behind the last statement) is told in the guide, but for point 1.
- G2, G4: texts, rows and guide agree.
- G3: a method is a unit in the tree as in the stage; OBJECT and FACTORY take what their class has.
