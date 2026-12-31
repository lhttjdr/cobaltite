# COPY, REPLACE, conditional compilation and source formats

What the parser gets to see of the lines of a source, for Micro Focus and Pro\*COBOL. What a user sees: [the guide of copybooks](../docs/using/copybooks.md), [of REPLACE](../docs/using/replace.md) and [the guide of directives](../docs/using/directives.md). Cases: [cases/copy-replace.tsv](cases/copy-replace.tsv), and for statements which stay in the text [cases/copy-left.tsv](cases/copy-left.tsv).

## Purpose and limits

- COPY with REPLACING, REPLACE, `$IF`, the `>>` directives, EXEC ORACLE IFDEF, fixed, free and variable format, continuation, tabs, debugging lines, Shift_JIS.
- Where a copybook is found is not here: [COPYDIR](mf-copydir.md) has a page of its own. So has `COPY` of 1968 with [OLDCOPY](mf-oldcopy.md).
- All of this is done before run, compiled programs and Java part, so one way of running a program tests it.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-cobol/src/sources/source_format.rs`, `crates/cobaltite-cobol/src/sources/program_area.rs` | The columns of each format |
| `crates/cobaltite-cobol/src/sources/compiler_directives.rs` | Finds the directives and changes the format where one says so |
| `crates/cobaltite-cobol/src/sources/conditional_compilation.rs` | Which branches of `$IF`, `>>IF` and `>>EVALUATE` stay |
| `crates/cobaltite-cobol/src/sources/conditional_values.rs` | The conditions and calculations of these for Micro Focus, on numbers, texts and boolean values |
| `crates/cobaltite-cobol/src/sources/level_78.rs` | The constants of level 78 in the lines read so far, before COPY is done |
| `crates/cobaltite-rules/src/options/in_effect.rs` | Whether a directive is in effect, for `$IF … SET`: what was given, what a directive sets with it, the list of the dialect |
| `crates/cobaltite-cobol/src/sources/continuation_of_lines.rs` | Joins the lines of a continued literal or word |
| `crates/cobaltite-parser/src/preprocessing/copy_include.rs` | Puts the text of a copybook in the place of COPY |
| `crates/cobaltite-parser/src/preprocessing/replace.rs` | Finds REPLACE and REPLACE OFF |
| `crates/cobaltite-parser/src/preprocessing/left.rs` | The one message for the statements of a file which was read without preprocessing |
| `crates/cobaltite-parser/src/preprocessing/includes_in_comments.rs` | `++INCLUDE` in a comment line, with and without preprocessing |
| `crates/cobaltite-cobol/src/sources/places.rs` | Where comment-entries are and where a separately compiled program ends, for COPY and REPLACE |
| `crates/cobaltite-cobol/src/sources/sql_comments.rs` | Takes the comments out of EXEC SQL |
| `crates/cobaltite-parser/src/preprocessing/replacing.rs` | The text-words of the operands, for COPY REPLACING and REPLACE |
| `crates/cobaltite-cobol/src/sources/replacing.rs` | Compares and replaces |

## Decisions

- **The operands are tried in their order at each text-word**, and the first which matches is taken; its result is not compared again (HRLHLHCOMP02).
- **REPLACE sees the text after COPY**, so it also changes what a copybook brought (HRLHLHCOMP03).
- **REPLACE ends with the separately compiled program** (HRLHLHCOMP03): its `END PROGRAM`, not that of one nested in it.
- **In a comment-entry COPY and REPLACE are words of the comment** (HRLHLHCOMP02, HRLHLHCOMP03); with OSVS, COPY is processed.
- **Text-words are what separators part** (HRLHLHGLOS01). A colon is one, so `:TAG:` is three (HRLHLHCLANU904; IBM: Enterprise COBOL 6.5 Language Reference, p. 709; cobc 3.2), and `>=`, `<=`, `<>` and `**` are one each. `_` is a letter of a word (HRLHLHCLANU005), and `#` before a data name belongs to it for Micro Focus (tzq1742952433174 of VC 12.0 en): both come as tokens of their own from the splitting of the text, as a hyphen after a digit does, and `is_sign_of_name` puts them back into the word wherever words are counted, split or matched. So `W` does not match in `W_A`, nor `pid` in `#pid`.
- **Operands which a page forbids stop the program**: pseudo-text-1 without a text-word, in REPLACE also a comma or semicolon alone, and a part of a word after LEADING or TRAILING which is not one text-word or is a literal (HRLHLHCOMP02, HRLHLHCOMP03). A hyphen at the end of such a part belongs to it. For IBM and GnuCOBOL only the number of text-words after LEADING and TRAILING is looked at (Enterprise COBOL 6.5 Language Reference, pp. 707 and 717; a syntax error of cobc 3.2). The other dialects, as RM/COBOL, have no such rule here: a part with colons, as `:TAG:`, matches there over its text-words, after TRAILING where no hyphen and word follow. No page forbids `==,==` in COPY REPLACING, where it is a space and matches nothing.
- **REPLACING is in one COPY of those which are in each other** (HRLHLHCOMP02). Two in one copybook are not in each other.
- **A COPY or REPLACE which is still there after both are done stops the program**: it is in the text which one of them made (HRLHLHCOMP02, HRLHLHCOMP03), or it was refused itself.
- **A line with a hyphen has nothing in area A, and `X"`, `N"`, `G"` and `H"` are on one line** (HRLHLHCPRO01U070). **A line of free format has at most 256 bytes in UTF-8** from 3.0 on and without a release, and before 3.0 250 single-byte or 125 double-byte characters (HRLHLHINTR01U008). A comment line, also an indented `*>`, is not looked at.
- **A text-word in the pseudo-text of REPLACE has at most 322 characters**, a literal with its quotation marks (HRLHLHCOMP03, HRLHLHGLOS01). The page of COPY has no such rule, so COPY REPLACING takes a longer one.
- **The text of `$DISPLAY` is told among the messages** (HRLHLHCOMP0K), not on standard output, where the text of the program is.
- **A boolean value alone in `>>IF` needs BINLIT"BOOLEAN"** or an item of PICTURE 1 before it (YG_KLQcp4_rj44fxtt1Gug, kof1742953057980, GUID-9B910ADC). The same holds for `>>WHEN` after `>>EVALUATE TRUE` and for a value which the directive DEFINE gives. The page of 11.0 is the first which tells it, so the releases before it take it.
- **`check` tells as a warning what stops `run` here**, and a hexadecimal literal with a space in it as a problem. It takes an odd number of digits where the dialect does (`odd-hexadecimal-digits`), by the function which the program is lowered with. For a COPY or REPLACE which stayed see [below](#a-copy-or-replace-left-in-the-text).
- **A closed literal continued by another quotation mark has one in it**: `"x"` and `"y"` give `"x""y"` (HRLHLHCPRO01U070).
- **REPLACE of text in EXEC SQL is the point `USR013`**: refused, or with `unguaranteed` done before Pro\*COBOL, with a warning. So are entries of host variables; over a copybook it is refused at every level ([EXEC SQL, host variables and copybooks](procobol-copybooks.md)).
- **EXEC SQL in a copybook of COPY is refused**: Pro\*COBOL reads the source before COPY is done. It has to come with EXEC SQL INCLUDE.

- **A condition which asks for `__unix` or `__windows` while the platform is not known is worked out for each of the two**, in `$IF` and in the directives with `>>` alike; where they differ, the program stops: [below](#conditions-on-the-platform).
- **A condition of Micro Focus which is not understood stops the program.** The same holds for a block without its end, a part of `>>IF` or `>>EVALUATE` in another text (GUID-FA468BC8, GUID-6AF0F900), and a second `>>DEFINE` with another value (GUID-1A4F8633). The other dialects have their own evaluator without calculations, and stop, too, where it does not understand a condition.
- **`$IF` and its `$END` can be in two texts, a copybook and the source.** This is our reading of these pages, not a sentence about it: the text copied replaces the COPY (HRLHLHCOMP02), and `$END` ends the innermost `$IF` (HRLHLHCOMP0M). A COPY in the text which is left out is a line which is ignored (HRLHLHCOMP0N), so an `$END` in its copybook ends nothing, and the message of the missing `$END` says so. The rule that all parts are in one text is on the pages of `>>IF` and `>>EVALUATE` only. Searched: [the record](../docs/evidence/micro-focus.md#mf-if-and-end-in-two-texts).
- **A `$ELSE` or `$END` without its `$IF` is ignored, with a warning** (COBCH0650 of the messages of Visual COBOL 12.0).
- **A branch which is not taken is not looked at**: its conditions can have names which nothing defines.
- **A quotient of a directive is taken where it is an integer.** Levels 11 and 12 cut another one (lhcomp06); from Visual COBOL 5.0 on no page tells what it becomes, and it is refused as `USR014`. Values of level 78 are worked out as the program does it.
- **`$IF … SET` asks what is in effect**, whoever gave it: the dialect, `cobol.dir`, `--directives`, then each `$SET` up to that line. A directive which none of these settles, as its default depends on the platform, is refused.
- **`>>IF` fills the shorter text with spaces and `>>EVALUATE` does not**: `>>IF` follows the relation conditions (GUID-EA3F430A, HRLHLHPDF60C), and only the page of `>>EVALUATE` has a rule for lengths (GUID-6AF0F900). For `$IF` no page tells, so texts which differ only in spaces at the end are refused there.
- **Constants of level 78 are found in the lines, before COPY and REPLACE.** One whose value or name these may change, or which a program before this one has, is refused in `$IF`. So is a value whose operators give another result with LEVEL78-PREC (chq1747658133654).

## Conditions on the platform

Micro Focus defines `__unix` or `__windows` by the platform which compiles, from Visual COBOL and Enterprise Developer 9.0 on. Which one is known if a rule file gives `platform`, or `--define` one of the names. Otherwise:

**A condition with one of the names is worked out twice, as on Windows and as on UNIX, and what both give is its value. Where they give different values, the program is refused, with how to tell the platform.** This is one rule for every directive which reads a name: `$IF`, `$ELIF`, `>>IF`, `>>WHEN` with the operand of its `>>EVALUATE`, and the value of `>>DEFINE`. All other cases follow from it:

| Source, without a platform | On Windows / on UNIX | Result |
| --- | --- | --- |
| `>>IF __unix DEFINED`, `IS NOT DEFINED`, `… AND 1 = 1`, `1 = 2 OR …`; the same after `>>EVALUATE TRUE` and `FALSE`; `$IF`, `$ELIF` | false / true, or the other way round | refused |
| `>>IF __unix DEFINED OR __windows DEFINED`, `1 = 1 OR __unix DEFINED` | true / true | taken |
| `>>IF __unix DEFINED AND 1 = 2` | false / false | not taken |
| `>>DEFINE __unix AS 1` before `>>IF __unix DEFINED`; `$SET CONSTANT __unix(1)` or `78 __unix VALUE 2` before `$IF __unix DEFINED` | true / true | taken: the source defines it itself |
| the same `>>DEFINE` before `$IF`, the same constant before `>>IF` | false / true | refused: `>>DEFINE` counts for `>>IF` (GUID-1A4F8633), constants for `$IF` (HRLHLHCOMP0N) |
| `>>DEFINE __unix AS 1` before `>>IF __windows DEFINED` | true / false | refused |
| `>>DEFINE __unix OFF`, or `AS PARAMETER` for which no directive `DEFINE` gives a value, before `>>IF __unix DEFINED` | false / false: "it is not defined" (GUID-1A4F8633) | not taken |
| `>>IF __unix = 1`, `>>EVALUATE __unix` with `>>WHEN 1`, `$IF __unix = 1`, `$IF NOT __unix DEFINED` | no value / no value | refused for that reason, as with a platform: the names have no value, and `$IF` has no `NOT`. To tell the platform would not help |
| `>>DEFINE X AS __unix` | an error / `X` is defined | refused |
| in a branch which is left out, and in a `>>WHEN` behind the branch taken | not read | runs |

`__native`, `__jvm` and `__dotnet` are always known, so nothing changes for them; nor for a source with a platform, for Micro Focus before 9.0, and for other dialects, where the names are ordinary ones which nothing defines.

**Whether `>>IF` knows these constants is told on no page.** The sentence stands on the pages of `$IF` and `$DISPLAY` (HRLHLHCOMP0N, HRLHLHCOMP0K): "use these with the conditional compilation commands". With a platform they count in `>>IF` too, as before; without one the program is refused, which is right by either reading. The message says so. Searched: [the record](../docs/evidence/micro-focus.md#mf-platform-constants-in-iso-conditions).

### Steps

1. **`ConditionalCompilation::on_each_platform(text, is_iso, work)`** (`crates/cobaltite-cobol/src/sources/conditional_compilation.rs`) takes the place of `has_not_known`. `work(&self)` gives `Result<T, String>`; the function gives `Some` of a result, or `None` where the platforms differ.
   - No name of `not_known` is in `words(text)`, or one of them is in `variables` (`--define`): `Some(work(self))`, once.
   - Else for each name of `not_known`: put it into `variables` without a value, call `work`, take it out again. That is just what a platform and `--define` do, so a reading cannot differ from the run with that platform. With `is_iso` a name of `taken_away` is not put in.
   - The results are equal: that one. All are errors: that of the reading which defines the first of the names in the text. Else `None`.
2. **`taken_away`**, a new set: `define_of_micro_focus` puts the name in for `OFF`, and for `PARAMETER` without a value. A later `>>DEFINE` with a value needs nothing, as `mf.variables` is asked first.
3. **`condition_of` and `when`** do what they did after `has_not_known` in `work`, `when` with the operand of its `>>EVALUATE` worked out anew from `subject`, as it can be one of the names. `Some` goes through `settled`. `None` marks the node of the condition with `notKnown`, as `has_not_known` did, and is an unclear branch as before.
4. **`define_of_micro_focus`** works out the value in the same way. `None` marks the `define` node, and the variable becomes `Typed::Unknown`.
5. **`platform_condition`** (`crates/cobaltite-semantics/src/build.rs`) asks for the mark wherever it is below the directive, not for the child `mf`. So a form cannot be forgotten: who marks is refused. The `$` is put before the text for a directive with the child `mf` alone, as in `shown`; `>>` is in the tree. It is the only place which tells it, so there is one message for a directive, at the directive, with its line, its columns and the ids `check.unsupported.feature` and `run.program.not-executable`. `problems()` would give neither columns nor these ids, and `layout_checks` would switch it off.
6. **The graph** has both branches, and has to say so. `told_of_programs` (`crates/cobaltite-backend/src/semantics.rs`) takes, beside the ids of `source_units::TOLD`, each issue `UNSUPPORTED` whose node is a condition without a value. `cobaltite_semantics::leaves_all_branches(node)` tells that: a `directive` with the mark `notKnown`, or with `unclear`, which `EXEC ORACLE IFDEF UNIX` has (`is_defined`). `end` is that of the last token of the directive, as in `check --json`. A condition with an error of its own is told by the parser already.

Nothing else reads the mark: run, compiled programs, Java and `check --for` lower `Program::refused` and stop before anything runs, also where the directive is in the second program of the source; check and lint tell it as an issue. A copybook which is read by itself has no program, so nothing is told of a condition in it, as today for `$IF`: the program which copies it tells it.

### Words

| Directive | Text |
| --- | --- |
| with `$` | as before: `not supported: $IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles (HRLHLHCOMP0N, HRLHLHCOMP0K), and it is not known: ` and the remedy |
| with `>>` | `not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles (HRLHLHCOMP0N, HRLHLHCOMP0K, which tell it of $IF, and no page tells whether >>IF knows them), and it is not known: ` and the remedy |
| the remedy | `Platform::HOW_TO_SET`, then `, or give --define __windows or --define __unix` |

### Programs which give something else

| Micro Focus from 9.0 on or without a release, and no platform | Gave | Gives |
| --- | --- | --- |
| `>>IF`, `>>EVALUATE` with a condition which differs by the platform | ran the statements of both branches, and no command told it; two descriptions of an item: `X is ambiguous` | refused before the run; `check` tells it, uncertain, status 0; `check --for` refuses it, status 1; the graph has a warning |
| the same where the branches have only comments, or stand before or behind the program | ran, and rightly | refused, as with `$IF` |
| `>>IF` whose condition is the same on both, or whose name `>>DEFINE` defines or takes away | ran both branches | runs the right one |
| `$IF __unix DEFINED` after `$SET CONSTANT __unix(1)` or a level 78 of this name | refused | runs |
| `>>IF __unix = 1`, `>>EVALUATE __unix` | ran both branches | refused, as with a platform |
| `$IF __unix = 1`, `$IF NOT …`, `… OR …` | refused for the platform | refused for what is wrong in it |
| the graph of `$IF __unix DEFINED` and of `EXEC ORACLE IFDEF UNIX` | both branches without a word | with a warning in the manifest |

**Way out:** `platform = 'windows'` or `'unix'` in a rule file, or `--define __windows` or `--define __unix`. [The guide](../docs/using/directives.md#conditions-of-if-and-if) gets the first three rows in its table of conditions, with an example, its message and both ways out, which `guide_directives.rs` runs; `docs/using/other-results.md` one row; `docs/ai/graph-export/units.md` the new warning; each in en, zh and ja. `docs/dialects/compatibility-notes/strict-mode.md` (the three languages) and the comment of `Dialect::predefined` say that the pages of 10.0 and 11.0 no longer tell of the constants. The English pages of 11.0 and 12.0 do (F_OHIvRdNqw_07PRG8U6Yw, 92iUBR5~NysOsdQ2WkhOnw); only the Japanese ones of 10.0 and 11.0 do not. This is corrected.

## A COPY or REPLACE left in the text

**A program with a COPY which was not done does not run, wherever the statement stands**: run, compiled programs, Java and test refuse it before anything runs, in every dialect, with and without preprocessing. Compiling a text with COPY is "logically equivalent to the processing of all COPY statements before the processing of the resultant compilation group" (HRLHLHCOMP02; Enterprise COBOL 6.5 Language Reference, p. 704), so without the text of the copybook it is another program. The same holds for REPLACE.

What counts as left, in the syntax tree of the program:

- `copyStatement` for which `is_copied` is false: no preprocessing, or `handle_copy_statement` gave `false`, for whatever reason (missing, recursive, an operand or a phrase which is refused, not readable). COPY RESOURCE counts as copied.
- `replaceStatement` without `is_applied()` and without the child `off`. REPLACE OFF alone changes nothing: where every REPLACE before it is refused, it needs no refusal of its own.
- A COPY in a comment, in a literal, in a branch of `$IF` which is not taken, or in a comment-entry is no such node, and the program runs.

EXEC SQL INCLUDE, `-INC`, `++INCLUDE`, BASIS and INSERT on lines of program text are refused already by the places which read them. The one hole is `++INCLUDE` in a comment line (step 4).

### Steps

1. **One list has them, `Program::gaps`** (`crates/cobaltite-semantics/src/build.rs`), and one function, `is_left(node)` of `cobaltite-core`, which the parser uses too, tells whether a node is one. The order in which `gaps` is filled stays, as `certainty()` depends on it: a mistake which it judges while the entries are read (the [table below](#what-check-and-lint-tell-otherwise) has the other kinds) is certain before the first gap, and not behind it.
   - `environment` and `DataBuilder::walk` add a node where they come to it, as today for COPY as an entry of its own; REPLACE is new there.
   - A COPY in a data description entry is added by `gap()` once the entry itself has been looked at. So a mistake in the entry before the COPY, such as its level, stays certain.
   - `collect_procedures` adds what it adds today.
   - At the end of `program()`, a new function `left_in_text(unit)` adds what is not in the list yet (`Rc::ptr_eq`), in the order of the text: below the unit, in sentences too, but not below a nested unit (`is_unit`, which has its own `Program`). So no place of the grammar is forgotten, and no statement is there twice. The lowering cannot be relied on for sentences: it skips those of a USE FOR DEBUGGING section without WITH DEBUGGING MODE as comments, but COPY and REPLACE are done there.
   - A REPLACE holds up to the end of the separately compiled program (HRLHLHCOMP03). So `program()` begins the list of a contained unit with the REPLACE statements left before it in the units around it (`replaces_before`). One before or between programs makes a unit without a heading which contains all programs behind it: it counts in the first of these alone.
2. **The entry with the COPY in it.** `DataBuilder` marks its item as `incomplete`, as a COPY behind it does, and as `lacks_clauses`, which an item with its type gets too. `layout.rs` gives an item with `lacks_clauses` no length (`?`), before the clauses are looked at and without an issue: the copybook can bring PICTURE, USAGE or OCCURS. An item which is only `incomplete`, as `05 A PIC X.` before `COPY M.`, keeps its length. So "the length of X is not known: no PICTURE" is not told any more for `01 X COPY M.`, where nothing is wrong with the entry. An item which redefines it or comes behind it in a group has no offset either, as after any unknown length.
3. **Who asks.** All read `gaps`, as today:
   - `Lowerer::check` (`lower.rs`) and `prototypes::errors` refuse the program. Both take the text from one new function `missing(node)` in `crates/cobaltite-ir/src/syntax.rs` (below). run, compile, java, test, `ir` and `check --json --for` all lower, so none has a rule of its own.
   - `lower.rs` returns before `check` for a unit without a heading ("what starts here is not a program"), as a COPY or REPLACE between two programs makes one, and for one without a PROCEDURE DIVISION, which can be in the copybook. Both returns give the errors of `gaps` first, then their own.
   - `unsupported(node)` in the same file gives the text of `missing` where the node is a COPY or REPLACE left in the text, or a `compilerStatement` which has one. So a COPY in a sentence or in an FD, which the lowering refuses at its place, has the same words, and `fail` keeps one of the equal errors, that of `gaps`. So does an item which has no length or place because a COPY is in an entry of its record (`copy_left_in_record`): the record and each statement which uses it give the error of the COPY, at the COPY. `REPLACE OFF` in a sentence without preprocessing keeps `not supported: REPLACE OFF.`
   - lint (DAT010, the rules of flow, files and CICS), the certainty of the messages of `check`, and the statements which the graph takes as never executed hold back what they cannot know. The graph has the data flow of the statements which are there, as for every other missing copybook, and its warning and the vertex of the copybook tell what is missing. Their code is not changed; what they tell of these programs is ([below](#what-check-and-lint-tell-otherwise)).
4. **`++INCLUDE` in a comment line without preprocessing.** `CopyInclude::library_include` makes a directive tree of such a comment, which is not applied and which the options refuse. Its part "is this comment a `++INCLUDE`, and which tree is it" becomes a function of its own. A small source, `IncludesInComments`, calls it in the branch of `cobol_tokens_with_codes` (`crates/cobaltite-parser/src/tokens.rs`) without preprocessing, behind the comments, and follows the directives in the source as `CopyInclude` does. It is left out with `reading.as_written` (the formatter) and without PANVALET"2". The refusal and its words are those which exist.
5. **`check`, lint and graph say it once.** With preprocessing they tell today why each statement was not done, and nothing is added. Without it, and when not executing, `CobolParser` adds one `Problem` for the file to `ParseResults::preprocessing` (and its text to `preprocessing_problems`), at the place of the first statement. It counts the COPY and REPLACE nodes above, here also those in sentences and nested programs, and each `execSQLStatement` which begins with EXEC SQL INCLUDE, other than of SQLCA and SQLDA, whose items are known, and of those which IGNOREEXEC makes comments (`Dialect::ignored_exec`). A COPY in text which the grammar skips into a node `unknown`, as in `88 T1 COPY NOTHERE.`, counts too, but not in an EXEC block, where it can be a word of a statement which is not known; other skipped text has its own findings. The function, `statements_not_read`, is public, and `GrammarParser` of `crates/cobaltite-backend/src/parser.rs`, the parser of the desktop without preprocessing, calls it too: it returns the `Problem` in `ParseOutcome::preprocessing`, which is always empty there today, and its text in `warnings`, as `PreprocessingParser` does. The graph and the key of the unit read only the first. From there it goes the way of a missing copybook: standard error, `check.preprocessing.problem` of `--json`, the warnings of the graph, the key of the unit. It is a warning, and does not change the exit status by itself. `parse` tells it on standard error too; `query`, `batch`, `format` and `detect` print no such messages for a file which parses.

The stage of the parser for a COPY or REPLACE which another one made (`not_done` in `parser.rs`) stays as it is: with preprocessing it comes first, with its own reason.

### Words

| Where | Text |
| --- | --- |
| COPY, and EXEC SQL INCLUDE in `gaps` | `something is missing here: COPY NOTHERE. (its text is not in the program: copybooks are read with --preprocess, or in a project without expand = false; where they are read, another message tells why this one was not taken)` |
| REPLACE | `something is missing here: REPLACE ==XX== BY ==YY==. (it was not done: that needs --preprocess, or a project without expand = false)` |
| any other node of `gaps` | `something is missing here: ` and its text, as before |
| the `Problem`, one statement | `COPY NOTHERE. in line 5 was not read, so what it brings in is not known here: give --preprocess, or in a project remove expand = false` |
| the `Problem`, several | `COPY NOTHERE. in line 5 and 2 more statements of COPY, REPLACE or EXEC SQL INCLUDE were not read, so what they bring in is not known here: give --preprocess, or in a project remove expand = false` |

The text of the statement is `shortened`, as in `unsupported`.

### Programs which ran and now stop

| Program | Gave | Way out |
| --- | --- | --- |
| COPY behind a clause of a data description entry (`01 X PIC X(4) COPY VAL.`, any level, in each section of data and in a nested program), run without `--preprocess` | ran without the text: no VALUE, no OCCURS | `--preprocess`, or remove `expand = false` |
| the same with `--preprocess`, copybook missing, recursive or refused | ran, with a message about the copybook | what that message says |
| REPLACE outside the sentences of the PROCEDURE DIVISION, or in a USE FOR DEBUGGING section without WITH DEBUGGING MODE, run without `--preprocess` | ran with the text as it was before REPLACE | `--preprocess`; or take REPLACE out where it changes nothing |
| COPY in a USE FOR DEBUGGING section without WITH DEBUGGING MODE, without `--preprocess` or with a copybook which is missing | ran, as the section is not executed | `--preprocess`, or what the message about the copybook says; or take the section out |
| `++INCLUDE` in a comment line with PANVALET"2", run without `--preprocess` | ran without the file | `--preprocess`; or `NOPANVALET-INCLUDES-IN-COMMENTS` where it is only a comment |

### What check and lint tell otherwise

For a program with a COPY or REPLACE which was not done, in a sentence too, some findings are not certain any more. For REPLACE that holds in the programs which it covers. With no certain one left, the exit status of `check` and `lint` is 0 and not 1, as for every other missing copybook (docs/using/lint.md, "uncertain"). `check --json --for` ends with 1, as the program cannot run.

| Finding | Before | Now |
| --- | --- | --- |
| `01 X COPY M.`: the length of X is not known: no PICTURE | problem, 1 | not told; the warning about the copybook, 0 |
| a name which is not defined, anywhere in the program | problem, 1 | uncertain, "it may be in a copybook", 0 |
| found while the entries are read (an item without a level 01, level 88 without an item, REDEFINES, RENAMES, a record without its CD): before the statement | problem, 1 | problem, 1 |
| the same behind the statement | problem, 1 | uncertain, 0 |
| found after the whole data division (PICTURE of a group, a length which is not known): before or behind the statement; for one in the PROCEDURE DIVISION a length alone | problem, 1 | uncertain, 0 |
| DAT003, DAT010 and others which need the whole program | told | not told |

The guide [tells users who is affected](../docs/using/copybooks.md#a-copy-which-is-not-done-stops-the-program), with an example; `guide_copybooks.rs` runs it and each row of its tables. The programs of the table of cases are in `apps/cobaltite-cli/tests/copy_left.rs`.

## Known limits

- A block on the platform whose branches have only comments stops the program too, though both give the same. It is not looked at what is in the branches, as for `$IF`; one setting for the project lets it run.
- With a platform, `>>DEFINE __unix AS PARAMETER` without a value leaves the name defined on UNIX. By the page it is not defined (GUID-1A4F8633). Not yet: the names of the platform and those of `--define`, which do give a parameter its value, are not told apart (`MIF-073`).
- With OSVS a COPY in a comment-entry is processed (HRLHLHCOMP02). One which cannot be done there is told, and the program still runs, as the statement is then a word of the comment in the tree. Without preprocessing nothing is told of it.

- `::` of a qualification is two text-words, so `==:==` matches in `A::B`, as with cobc 3.2. The page of Micro Focus takes the colons of the invocation operator out of the separators (HRLHLHCLANU904), and does not tell what they are for REPLACE.

What no page read for the table tells has rows of state `unsettled`:

- whether the outer REPLACING replaces the name of an inner copybook;
- a second `$ELSE` of one `$IF`, refused at every level as `USR011`;
- a quotient which is no integer in `>>DEFINE`, `>>IF` or `>>EVALUATE`, refused at every level as `USR014`;
- characters in column 7 which are no indicator, and `*>` right after a period;
- REPLACE of the text of EXEC SQL, refused as `USR013`: the guide of Pro\*COBOL does not mention it, and the page of the CP preprocessor does not tell which text Pro\*COBOL reads. A replacement which makes or takes away an EXEC SQL is one too;
- `>>DEFINE` with a release whose pages do not have it.
