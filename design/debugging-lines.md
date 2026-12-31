# Debugging lines

## Purpose and limits

When a line with `D` in the indicator area is text of the program, and when it is a comment. One answer for all who read a source.

- Cases: [cases/debugging-lines.tsv](cases/debugging-lines.tsv). The forms of `COPY` and `REPLACE` on such lines are in [copy-replace.md](copy-replace.md), `CPR-016` to `CPR-019` and `RPL-018`.
- Not here: what a section of `USE FOR DEBUGGING` does; how the formatter lays out such a line ([format-lint.md](format-lint.md), `FML-016`).

## The rule

A debugging line is text if its program, or a program around it, has `WITH DEBUGGING MODE` in SOURCE-COMPUTER. The clause ends with the program which has it.

| Dialect | Reach of the clause | Page |
| --- | --- | --- |
| Micro Focus | The source unit which has it and those contained in it | HRLHLHPDF203, HRLHLHDEBU01S002 (ED 2.1 en) |
| ISO 1985 | The same | X3.23-1985, VI-10 (1), (4), (5) |
| RM/COBOL | Not done yet: to the end of the file, as `run` has it (below) | by RM/COBOL 12 Language Reference, p. 61, the program and those in it, "without affecting other source programs compiled in the same group" |
| IBM | The program; the entries of a configuration section "apply to any program contained within that program" | Enterprise COBOL 4.2 Language Reference, PDF page 137 |
| GnuCOBOL | From the clause, as it stands in the text before REPLACE and COPY REPLACING, to the end of the file, also for later programs | measured with cobc 3.2 |
| Hitachi | None: the clause is only a note, and the option `-DebugLine` decides | 3021-3-602-50, PDF page 784 |
| All others | As ISO 1985 | the clause is of the standard |

### Where such a line can stand

What a debugging line before the clause is, each manual tells for itself. `Dialect::debugging_place` has it; only the reason in W1 rests on it.

| Dialect | What the page says | `DebuggingPlace` | A line before the clause | Between the clause and OBJECT-COMPUTER |
| --- | --- | --- | --- | --- |
| Micro Focus | "permitted in the program only after the OBJECT-COMPUTER paragraph" (HRLHLHDEBU01S004 (ED 2.1 en); the same in all editions with that page) | `BehindClause` | W1 | text |
| IBM, ILE | "after the OBJECT-COMPUTER paragraph" (Enterprise COBOL 6.5 Language Reference, PDF pages 87, 150, 805, and each version from 3.1 on; ILE COBOL 7.5 Language Reference, PDF pages 69, 102) | `BehindClause` | W1 | text |
| ISO | 1985: "only permitted ... after the OBJECT-COMPUTER paragraph" (X3.23-1985, VI-141). 2002: "anywhere in a compilation unit after the SOURCE-COMPUTER paragraph" (FCD 1989:2001, 6.2.7). From 2014 on there is no clause | `BehindClause` | W1 | text |
| Fujitsu | From the OBJECT-COMPUTER paragraph on (B1WD-3442-06, PDF page 60) | `BehindClause` | W1 | text |
| ACUCOBOL-GT | No place told (Reference Manual 8.1.3, pp. 2-3, 2-5, 4-3; the same in 9.2.5 and extend 10.2) | `NotTold` | W1 with that reason | text |
| HP NonStop | No place told (HPE COBOL for TNS/E and TNS/X, PDF pages 40, 102) | `NotTold` | W1 with that reason | text |
| GnuCOBOL | No place told (GnuCOBOL manual, PDF pages 14, 43); measured with cobc 3.2 | `NotTold` | comment | text |
| Hitachi | No place told (3021-3-602-50, PDF page 784) | `NotTold` | comment, as all are | comment |

- With the clause, a line between it and OBJECT-COMPUTER is text in every reading: the pages either allow it or call the program wrong, and none has it as a comment (`DBL-112`). So it is not refused.
- A comment line has no syntax which is checked (HRLHLHDEBU01S002 (ED 2.1 en)): `COPY` on it copies nothing for the program, a missing copybook is not told, a wrong statement neither.
- With the clause such a line is as one with a blank in the indicator area: everything holds for the line which holds for any other, `COPY`, `REPLACE` and `EXEC SQL INCLUDE` in column 8 included.
- Compiler options which do the same (`-fdebugging-line`, `-DebugLine`, `-Sd`, D of RM/COBOL) are not read.

