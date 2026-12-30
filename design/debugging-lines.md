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
| RM/COBOL | The same, "without affecting other source programs compiled in the same group" | RM/COBOL 12 Language Reference, p. 61 |
| IBM | The program; the entries of a configuration section "apply to any program contained within that program" | Enterprise COBOL 4.2 Language Reference, PDF page 137 |
| GnuCOBOL | From the clause to the end of the file, also for later programs | measured with cobc 3.2 |
| Hitachi | None: the clause is only a note, and the option `-DebugLine` decides | 3021-3-602-50, PDF page 784 |
| All others | As ISO 1985 | the clause is of the standard |

- A comment line has no syntax which is checked (HRLHLHDEBU01S002 (ED 2.1 en)): `COPY` on it copies nothing for the program, a missing copybook is not told, a wrong statement neither.
- "As if there were a blank in the indicator area" (RM/COBOL, p. 61): with the clause everything holds for the line which holds for any other, `COPY`, `REPLACE` and `EXEC SQL INCLUDE` in column 8 included.
- Compiler options which do the same (`-fdebugging-line`, `-DebugLine`, `-Sd`, D of RM/COBOL) are not read.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-cobol/src/sources/debugging_mode.rs` | `DebuggingMode`, the stage of the source which makes text of the lines; `DebuggingReach` | all below |
| `crates/cobaltite-grammars/src/dialects.rs` | `Dialect::debugging_reach`, the table above; the one place which names dialects | the stage, and `misread` |
| `crates/cobaltite-parser/src/tokens.rs`, `crates/cobaltite-backend/src/parser.rs` | The two chains of sources, each with the stage after the inline comments and before COPY | all |
| `preprocessing/debugging.rs` of `cobaltite-parser`, new | What the tree shows afterwards: `lines_of`, `clause_of`, `misread`, `not_read` | semantics, ir, both parsers |
| `crates/cobaltite-ir/src/debugging.rs` | Refuses what `misread` finds | run, compiled, Java, `check --for` |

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

1. `DebuggingMode::new(source, reach)`. `reach` is `DebuggingReach::{Program, File, Nothing}`; without a dialect `File`. With `Nothing` the stage is not made.
2. The stage counts how deep a token is, by the words which are no comment. Each word is looked at, also those of a debugging line which became text.
   - `PROGRAM-ID`, `FUNCTION-ID`, `CLASS-ID`, `INTERFACE-ID` or `METHOD-ID`: one deeper. But for `PROGRAM-ID` only where the token before it, spaces and line ends aside, is a period, or there is none: the others can be names of items in some dialects.
   - `END` and then `PROGRAM`, `FUNCTION`, `CLASS`, `INTERFACE` or `METHOD`: one less, never below 0. `FACTORY` and `OBJECT` are not counted, neither at their beginning nor at their end.
3. The clause (`MODE` after `DEBUGGING` in the SOURCE-COMPUTER paragraph) turns it on and notes the depth, if it is not on already. With `Program` the end of a unit at that depth turns it off, before the depth is lowered. A program without END PROGRAM contains the next one, as in the grammar.
4. Copybooks which are read come through the stage: a clause, or END PROGRAM, in one counts. What REPLACE and COPY REPLACING make comes later and does not count.
5. COPY, REPLACE and EXEC SQL INCLUDE take a statement only behind a space or at the start. An indicator `D` or `d` counts as a space there: one function in `preprocessing/statement.rs`, asked by `copy_include.rs`, `replace.rs` and `sql_include.rs` in place of `is_blank_text` for the token before.

### What was read wrongly is told

`preprocessing/debugging.rs` looks at the finished tree. A unit is a node `sourceUnit`; its own lines are those outside the units in it.

- `lines_of(unit)`: the first own debugging line which is a comment, and the first which is text. A line without text is none. It is `debugging_lines` of `ir/src/debugging.rs`, moved, but without the lines of contained units.
- `clause_of(unit)`: its own `withDebuggingMode`, or that of the nearest unit around it.
- `misread(unit, reach)`:

| Reach | Clause | Lines | Result |
| --- | --- | --- | --- |
| `Program`, `File` | yes | some are comments | `Comment`, W1: REPLACE made the clause, or the line is before it |
| `Program` | no | some are text | `Text`, W2: REPLACE made the END PROGRAM of the program before |
| `File` | no | text | nothing: so it is for cobc |
| `Nothing` | any | any | nothing |

- `not_read(tree, reach)`: the `Problem`s for check, lint, the graph and the editor, one for each unit at most, the first of W1 or W2, W5, W3 which holds. For a tree which is a copybook W4, once.
  - W3: the unit has no clause and debugging lines which are comments, and a COPY or REPLACE which was not done (`is_left`) stands in it before the first of them, outside the data and procedure divisions. Not where SOURCE-COMPUTER has its computer-name and no such statement in it, as then the clause cannot come.
  - W5: reach `Nothing`, a clause, and debugging lines.
- Both parsers call `not_read` with `debugging_mode && !executing`, beside `statements_not_read` and also with preprocessing. So check and the manifest of `analyze` have the same texts, as `check.preprocessing.problem`.

Semantics: a unit with `Comment` has the node of its clause in `gaps`, so that "X is not defined" is uncertain and what needs the whole program is not told. `errors_of_gaps` leaves this node out. `Program` gets `debugging: Option<Misread>`, made once in `build.rs` with the reach of the dialect of the rules (`read_as`, else `syntax`), and `check_debugging_lines` of the lowering refuses by it. It asks `debugs_by_cause` no more.

## Decisions

- **The end of a program is found among the tokens, not in the tree.** COPY on a debugging line has to be known as a statement before there is a tree.
- **One stage, no second reading in check.** Taking lines for text after the parse would need the parse again.
- **A clause made by REPLACE is refused, not carried out.** IBM, ISO 1985 and Fujitsu decide "after all COPY and REPLACE statements have been processed" (Enterprise COBOL 6.5 Language Reference, PDF page 150; X3.23-1985, VI-141; B1WD-3442-06, PDF page 60); the pages of Micro Focus do not say it. That needs the rule behind REPLACE, whose own statements can be on such lines.
- **EXEC SQL is as all other text.** For Db2 the coprocessor follows the COBOL rules (SC27-8845-02, PDF page 308). The guides of Pro\*COBOL do not name debugging lines; run, check and graph are the same there.

## Refusals

Before anything runs, by the lowering, at the first such line; `check --for` has them too. For check, lint and the graph the text without `not supported: `.

| | Text |
| --- | --- |
| W1 | `not supported: the debugging line in line 9 is read as a comment, though its program is WITH DEBUGGING MODE: write the clause before the first debugging line, and not by REPLACE` |
| W2 | `not supported: the debugging line in line 13 is read as program text, though its program is not WITH DEBUGGING MODE: write END PROGRAM of the program before it out, and not by REPLACE` |

These are only told, never refused:

| | Text |
| --- | --- |
| W3 | `the debugging lines from line 8 on are read as comments: WITH DEBUGGING MODE can be in what was not read before them` |
| W4 | `the debugging lines from line 3 on are read as comments: whether they are program text depends on the program which copies this file` |
| W5 | `the debugging lines from line 8 on are read as comments: Hitachi takes them for program text by the option -DebugLine and not by WITH DEBUGGING MODE (3021-3-602-50), and that option is not known here` |

A run with a COPY which was not read is refused for that COPY, as before.

## What changes for a program

| Program | Before | Now |
| --- | --- | --- |
| WITH DEBUGGING MODE, with debugging lines: check, lint, editor | "X is not defined", "P1 is never executed" for what such lines have; faults on them not told | no such false findings; the faults on these lines are told. The exit status can change either way |
| the same: analyze | the statements of the lines are missing | they are there; the statements behind them in the paragraph have higher numbers in their ids |
| a program after, beside or around one with the clause, itself without it, with debugging lines (not GnuCOBOL) | run, compile and java refuse the file | its lines are comments, and it runs |
| the same with RM/COBOL, run | the lines were executed | they are comments |
| `COPY` or `REPLACE` in column 8 of a debugging line, with the clause | refused | done |
| W1, W2 | refused with other words; check silent | refused; check tells it |

No program which ran stops, but for RM/COBOL with W2.

## Known limits

- GnuCOBOL: cobc 3.2 takes the lines before the clause, and all lines where REPLACE makes it, for comments. The program is refused here (`DBL-053`).
- `>>D` in the indicator area of fixed format is not parsed; from column 8 on it is.
