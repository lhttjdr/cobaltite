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
- **REPLACE ends with the separately compiled program** (HRLHLHCOMP03): its `END PROGRAM`, not that of one nested in it. Which dialects: [below](#where-replace-counts-and-how-far).
- **In a comment-entry COPY and REPLACE are words of the comment** (HRLHLHCOMP02, HRLHLHCOMP03). For REPLACE this holds in every dialect. For COPY each dialect has its page, asked by `Dialect::has_no_copy_in_comment_entries` (CPR-092, CPR-093, GRI-058):

  | Dialect | COPY in a comment-entry | Source |
  | --- | --- | --- |
  | Micro Focus | text; done with OSVS and DOSVS | HRLHLHCOMP02, by the marks ANS85 and OSVS; DOS/VS COBOL is as OS/VS COBOL but for what HRLHLHDDVS01 lists |
  | IBM | text | "If the word COPY appears in a comment-entry, or in the place where a comment-entry can appear, it is considered part of the comment-entry": Enterprise COBOL 6.4 Language Reference, p. 692; the same in each one from COBOL for OS/390 2.2 to 6.5 |
  | ILE COBOL | text | the same sentence: 7.5 Language Reference, p. 537 |
  | ISO 1985 | text | X3.23-1985, XII-2, rule 10. In the standard before it "was an undefined situation" (p. XVII-59, change 16). SM103A of the NIST suite has such a COPY, behind `SECURITY.`, but none of its six tests asks for it, and it passes either way |
  | NonStop | text | HPE COBOL Manual for TNS/E and TNS/X, p. 525 |
  | Fujitsu | text | "語COPYを注記項、注記行または文字定数の中に書いた場合、語COPYは、それらを構成する文字列の一部とみなされます": B1WD-3442-06, PDF page 445, rule 13; the same in B1WD-1361-03 and -06 |
  | RM/COBOL | text | "A COPY or REPLACE statement within a comment-entry is considered part of the comment-entry": 12 Language Reference Manual, p. 53; the same in 7.5 to 9 |
  | GnuCOBOL | text | cobc 3.2, measured: no copybook is asked for, and `cobc -E` leaves the entry out |
  | ISO from 2002 on | done | no comment-entries; a COPY can stand wherever a character-string or a separator can: FCD 1989:2001, 7.1.2.2 |
  | ACUCOBOL-GT | done | "may be used anywhere a separator may occur": 8.1.3 Reference Manual, PDF page 30; its pages on comment entries (PDF pages 23, 52) do not name COPY |
  | Hitachi | done | a comment only with `-Compati85,IDParag` (3021-3-602-50, PDF page 807), which Cobaltite does not know |

  A source without a dialect follows IBM. In area A the word ends the comment-entry, so a COPY which begins there is one in every dialect: columns 8 to 11 (CPR-094).
- **What stands behind a statement on its line is read as if it stood on a line of its own**: [below](#what-stands-behind-a-statement-on-its-line).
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

## What stands behind a statement on its line

**COPY, EXEC SQL INCLUDE and REPLACE are each looked for by a stage of its own, which reads line by line. Once a stage has found its statement, done or not, the rest of the line goes back to its source and is read again, as a line of its own.** So all that holds for a line holds for the rest: another statement, `END PROGRAM`, `EXEC SQL`, a comment-entry. No list says what may follow.

- REPLACE stands "anywhere … a character-string or a separator" can stand, behind a space, and ends with a period (HRLHLHCOMP03); for IBM behind a separator period (Enterprise COBOL 6.4 Language Reference, p. 700). The period of a REPLACE is one. EXEC SQL INCLUDE can be mixed freely with other statements (Oracle Pro\*COBOL Programmer's Guide 26, 2.1.3). Neither page has a rule on lines.
- cobc 3.2 does all of them (measured).

### Steps

1. **`statement::unshift_all(source, line)`** (`crates/cobaltite-parser/src/preprocessing/statement.rs`) puts a line back, its last token first. It is `CopyInclude::unshift_all`, moved; the three stages call it. The rest is shorter each time, so there is no loop. It comes back from `Unseen` of the stage before, behind the counting of that stage, so `Block`, `Places` and `DebuggingMode` see each token once.
   - For the `Places` of `Replace` and of its `Block` the rest begins a line: `Places::begins_line()`, a new function, sets `on_line` to false, and `nxt1` calls it on both when it puts the rest back. So a header behind a REPLACE is one also where a word stands before the REPLACE: in `PROGRAM-ID. T. REPLACE …. AUTHOR. ME. REPLACE OFF.` the last three words are the comment, as if `AUTHOR` began a line, and the program runs as before. Without it the program would stop.
   - `begins_line()` also ends a comment-entry which was open, as a REPLACE is only found outside of one. `Places` does not see its words, so without this the entry before a REPLACE in area A would go on behind it, and `REPLACE OFF.` there would be a word of the comment, without a message (RPL-094, RPL-095).
   - The end of the line is in the rest, so `Places` sees it now. Until now it did not, and `AUTHOR` on the line behind such a REPLACE was no header: a REPLACE in its comment was done.
2. **`Replace::nxt1`** (`replace.rs`):
   - done: `handle_replace_statement` does not take the line any more. It puts the tree and its `ReplacementData` into `pending`, then `nxt1` puts the rest back. `pending` is emptied before the next line is read, so the order of the text stays. The next REPLACE is a tree when `Replacing` sees it, so the first one does not change its operands.
   - not done (it does not parse, or an operand is refused): its words go on as text, as today, and the rest goes back. `block` and `places` do not see the words of the statement: `EXEC SQL` in its pseudo-text begins no block.
   - no period up to the end of the source: nothing is left to go back, as today.
3. **`SqlInclude::nxt1`** (`sql_include.rs`): where the INCLUDE is not done, its words go on and the rest goes back. The rest is never more than the end of one line, as `get_sql_include_statement` takes another line only when the one before is used up; so a member which is put on the stack comes before all that is behind its INCLUDE. An INCLUDE which does not parse, as `EXEC SQL INCLUDE A B END-EXEC`, gets the `Problem` `Could not parse EXEC SQL INCLUDE A B END-EXEC` with its place, as COPY and REPLACE have it (the graph shows the place, `check` the file): `check` told nothing of it but by the names which were missing behind it.
4. **`CopyInclude`** has the rule already, in the stack where the COPY is done and with `unshift_all` where it is not.

The reason "the text which COPY REPLACING or REPLACE makes must have no COPY and no REPLACE statement" in `parser.rs` stays. It is told only where it is true: a statement behind a REPLACE is no longer left in the text.

### A line begins with a statement

**The start of the rest counts as the start of a line, so a statement may begin right behind the period, without a space**: `REPLACE ==A== BY ==B==.REPLACE OFF.` is done in every dialect, as `COPY A.COPY B.` and two INCLUDE are today. cobc 3.2 takes it (measured). The pages of Micro Focus and IBM want a space there. They do not tell what happens without it; there is no second reading of the text, so it is not refused.

## Where REPLACE counts, and how far

| Question | Default | Otherwise |
| --- | --- | --- |
| In which columns | The word `REPLACE` and the period which ends the statement count in the area of program text alone (`Tag::PROGRAM_TEXT_AREA`), as the word `COPY` does. Columns 73 to 80 of fixed format are left out (HRLHLHCPRO01U070; cobc 3.2) | - |
| In a comment-entry | It is a word of the comment, in every dialect: HRLHLHCOMP03; Enterprise COBOL 6.4 Language Reference, p. 700; X3.23-1985, XII-6; RM/COBOL 8.0 Language Reference, p. 1-42; cobc 3.2 (measured). NonStop, p. 533; Hitachi, COBOL2002 3021-3-602-50, PDF page 807. For a source without a dialect the rule of the standard holds | - |
| Up to where | The next REPLACE or the end of the source, as before: GnuCOBOL (cobc 3.2, measured); the standard from 2002 on (FCD of 2001, 7.1.3, rule 5; N4561 of 2010, 7.2.3, rule 5: "the end of the compilation group"); Hitachi and ILE COBOL (Known limits); a parse without a dialect, which only a call of the library makes: the commands and the graph take IBM where none is given | The end of the separately compiled program, for the dialects whose page says so: Micro Focus (HRLHLHCOMP03), IBM (Enterprise COBOL 6.4, p. 700), the standard of 1985 (X3.23-1985, XII-6), Fujitsu (B1WD-3477-04, 7.2), RM/COBOL (8.0 Language Reference, p. 1-41), ACUCOBOL-GT (8.1.3 Reference Manual, p. 2-24), NonStop (COBOL Manual for TNS/E and TNS/X, p. 533) |

1. `Replace::places` is there for every source, not for Micro Focus alone. What `places.is_some()` told besides, that `>=` is one text-word, becomes the field `words_of_micro_focus` with the value which `of_micro_focus` gives.
2. `Dialect::replace_ends_with_unit()` (`crates/cobaltite-grammars/src/dialects.rs`, beside `debugging_reach`) is the last column of that row: true for `MF`, `IBM`, `FUJITSU`, `RM`, `ACU`, `TANDEM` and `ISO<2002`, false for every other name, so that a new dialect gets it only with its page. `Replace` gets it by `ending_with_unit(bool)`; `tokens.rs` gives false without a dialect. Only the line `if ended && …` asks for it.
3. `anything_up_to_replace_becomes_pending` asks for `Tag::PROGRAM_TEXT_AREA` beside the other conditions.
4. `get_dotted_statement` takes one more argument, whether the period has to be in the area of program text: true for REPLACE, false for COPY. For COPY it stays as it is: a COPY without its period takes the entry behind it without a word, so with the condition a period in column 73 would become such a loss. `CPR-091` is that defect.

The words of a REPLACE in columns 73 to 80 of its own lines are text in between, as today: such a token is one word, whatever is in it, and never two signs `=`.

### Tests

- `source_cases` runs the programs of `RPL-059` to `RPL-097`, `CPR-091` and `PCS-020` to `PCS-024`, but those of `RPL-072`, `RPL-074`, `RPL-090` and `RPL-091`, which are about `check`. A row with several programs has a letter behind its number for each, for which `has_letters` takes these prefixes from these numbers on.
- `RPL-059`, `RPL-060`, `RPL-069` and `RPL-070` also compiled and in Java, as the rows of `OLC-`: `old_copy_compiled_and_in_java_hrcdrhcdir90` takes them by id (`ALSO_IN_EACH_WAY`). The other programs need no way of their own: the parser has done all of it before the three ways part.
- `check` and the graph, in `conditions.rs`: `check_and_graph_of_what_stands_behind_a_statement_hrlhlhcomp03` for `RPL-059`, `RPL-069` and `PCS-020` to `PCS-023`, `where_replace_ends_by_dialect_hrlhlhcomp03` for `RPL-072`, `RPL-090` and `RPL-091`, and `a_block_behind_a_replace_on_its_line_rpl_074`.
- Golden at full size once, as the preprocessor changes. No file of `testdata/koopa` has text behind a REPLACE on its line, a REPLACE in a comment-entry, or one before an `END PROGRAM`, so its counts stay.

### Programs which give something else

| Program | Gave | Gives |
| --- | --- | --- |
| Two REPLACE, or REPLACE and REPLACE OFF, on one line | refused | runs |
| `REPLACE … . END PROGRAM A.` on one line, then a program with words which it names; Micro Focus, IBM, RM, Fujitsu, ACUCOBOL, NonStop, ISO before 2002 | the words of the next program were replaced | they stay. A program which relied on it gives another result, or stops where a name is not defined now |
| The same with `END PROGRAM` on its own line, in these dialects but Micro Focus, where it was right | replaced | the same |
| REPLACE in a comment-entry, as `AUTHOR. ME. REPLACE ==A== BY ==B==.`; every dialect, but Micro Focus only in the two forms below, as the others were right | the text was replaced | it stays. A program which relied on it gives another result, or stops |
| `REPLACE OFF. AUTHOR. ME.` on one line and `REPLACE … .` in area B of the next one; every dialect (RPL-097). What began behind a REPLACE on its line, a paragraph or a program, was not seen | the second REPLACE was done | it is a word of the comment |
| `PROGRAM-ID. T. REPLACE … .` with `AUTHOR. ME. REPLACE OFF.` on the next line; every dialect | the REPLACE in the comment was done | it is a word of the comment |
| `AUTHOR. ME.`, a REPLACE in area A, and `REPLACE OFF.` behind it on the line; every dialect. With `REPLACE OFF.` in area B of the next line Micro Focus alone, as it was right in the others | REPLACE OFF was a word of the comment, and the REPLACE held | it is done |
| `REPLACE` in columns 73 to 80 behind an entry | a false message, and it ran | runs without the message |
| A period alone in column 73 of the first line of a REPLACE | refused | runs |
| EXEC SQL INCLUDE behind one which is not done | refused | refused still, with the messages of the first one alone; `check` and the graph know the items and the member of the second |

**Way out** for those who relied on it: write the REPLACE again in the next program, or before the comment-entry. Told in [the guide](../docs/using/replace.md) (the rows for `END PROGRAM` and comment-entries, and "Other dialects", which names the dialects) and in `docs/using/other-results.md`, each in en, zh and ja, with an example which `guide_replace.rs` runs.

## Conditions on the platform

Micro Focus defines `__unix` or `__windows` by the platform which compiles, from Visual COBOL and Enterprise Developer 9.0 on. Which one is known if a rule file gives `platform`, or `--define` one of the names. Otherwise:

**The source is read twice at once, as on UNIX and as on Windows: each reading has its own constants, variables and branches. What both give holds. Where a directive which asks for one of the names gives different results, the program is refused, with how to tell the platform. All else in which the readings differ follows from that, and is told by nobody.** This is one rule for every directive which reads a name: `$IF`, `$ELIF`, `>>IF`, `>>WHEN` with the operand of its `>>EVALUATE`, and the value of `>>DEFINE`. All other cases follow from it:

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
| `>>DEFINE X AS 1` and `>>DEFINE X AS 2` in the two branches of `>>IF __unix DEFINED`; the same with `$SET CONSTANT K(…)`, `78 K`, and a `>>DEFINE X` in one branch alone | each reading has its own `X` | refused for the `>>IF` alone. No `X is defined already`; a later `>>IF X = 1`, `$IF K = 1` or `>>IF X DEFINED` is not told either |
| `>>DEFINE X AS 1` in both branches, then `>>IF X = 1` | true / true | refused for the first `>>IF` alone; the second one is taken |
| `>>DEFINE X AS __unix`, then `>>IF X = 1` | an error / `X` without a value | refused for the `>>DEFINE` alone |
| an error of its own in one branch, as `>>IF NOVAR = 1`; an error outside of the branches | in one reading / in both | the first is not told until the platform is; the second is told |
| in a branch which is left out, and in a `>>WHEN` behind the branch taken | not read | runs |

`__native`, `__jvm` and `__dotnet` are always known, so nothing changes for them; nor for a source with a platform, for Micro Focus before 9.0, and for other dialects, where the names are ordinary ones which nothing defines.

**Whether `>>IF` knows these constants is told on no page.** The sentence stands on the pages of `$IF` and `$DISPLAY` (HRLHLHCOMP0N, HRLHLHCOMP0K): "use these with the conditional compilation commands". With a platform they count in `>>IF` too, as before; without one the program is refused, which is right by either reading. The message says so. Searched: [the record](../docs/evidence/micro-focus.md#mf-platform-constants-in-iso-conditions).

### Steps

1. **Two readings** (`crates/cobaltite-cobol/src/sources/conditional_compilation.rs`). What `ConditionalCompilation` is today becomes `Reading`, with the same functions; `ConditionalCompilation` holds `readings: Vec<Reading>` and has the functions which `CompilerDirectives` calls today. There is one `Reading` until a directive comes whose words have a name of `not_known` and none of these names is given by `--define`. Then the one is cloned, before it sees the directive: `readings[0]` is as on UNIX, `readings[1]` as on Windows. So the second reading is there only where a source asks for one of the names while the platform is not known, and from that directive on; every other source is read once, as before, and parsed once. For the clone the closures of `MicroFocus` are `Rc<dyn Fn>` in place of `Box`, and `Level78` and `OfMicroFocus` derive `Clone`.
2. **The name of the platform in a `Reading`** is `platform_name: Option<String>`, not an entry of `variables`: `constant(name)` and `variable(name)` ask for it where they ask for `variables` today, and give a constant without a value. `define_of_micro_focus` with `OFF`, or with `PARAMETER` without a value, sets `platform_name_off`, which `variable` alone regards. So the name is gone for `>>IF` and stays for `$IF`.
3. **`saw(directive)`** gives the directive to each reading and compares what each noted of it: `asked`, a new field, is `None` where the reading is in a branch left out, else the value of the condition or of `>>DEFINE`, or that there is an error; and the problems which it added.
   - The words of the directive, for `>>WHEN` with those of `subject`, have a name of `not_known`, and the values of those readings which asked differ, an error and a value included: the node of the condition, or `define`, gets the mark `notKnown`, as today from `has_not_known`, which goes.
   - A problem which every reading added with the same text is told, once. Where the directive has a name of `not_known`, the texts may differ: that of the reading whose name comes first in the directive is told (`it is defined without a value` for `>>IF __unix = 1`). All others are dropped, as `>>IF X = 1` behind `>>DEFINE X AS __unix`, which has another error in each reading: the program is refused for the platform, and with the platform the problem is told. A block without its end has none on either platform, so `end()` tells each once, with the words of the reading whose text goes on, as on UNIX where both do: they differ only in the remark on what is left out.
   - `told` (`$DISPLAY`, a lone `$END`) is that of the reading whose text goes on; for `Every` it is joined, each text once. So nothing is shown of a branch which the refusal says was not read. `lines_not_done` gets each directive after which the readings do not agree on being active.
   - `is_defined` and the marks of a CBL line set their mark only if the node has none, as two readings pass there.
   Two readings can differ only behind a directive with the mark, so what is dropped or not told always stands beside a refusal.
4. **Which text goes on.** `ConditionalCompilation::branches` says it: `Every`, a line which is active in any reading, as today; or `OfUnix`, `OfWindows`, a line which is active in that reading. `line()` goes to the readings in which the line is active.
   - **A reader gets the text of one platform only if it asks for it, and only one which tells the refusals of the program may ask.** `ParserConfig` and `ParseOptions` have the field `platforms`: `All`, the default, both branches side by side, which is not parsed at all if they do not parse so; `One`, never two branches side by side, so no item with two descriptions, no second header, no sentence cut in two; `AllOrOne`, both, or one platform where both do not parse.
   - `first_which_parses`, which `CobolParser` and `GrammarParser` call around what they do today, tries `Every` for `All`; `OfUnix`, `OfWindows` for `One`; the three in this order for `AllOrOne`. The first which parses is taken, and if none does, `OfUnix` with its errors, or `Every` for `All`. It asks `CompilerDirectives::readings_differ()` after the first parse, so no other source is parsed twice. A `KeptParse` is given to the first parse alone.
   - It returns `Read`, which is `#[must_use]`: `Whole(result)`, or `OfOne { result, branches }`. Both callers have to say what they do with `OfOne`: if it does not parse, the sentence of its first error ends with the note on what was not checked, as there is no semantics which could tell it; if it parses, the mark has the platform, and the refusal gets the note (Words). `Branches::not_checked` alone has the words of the note.
   - A copybook which is read by itself has `All`, whatever is asked: it has no program whose refusal could tell more.

   Every reader of a source, and where it tells what it did not read:

   | Reader | `platforms` | Tells it |
   | --- | --- | --- |
   | `run`, `compile`, `java`, `test`: `config_for` for execution, `Session::outcome` | `One` | the refusal, which comes alone (step 6); the error of a source which does not parse |
   | `check` and `check --for`, `lint`: `cmd_semantic`, `Session::checking` | `One` | the refusal, uncertain; the error |
   | the editor and the open file of the desktop application: `Session::parse_text`, `parse_again`, `parse_read` | `One` | as `check` |
   | the graph: `Session::parse_file_as_check` | `AllOrOne` | the warning of the unit (step 7), with the note only where one platform was read; the error in the warnings of a unit which does not parse |
   | `layout`, `flow`, `uses`, `rules`: `cmd_semantic`, `rules.rs`, `Session::checking` | `All` | nothing to tell: both branches, or `Could not parse`, status 1; `rules`: `not parsed, so EXEC ORACLE OPTION may be missing here; see check`, status 1 |
   | `parse`, `query`, `unknown`, `dialects`, `format`, `Session::formatting` | `All` | the same: both branches, or `Could not parse`, status 1; `batch`: the row of the file has `false` and the error, status 1 |
   | the index of the editor and the desktop application: `with_index_of(One)`, `Session::parse_file_for` | `One` | the findings of the file, which they show, the refusal among them |
   | the index of `find` and `export`: `CobaltiteBackend::new` | `All` | nothing to tell: the calls and copies of both branches; a file which does not parse has its error there |
   | the overview: `Session::parse_file` | `All` | both branches; a file which does not parse has its error there |
   | `detect` | `All` | it has no dialect, so the names are ordinary ones |
   **A source which is read for another one is read as that one**: the purpose is handed on, and nobody sets it anew. These are all places which do so:

   | Further source | Read by | How |
   | --- | --- | --- |
   | a class whose data another gets by `WITH DATA`: `check`, `lint`, `layout`, `flow`, `uses` | `with_data.rs` of the command line | with the configuration of the command |
   | the same for the editor, the desktop application, its index, `find`, `export` and the graph | `class_sources.rs` of the backend | with `Parsed::platforms` of the file which needs it. What a worker keeps of classes is of one choice |
   | the same for `run`, `compile` and `java` | `run.rs`: they are among the sources given | as each source of the command, which refuses it itself |
   | a called program or a prototype in another file: `check` and `run` | the sources given | as each of them |
   | the same in the editor and the desktop application | their index (`link`, `Settled`) | `One`, as above |
   | copybooks, members of `EXEC SQL INCLUDE`, the program which `BASIS` edits | the stages of preprocessing | they are lines of the source which copies them, with its readings |

   A class read as on one platform which is not among the sources given has a note, as nobody else tells it: `check.objects.inherited-data`, uncertain, at the class which gets the data, `SAVINGS inherits from ACCOUNT WITH DATA, for which <file> was read, line <n> of <file>: ` and the refusal of its first condition, with what was not read. So for a class behind that one, too. For the graph (`AllOrOne`) this is so where the branches of the class parse on one platform alone: the unit of the class has the warning at its condition, and the unit which gets the data has this note (`Retained::lacks`, which `graph_shared` takes beside `told_of_programs`), as each unit is read by itself. Where both branches parse, neither the note nor a remark on what was read is there. With `All` an item with two descriptions stays two items; `layout`, `uses` and the graph show both, and a use of the name is one of each.
5. **`platform_condition`** (`crates/cobaltite-semantics/src/build.rs`) asks for the mark wherever it is below the directive, not for the child `mf`. So a form cannot be forgotten: who marks is refused. The `$` is put before the text for a directive with the child `mf` alone, as in `shown`; `>>` is in the tree. It is the only place which tells it, so there is one message for a directive, at the directive, with its line, its columns and the ids `check.unsupported.feature` and `run.program.not-executable`. `problems()` would give neither columns nor these ids, and `layout_checks` would switch it off.
6. **It comes alone.** `lower_as_noting` (`crates/cobaltite-ir/src/lower.rs`), through which every lowering goes, begins with it: if a program of the model has a refusal whose node is `cobaltite_semantics::differs_by_platform(node)`, a `directive` with the mark `notKnown`, it gives these refusals of all programs and nothing else. So run, compiled programs, Java and `check --for` stop before anything runs, also where the directive is in the second program, and tell no error of the one branch which was read.
7. **The graph** has both branches, and has to say so. `told_of_programs` (`crates/cobaltite-backend/src/semantics.rs`) takes, beside the ids of `source_units::TOLD`, each issue `UNSUPPORTED` whose node is a condition without a value: `differs_by_platform`, or a directive with `unclear`, which `EXEC ORACLE IFDEF UNIX` has (`is_defined`). `end` is that of the last token of the directive, as in `check --json`. A later directive in which the readings differ has both branches too; the warning of the first one stands for it. If the graph had to take the text of one platform (`AllOrOne`), the same warning tells of it, with the note on what was read.

A copybook which is read by itself has no program, so nothing is told of a condition in it, as today for `$IF`: the program which copies it tells it. All its branches are read (step 4), so a mistake in any is found.

### Tests

- `source_cases` runs the programs of `MIF-049` to `MIF-084`, and `old_copy_compiled_and_in_java_hrcdrhcdir90`, which takes them by id, does so compiled and in Java. A row with several programs has a letter behind its number for each.
- `conditions_on_the_platform_in_check_lint_and_the_graph_hrlhlhcomp0n` asks of each of them that the refusal is told once and alone, by each command, and has the columns `check` and `graph`; the graph where the program needs no options. `MIF-074` and `MIF-091` and `MIF-092` (classes): `with_data.rs`; `MIF-093`: `backend.rs`. `MIF-086` to `MIF-090`: `conditions.rs`, the editor in `server.rs`. `MIF-075`: `graph_warnings.rs`; the manifest has the one warning.
- `a_condition_without_a_value_leaves_it_uncertain_hrlhlhcomp0n_guid_1a4f8633` (`STR-358`) expects for `__unix` the entry `not understood`, which goes, as `check` reads the text of one platform. `platform_constants_not_known` and `MIF-029` stay.
- In `crates/cobaltite-parser/src/parser.rs`: `MIF-085`, which counts the `readings` and the parses which `first_which_parses` makes; and readings which differ have a mark before.

### Words

| Directive | Text |
| --- | --- |
| with `$` | as before: `not supported: $IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles (HRLHLHCOMP0N, HRLHLHCOMP0K), and it is not known: ` and the remedy |
| with `>>` | `not supported: >>IF __unix DEFINED, as Micro Focus defines __windows or __unix by the platform which compiles (HRLHLHCOMP0N, HRLHLHCOMP0K, which tell it of $IF, and no page tells whether >>IF knows them), and it is not known: ` and the remedy |
| the remedy | `Platform::HOW_TO_SET`, then `, or give --define __windows or --define __unix` |
| the note behind the remedy, where the text of one platform was read: always for run, compile, java, check, lint and the editor; for the graph where the text of both branches does not parse. The same behind the first error where no text parses | `; read as on UNIX: the branch for Windows was not checked`, or `; read as on Windows: the branch for UNIX was not checked` where only that text parses |

### Programs which give something else

| Micro Focus from 9.0 on or without a release, and no platform | Gave | Gives |
| --- | --- | --- |
| `>>IF`, `>>EVALUATE` with a condition which differs by the platform | ran the statements of both branches, and no command told it; two descriptions of an item: `X is ambiguous` | refused before the run; `check` tells it alone, uncertain, status 0; `check --for` refuses it, status 1; the graph has a warning |
| `>>DEFINE`, `$SET CONSTANT` or level 78 of one name in both branches, with another value in each | `X is defined already … needs OVERRIDE` and `Could not parse`; with a constant the value of the last branch, without a word | refused for the platform alone |
| `$IF __unix DEFINED`: what `check` and `lint` tell of its branches | of both, side by side | of the one as on UNIX, beside the refusal |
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

- **ILE COBOL: where a REPLACE ends** stays as it was, at the end of the source. Two pages of one manual contradict each other (ILE COBOL 7.5 Language Reference, SC09-2539-11): "End of the program" (p. 562) and "the entire file or until another REPLACE statement" (p. 18).
- **Hitachi: where a REPLACE ends** stays as it was. The page of REPLACE is in a book which is not here: [the record](../docs/evidence/README.md#hitachi-end-of-replace).
- **NonStop: a REPLACE on the line of an SQL/MP or SQL/MX statement** is done. The page forbids it (p. 533); it is not looked for.
- A period alone in column 73 ends a COPY statement which goes on on the next line, so a valid program is refused (`CPR-091`). Not yet: a COPY without a period has to be refused first, as it takes the entry behind it.
- A second period behind a REPLACE (`REPLACE OFF. .`) does not parse in the data division. cobc 3.2 warns and goes on.
- A block on the platform whose branches have only comments stops the program too, though both give the same. It is not looked at what is in the branches, as for `$IF`; one setting for the project lets it run.
- With a platform, `>>DEFINE __unix AS PARAMETER` without a value leaves the name defined on UNIX. By the page it is not defined (GUID-1A4F8633). Not yet: the names of the platform and those of `--define`, which do give a parameter its value, are not told apart (`MIF-073`).
- With OSVS and DOSVS a COPY in a comment-entry is processed (HRLHLHCOMP02, HRLHLHDDVS01). One which cannot be done there is told, and the program still runs, as the statement is then a word of the comment in the tree. Without preprocessing it is among the statements which were not read.

- `::` of a qualification is two text-words, so `==:==` matches in `A::B`, as with cobc 3.2. The page of Micro Focus takes the colons of the invocation operator out of the separators (HRLHLHCLANU904), and does not tell what they are for REPLACE.

What no page read for the table tells has rows of state `unsettled`:

- whether the outer REPLACING replaces the name of an inner copybook;
- a second `$ELSE` of one `$IF`, refused at every level as `USR011`;
- a quotient which is no integer in `>>DEFINE`, `>>IF` or `>>EVALUATE`, refused at every level as `USR014`;
- characters in column 7 which are no indicator, and `*>` right after a period;
- REPLACE of the text of EXEC SQL, refused as `USR013`: the guide of Pro\*COBOL does not mention it, and the page of the CP preprocessor does not tell which text Pro\*COBOL reads. A replacement which makes or takes away an EXEC SQL is one too;
- `>>DEFINE` with a release whose pages do not have it.
