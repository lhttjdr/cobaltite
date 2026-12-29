# COPY, REPLACE, conditional compilation and source formats

What the parser gets to see of the lines of a source, for Micro Focus and Pro\*COBOL. What a user sees: [the guide of copybooks](../docs/using/copybooks.md), [of REPLACE](../docs/using/replace.md) and [the guide of directives](../docs/using/directives.md). Cases: [cases/copy-replace.tsv](cases/copy-replace.tsv).

## Purpose and limits

- COPY with REPLACING, REPLACE, `$IF`, the `>>` directives, EXEC ORACLE IFDEF, fixed, free and variable format, continuation, tabs, debugging lines, Shift_JIS.
- Where a copybook is found is not here: [COPYDIR](mf-copydir.md) has a page of its own.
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
| `crates/cobaltite-parser/src/preprocessing/places.rs` | Where comment-entries are and where a separately compiled program ends, for COPY and REPLACE |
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
- **`check` tells as a warning what stops `run` here**, and a hexadecimal literal with a space in it as a problem. It takes an odd number of digits where the dialect does (`odd-hexadecimal-digits`), by the function which the program is lowered with. The check for a COPY or REPLACE which stayed is in the parser with preprocessing alone: without it none is done, and the desktop has a parser of its own for that only.
- **A closed literal continued by another quotation mark has one in it**: `"x"` and `"y"` give `"x""y"` (HRLHLHCPRO01U070).
- **REPLACE of text in EXEC SQL is the point `USR013`**: refused, or with `unguaranteed` done before Pro\*COBOL, with a warning.
- **EXEC SQL in a copybook of COPY is refused**: Pro\*COBOL reads the source before COPY is done. It has to come with EXEC SQL INCLUDE.

- **A condition of Micro Focus which is not understood stops the program.** The same holds for a block without its end, a part of `>>IF` or `>>EVALUATE` in another text (GUID-FA468BC8, GUID-6AF0F900), and a second `>>DEFINE` with another value (GUID-1A4F8633). The other dialects have their own evaluator without calculations, and stop, too, where it does not understand a condition.
- **`$IF` and its `$END` can be in two texts, a copybook and the source.** This is our reading of these pages, not a sentence about it: the text copied replaces the COPY (HRLHLHCOMP02), and `$END` ends the innermost `$IF` (HRLHLHCOMP0M). A COPY in the text which is left out is a line which is ignored (HRLHLHCOMP0N), so an `$END` in its copybook ends nothing, and the message of the missing `$END` says so. The rule that all parts are in one text is on the pages of `>>IF` and `>>EVALUATE` only. Searched: [the record](../docs/evidence/micro-focus.md#mf-if-and-end-in-two-texts).
- **A `$ELSE` or `$END` without its `$IF` is ignored, with a warning** (COBCH0650 of the messages of Visual COBOL 12.0).
- **A branch which is not taken is not looked at**: its conditions can have names which nothing defines.
- **A quotient of a directive is taken where it is an integer.** Levels 11 and 12 cut another one (lhcomp06); from Visual COBOL 5.0 on no page tells what it becomes, and it is refused as `USR014`. Values of level 78 are worked out as the program does it.
- **`$IF … SET` asks what is in effect**, whoever gave it: the dialect, `cobol.dir`, `--directives`, then each `$SET` up to that line. A directive which none of these settles, as its default depends on the platform, is refused.
- **`>>IF` fills the shorter text with spaces and `>>EVALUATE` does not**: `>>IF` follows the relation conditions (GUID-EA3F430A, HRLHLHPDF60C), and only the page of `>>EVALUATE` has a rule for lengths (GUID-6AF0F900). For `$IF` no page tells, so texts which differ only in spaces at the end are refused there.
- **Constants of level 78 are found in the lines, before COPY and REPLACE.** One whose value or name these may change, or which a program before this one has, is refused in `$IF`. So is a value whose operators give another result with LEVEL78-PREC (chq1747658133654).

## Known limits

- `::` of a qualification is two text-words, so `==:==` matches in `A::B`, as with cobc 3.2. The page of Micro Focus takes the colons of the invocation operator out of the separators (HRLHLHCLANU904), and does not tell what they are for REPLACE.

What no page read for the table tells has rows of state `unsettled`:

- whether the outer REPLACING replaces the name of an inner copybook;
- a second `$ELSE` of one `$IF`, refused at every level as `USR011`;
- a quotient which is no integer in `>>DEFINE`, `>>IF` or `>>EVALUATE`, refused at every level as `USR014`;
- characters in column 7 which are no indicator, and `*>` right after a period;
- REPLACE of the text of EXEC SQL, refused as `USR013`: the guide of Pro\*COBOL does not mention it, and the page of the CP preprocessor does not tell which text Pro\*COBOL reads. A replacement which makes or takes away an EXEC SQL is one too;
- `>>DEFINE` with a release whose pages do not have it.