### RM/COBOL is read as `run` reads it

`run`, compiled programs and Java give for RM/COBOL what they gave: no program gets another result or another refusal. Java translates no RM/COBOL program, as it does not have its signs in digits. `check`, lint, the editor and `analyze` read the lines as `run` does. `DebuggingReach::Unsettled` stands for this, and nothing but it asks for RM/COBOL:

- The stage finds the clause word by word: `MODE` behind `DEBUGGING` behind `SOURCE-COMPUTER`, in comment-entries and pseudo-text too, and is on to the end of the file. That is `look_for_clause` as it was; no name, end or `comes_again` is looked at.
- `misread` gives nothing, so there is no W1 to W4. In their place the lowering keeps the first arm of `check_debugging_lines` with its function `debugging_lines` and its words, where it stood (`lower.rs`): `not supported: debugging lines in a program WITH DEBUGGING MODE`, if the clause is in the tree and the first of these lines is a comment. `check --for run` tells it; plain `check` does not, as before.
- COPY, REPLACE and EXEC SQL INCLUDE do not begin in column 8 of such a line (step 5).
- T1 and T2 are told as with `File`: they are about what check did not read.

The page has more: lines before the OBJECT-COMPUTER paragraph are comments, those behind the clause too (RM/COBOL 12 Language Reference, pp. 31, 32), and the clause ends with its program (p. 61). This is not done yet, as what stands before that paragraph is known only from the tree, when COPY and REPLACE are done.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-cobol/src/sources/debugging_mode.rs` | `DebuggingMode`, the stage of the source which makes text of the lines; `DebuggingReach` | all below |
| `crates/cobaltite-grammars/src/dialects.rs` | `Dialect::debugging_reach` and `debugging_place`, both tables above; the one place which names dialects | the stage, and `misread` |
| `crates/cobaltite-parser/src/tokens.rs`, `crates/cobaltite-backend/src/parser.rs` | The two chains of sources, each with the stage after the inline comments and before COPY | all |
| `crates/cobaltite-cobol/src/sources/copy_statement.rs` | `CopyStatement`: whether a word is pseudo-text of COPY or REPLACE | the stage, and `Level78` for `$IF` |
| `crates/cobaltite-parser/src/preprocessing/debugging.rs` | What the tree shows afterwards: `DebuggingLines`, made once for a file and asked for each unit (`misread`, `unread_clause`), and `not_read` | semantics, both parsers |
| `crates/cobaltite-ir/src/syntax.rs` | `misread_line` refuses what `misread` finds, with the places where something is missing (`errors_of_gaps`), so in each way in which the lowering leaves a program | run, compiled, Java, `check --for` |

### Who reads them so

`ParserConfig`, `CobolParser`, `tokens::Reading` and `ParseOptions` get the field `debugging_mode`. The stage is there with `executing || debugging_mode`; nothing else asks the new field but the call of `not_read` (below). `executing` keeps its other meaning, that messages are errors.

| Reader | Where it is set | Lines by the clause |
| --- | --- | --- |
| run, `test`, coverage, `ir`, `sql`, compile, java | `executing`, as before | yes |
| check, lint, uses, flow, layout | `config_for` in `main.rs`; for a project `Session::checking` | yes |
| `unknown`, `rules` with sources | `config_for` | yes |
| analyze, find, LSP, desktop | `session::options` | yes |
| parse, query, batch, dialects, detect | `config_for`, `detect.rs` | no: they show the source as it is written, and are compared with Java Koopa |
| format | `config_for`; for a project `Session::formatting` | no: a debugging line stays as it is |

- `config_for(o, keep_tokens, executing, target)` takes in place of `executing` an `enum Purpose { Text, Analysis, Execution }`: `debugging_mode` is `purpose != Text`, `executing` is `purpose == Execution`. `make_parser` is `Text`; `cmd_unknown` takes a new `analysing_parser`. The other callers (`main.rs`, show; `rules.rs`, `of_files`; the test in `reading.rs`) are `Analysis`, `run.rs` is `Execution`.
- `session::options` sets it to true. `parser_for_text` gets it as an argument: true from `checking`, false from `formatting`. `PreprocessingParser` passes it on.

## Steps

1. `DebuggingMode::new(source, reach)`. `reach` is `DebuggingReach::{Program, File, Unsettled, Nothing}`; without a dialect `File`. With `Nothing` the stage is not made; with `Unsettled` steps 2 to 4 do not hold, but the reading above.
2. The stage looks at the words of the program text: no comments, comment-entries or directives, and no pseudo-text; a literal counts only as a name. Pseudo-text is what stands between `==` and `==` in a COPY or REPLACE statement; the words in it are for another place, or for none (`CopyStatement`, which `Level78` of the same crate uses too). Lines which became text are looked at as all others.
3. It keeps the kind and the name of the last unit begun: `PROGRAM-ID`, `FUNCTION-ID`, `CLASS-ID`, `INTERFACE-ID` or `METHOD-ID`, a period or none, and the next word, which is the name: a word, or a literal without its quotation marks, in capitals. An item of that name, as CLASS-ID, stands behind the clause of its program, and what comes behind it is not the name of the owner.
   The words of a line count when the next line is asked for, as what they turn on or off is for the lines behind them. What is behind a COPY or EXEC SQL INCLUDE on its line comes again after the copybook: `comes_again`, called before the copybook is put in, takes it out, so it counts once, in the order of the text after COPY.
4. The clause (`MODE` behind `DEBUGGING` in the SOURCE-COMPUTER paragraph) turns it on, if it is not on, keeps that unit as its owner, and begins a count at 0. With `Program`, while it is on:
   - a unit of the kind and the name of the owner which begins adds 1, as a contained program can have the name of the outer one (HRLHLHPDF102 (ED 2.1 en): its end marker comes before that of the outer one);
   - `END` with the kind of the owner and its name takes 1 off; at 0 it turns the clause off instead, at the period. `END CLASS.`, `END INTERFACE.` and `END METHOD.` without a name count too, as none of them stands in one of its own kind;
   - `END PROGRAM.` or `END FUNCTION.` without a name counts for nothing and leaves the clause on, as it can be that of a contained program (`DBL-047`).
   - Nothing else does: neither the end of another contained program, nor a unit without END, which contains the next one in the grammar too.
   - Where the name of the owner is not in the text, as REPLACE makes `PROGRAM-ID` or `END PROGRAM`, it stays on. So nothing which runs is lost by a mistake here, and a line behind it is refused (W4).
   - Copybooks which are read come through the stage: a clause, a name or END PROGRAM in one counts. What REPLACE and COPY REPLACING make comes later and does not count.
5. COPY, REPLACE and EXEC SQL INCLUDE take a statement only behind a space or at the start. An indicator `D` or `d` counts as a space there: one function in `preprocessing/statement.rs`, asked by `copy_include.rs`, `replace.rs` and `sql_include.rs` in place of `is_blank_text` for the token before. Its second parameter says whether column 8 counts: not with `Unsettled`; `CopyInclude` and `SqlInclude` have the dialect, `Replace` is told by its maker.

### What was read wrongly is told

`preprocessing/debugging.rs` of `cobaltite-parser` looks at the finished tree. A unit is a node `sourceUnit` or `methodDefinition`, as the clause ends with a method too where one has it.

- **Whose line it is:** that of the unit of the last word of program text before the line. So a comment line behind the last statement of a program without END PROGRAM is its line, though it stands outside its node in the tree. Behind an end marker the line is of the unit around, and of none if there is none. A line of none is a comment in every reading, as such lines are only allowed within a program (HRLHLHDEBU01S004 (ED 2.1 en)); nothing is told of it.
- `DebuggingLines::of(tree, reach)` looks for the indicator `D` first, and goes on only where there is one. It is made once in the parse and once in semantics. For each unit it has the first own debugging line which is a comment, and the first which is text. A line without text is none, nor is one which has only an inline comment or a comment of SQL, from column 8 on too.
- `clause_of(unit)`: its own `withDebuggingMode`, or that of the nearest unit around it.
- **A statement which was done is text of its line.** A COPY or REPLACE which was carried out is a node with `is_applied`, whose words are passed over in all else. An EXEC SQL INCLUDE leaves no node, so `sql_include.rs` marks the indicator of its debugging line (`Tag::INCLUDED_HERE`, not for RM/COBOL), and no reader of the tree meets anything new. Behind the indicator of a debugging line its first token is the first text of that line: only text is carried out. Without this, a program whose clause REPLACE takes away has the copybook of `D COPY` in it and nothing tells it (`DBL-122`, `DBL-123`).
- `misread(unit)`, only for `Program`. For `File` what the stage has done is what cobc does, and nothing is misread.

| Clause in the tree | Own lines | Result |
| --- | --- | --- |
| yes | a comment before the clause, in the order of the text | W1; with `NotTold` its other reason |
| yes | a comment behind it | W2: REPLACE or COPY REPLACING made the clause |
| no | text, and a unit before this one in the file, not around it, has the clause | W4: the end of a unit was not found, or REPLACE took the clause away here; the tree does not tell which, and the text names both |
| no | text, and no such unit | W3: REPLACE or COPY REPLACING took the clause away |

- `not_read(tree, reach)`: the `Problem`s for check, lint, the graph and the editor, one for each unit at most: the misread one, else T3, else T1. For a tree which is a copybook T2, once, and T3 with reach `Nothing`.
  - T1: the unit has debugging lines which are comments and no clause, and a COPY or REPLACE which was not done (`is_left`) stands before the first of them where a clause could reach the unit: in its own part before the data and procedure divisions, or in that of a unit around it; with `File` also in that of any unit before it in the file. Not where that part has a SOURCE-COMPUTER paragraph with its computer-name and no such statement in it, as then the clause cannot come.
  - T3: reach `Nothing`, a clause, and debugging lines; in a copybook alone also without the clause.
- Both parsers call `not_read` with `debugging_mode && !executing`, beside `statements_not_read` and also with preprocessing. So check and the manifest of `analyze` have the same texts, as `check.preprocessing.problem`.

Semantics:

- A misread unit has the node of its clause in `gaps`, or its own node where it has none, and a unit with T1 the statement which was not done. So "X is not defined" is uncertain there, and what needs the whole program is not told.
- The lowering tells each node of `gaps` once in a file, and these of a misread unit not at all: `Program` gets `debugging: Option<Misread>`, made once in `build.rs` with the reach of the dialect of the rules (`read_as`, else `syntax`). `misread_line` refuses by it.

## Decisions

- **The end of a program is found among the tokens, not in the tree.** COPY on a debugging line has to be known as a statement before there is a tree.
- **By its name, not by counting units.** A count goes wrong with each PROGRAM-ID which REPLACE makes, and could end the clause too early, in a program which runs. A name which is not found only leaves it on. The count is for units of the same name alone.
- **One stage, no second reading in check.** Taking lines for text after the parse would need the parse again.
- **A clause which REPLACE or COPY REPLACING makes or takes away is refused, not carried out.** IBM, ISO 1985 and Fujitsu decide "after all COPY and REPLACE statements have been processed" (Enterprise COBOL 6.5 Language Reference, PDF page 150; X3.23-1985, VI-141; B1WD-3442-06, PDF page 60); the pages of Micro Focus do not say it, nor do those of RM/COBOL. That needs the rule behind REPLACE, whose own statements can be on such lines. GnuCOBOL reads the clause before them: both forms run.
- **EXEC SQL is as all other text.** For Db2 the coprocessor follows the COBOL rules (SC27-8845-02, PDF page 308; the same on the page of Db2 13); for its precompiler that page contradicts itself. The guides of Pro\*COBOL name only `*` and `/` in column 7. Run, check and graph are the same there. The search is in [the search records](../docs/evidence/micro-focus.md#debugging-lines-in-exec-sql).

## Refusals

Before anything runs, by the lowering, at the first such line; `check --for` has them too. For check, lint and the graph the text without `not supported: `.

| | Text |
| --- | --- |
| W1 | `not supported: the debugging line in line 4 stands before WITH DEBUGGING MODE of its program, and is read as a comment: put it behind the clause, as such lines are only allowed behind it` |
| W1, `NotTold` | the same up to `behind the clause, `, then `as the manual does not tell what such a line before it is`. These dialects are not executed, so only check, lint, the graph and the editor tell it |
| W2 | `not supported: the debugging line in line 9 is read as a comment, though REPLACE or COPY REPLACING makes WITH DEBUGGING MODE in its program: write the clause itself in the source or the copybook` |
| W3 | `not supported: the debugging line in line 7 is read as program text, though REPLACE or COPY REPLACING takes WITH DEBUGGING MODE out of its program: take the clause itself out of the source or the copybook, or do not replace it` |
| W4 | `not supported: the debugging line in line 16 is read as program text, though its program is not WITH DEBUGGING MODE: either the end of a unit before it which has the clause was not found, or REPLACE or COPY REPLACING takes the clause out of this one: write the name and the end marker of each unit with the clause, and the clause where it is to count, in the source or a copybook, and not by REPLACE` |

These are only told, never refused:

| | Text |
| --- | --- |
| T1 | `the debugging lines from line 8 on are read as comments: WITH DEBUGGING MODE can be in what was not read before them` |
| T2 | `the debugging lines from line 3 on are read as comments: whether they are program text depends on the source which copies this file` |
| T3 | `the debugging lines from line 8 on are read as comments: Hitachi takes them for program text by the option -DebugLine and not by WITH DEBUGGING MODE (3021-3-602-50), and that option is not known here` |

A run with a COPY which was not read is refused for that COPY, as before.

## What changes for a program

| Program | Before | Now |
| --- | --- | --- |
| WITH DEBUGGING MODE, with debugging lines: check, lint, editor | "X is not defined", "P1 is never executed" for what such lines have; faults on them not told | no such false findings; the faults on these lines are told. The exit status can change either way |
| the same: analyze | the statements of the lines are missing | they are there; the statements behind them in the paragraph have higher numbers in their ids |
| Micro Focus, IBM, ISO 1985: a program after, beside or around one with the clause, itself without it, with debugging lines | run, compile and java refuse the file | its lines are comments, and it runs |
| `COPY` or `REPLACE` in column 8 of a debugging line, with the clause, not RM/COBOL | refused | done |
| Micro Focus, IBM, ISO 1985: W1 to W4 | refused with other words; check silent | refused, with the cause and what to do; check tells it |
| Micro Focus, IBM, ISO 1985: a clause which REPLACE or COPY REPLACING makes, in a program without END PROGRAM whose only debugging lines are behind its last statement | ran without these lines, and told nothing | refused (W2) |
| Micro Focus, IBM, ISO 1985: a clause which REPLACE or COPY REPLACING takes away, where the only debugging lines are COPY, REPLACE or EXEC SQL INCLUDE statements | these were carried out, and nothing told it | refused (W3) |
| WITH DEBUGGING MODE in the pseudo-text of a REPLACE behind SOURCE-COMPUTER, with debugging lines | GnuCOBOL executed them; Micro Focus, IBM and ISO 1985 refused | they are comments; RM/COBOL as before |
| WITH DEBUGGING MODE in a comment-entry, as in area B behind AUTHOR or REMARKS, with debugging lines | GnuCOBOL executed them; Micro Focus, IBM and ISO 1985 refused | they are comments; RM/COBOL as before; cobc 3.2 shows the same |
| GnuCOBOL: lines before the clause, or a clause which REPLACE makes | refused | comments, as for cobc |

These ran and stop: those refused with W3 above, and those which lost their last lines.

## Known limits

- Speed: the stage reads the words of every source once, which is not measurable: `check` without the clause of 45,505 lines takes 13.3 to 13.6 s CPU (13.1 to 13.5 s without the stage), and of a class with 1,000 methods 4.8 to 5.0 s (4.8 to 5.1 s), both binaries on one machine.
- IBM and ISO 1985: a clause which is made or taken away by REPLACE is valid, and refused (`DBL-051`, `DBL-064`, `DBL-067`, `DBL-085`, `DBL-123`).
- A program with the clause whose name or end marker REPLACE makes is valid, and so is the one behind it: by the pages the clause ends with its program (`DBL-044`, `DBL-045`, `DBL-054`, `DBL-062`). It is refused, as the stage comes before REPLACE. To end the clause at the first end marker of an unknown name would be wrong for contained programs whose PROGRAM-ID the same REPLACE makes, which run.
- RM/COBOL is read as `run` reads it, and not yet by pp. 31, 32 and 61 of its manual: lines before the clause are refused, lines between it and OBJECT-COMPUTER and those of later programs are text (`DBL-028`, `DBL-132` to `DBL-134`, `DBL-137`, `DBL-138`).
- IBM and ISO 1985: a COPY or REPLACE statement, or a part of one, on a debugging line is processed without the clause too, as such a line is a comment only "after all COPY and REPLACE statements have been processed" (X3.23-1985, VI-141, XVII-59, XVII-60; Enterprise COBOL 6.5 Language Reference, PDF pages 735, 745). Not done yet: such a line is a comment from the start.
- `>>D` in the indicator area of fixed format is not parsed; from column 8 on it is.
