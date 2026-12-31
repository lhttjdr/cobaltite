# The formatter, lint and the remarks of check

The cases are in [cases/format-lint.tsv](cases/format-lint.tsv). What a user sees is in [formatter.md](../docs/using/formatter.md) and [lint.md](../docs/using/lint.md).

## 1. Purpose and limits

- `cobaltite format` changes the layout of a source and nothing else: the program after it has the same syntax tree and gives the same result.
- `cobaltite lint` and the remarks of `check` name places which are likely wrong. A hit on a program which is right is a defect of the rule, unless the rule is one of style, which the page of the rules says.
- Both are for all dialects and source formats. The rules `SQL` are for Pro\*COBOL and OpenESQL, the rules `CIC` for CICS.
- A row whose state is `defect` states what the page has, not what the program does now.

## 2. Parts

| Part | Where |
| --- | --- |
| The formatter, its layout and its comparison | `apps/cobaltite-cli/src/format.rs` |
| The rules, one file for each theme | `crates/cobaltite-lint/src/rules/data.rs`, `flow.rs`, `sql.rs`, `cics.rs`, `file.rs` and others beside them |
| Tests of the formatter; of programs before and after it | `apps/cobaltite-cli/tests/format.rs`, `apps/cobaltite-cli/tests/format_corpus.rs` |
| Tests of the rules; of the command | `crates/cobaltite-lint/tests/lint.rs` and others beside it, `apps/cobaltite-cli/tests/lint.rs` |

Run, compiled programs and Java have no part in it: these columns are `n/a`, and a row about a rule or a source which was seen has `yes` under `check`.

## 3. Data and states

- The formatter reads the source as written, before COPY and REPLACE take effect. Where a compiler takes characters away (`NULL-ESCAPE`, `NODBSPACE`), its tokens keep them (`CobolParser::parse_as_written`), and what is behind the x"1A" of `EOF-1A` is put aside and written back. A sentence is laid out as a whole when nothing in it has to keep its line; else line by line.
- The comparison (`shape`) holds nodes and words of both trees, without spaces, ends of lines and the sequence and identification areas; each line of an EXEC block with the spaces inside it; and with `--case` the reserved words as they are to be written, all others as they were. It is made of what a compiler reads, and, where that is not all of the text, of what is written too. Control characters and double-byte spaces are compared by themselves.
- A rule has a state (off, info, warning, error) by its default, the settings, `--rule`, and the comments in the source, the later one wins.

## 4. Steps of the formatter

1. Decode; refuse an encoding which would not give the same bytes back.
2. Parse; refuse text which is not understood.
3. Lay out, break lines past the margin, move EXEC blocks as a whole. A block with a tab which the reader made spaces of, behind the first text of a line, is not moved, and its lines are written with their tabs (`lines_with_tabs`): USQ052 is still asked, and the tab keeps its stop.
4. Parse the result and compare; refuse when something differs.
5. Encode, compare the bytes of the literals, write.

Nothing is written when a step refuses.

## 5. Decisions

- The comparison is the last guard and not the reason why a layout is right: each place which moves text keeps it by itself.
- **A space next to punctuation stays where taking it away would give a picture another end** ([data-descriptions.md](data-descriptions.md#where-a-picture-ends)): `PIC 99, .` is not `PIC 99,.`. `space_between` goes by the text alone, for all code, before its other rules: there is a space if the two tokens were apart and
  - the one before is `,` or `.`, and the next one is `,`, `;` or `.`; or
  - the next one is `,` or `.`, and anything but a blank stands right behind it: a word, as in `PIC 99 ,VALUE 5`, a digit, or punctuation. Both callers have to find this out from the tokens which follow, with `behind`.
- A file whose tokens do not have all of its text is refused (`written_back`), as writing the tokens would lose the rest. So a new thing which the reader takes away is found and not lost.
- What follows `::` is the name of a member, never a reserved word, also where the grammar has no node for it.
- A tab is spaces for the reader, so a tab behind x"00", which `NULL-ESCAPE` escapes (GUID-4B78F3D5), cannot be written back and is refused.
- A free source has its comment and debugging indicators in column 1 (`XXEVosWDQ2d60fSqs5d3mw`), and directives begin there with `$`, so no other line may begin there with `*`, `/`, `$` or `D` and a space: neither one of a statement nor one of an EXEC block. A line of an EXEC block which is marked so in column 1 stays there.
- A rule about a status (`SQL005`, `FIL001`) asks whether control reaches a test (`rules::tested_after`). It goes into what a PERFORM executes and comes back to that PERFORM; from the end of a paragraph which it did not enter so, it goes back to every PERFORM which ends there. The condition of a PERFORM WITH TEST AFTER is tested behind what it executes, so a statement there which overwrites the status comes first. SQLCODE and SQLSTATE count as whole names outside literals. One path to a test is enough, so the rules rather miss a finding than report a wrong one.
- `FLW004` leaves out a paragraph which falls into the next one only where one PERFORM executes both, by `THRU` or as paragraphs of the section it names: that is what the PERFORM asks for, and `PERFORM X THRU X-EXIT` would be reported each time.
- Only spaces and tabs are layout: a double-byte space or a form feed stays wherever it is, also at the end of a comment or of a line of EXEC.
- The rules read words by `text_of`, which leaves out comments and the sequence and identification areas, never from all tokens of a node.
- **What a name stands for is asked of the name itself, never of the first reference in the operand**: the groups of `N OF G` and `G::N` have references of their own, which come before it. `own_name` (`syntax.rs` of cobaltite-semantics) gives the name, for `DEPENDING ON`, the receiver of `RETURN-CODE`, `SEARCH`, `SET` in a user function and `FILE STATUS`.
- **A section used as a function is in the flow as a PERFORM** of the statement which uses it (`registers::call_functions`), before `FLW001` is told; check, lint, `flow` and the graph have the same flow.
- `FLW001` leaves out paragraphs and statements which only end or leave something (`flow::only_ends`): they are often there for the form.
- `DAT008` leaves out the places where a table, or an item of one, is meant in all its occurrences (`is_whole_table` of `types.rs`): in phrases of JSON and XML only an item of the group, and an indicator with the tables of the indicated item (`is_of_all_occurrences`), as others need their subscripts.
- A condition-name of `SQLCODE`, `SQLSTATE` or a FILE STATUS item is a test of it.
- `POP HANDLE` is not reported by `CIC002` and `CIC004`: it has INVREQ only without a `PUSH HANDLE` before it.
- `FIL001` and `SQL005` take a MOVE of the status, `SQLCODE` or `SQLSTATE` to an item which some condition of the program tests as a test: common error paragraphs get it so. They can miss a copy which is tested for another statement only.
- `FIL003` tells a WRITE only where its result is the record area alone, by the condition which the lowering uses: [files.md](files.md#the-remark-fil003-a-write-without-advancing-beside-one-with-it).
- What a statement tests is looked for in its own part, without the statements in it: an `IF SQLCODE = 0` with SQL in a branch is a test.
- `WHENEVER` is taken by its place in the source file, not by the flow of control or the program (Pro*COBOL Programmer's Guide 10.2, 8-15).
- A program with CICS commands and no `USING` has parameters which its source does not show (SC34-7401-00, pp. 34, 89), so a `CALL` of it is not compared with them.
- `RETURN` without options is not reported by `CIC002` and `CIC004`: its conditions are about its options, and it would be reported in every program.

## 6. Refusals

| What | Where |
| --- | --- |
| Text which the parser does not understand | step 2 |
| A character which would get another code | steps 1 and 5 |
| Text which the tokens do not have, as a tab behind x"00" | before step 3 |
| A renumbered sequence number past the area | step 3 |
| A result with another tree, told as a defect of the formatter | step 4 |

## 7. Known limits

- A section used as a function in FROM, BY or UNTIL of a PERFORM is in the flow right behind the start of the statement, whatever phrase has it: before each round, but `WITH TEST AFTER` in line only once, before the first one; and the item of VARYING gets its FROM after it. The page evaluates each phrase at its own time (HRLHLHPDFB01). `run` refuses such programs, so only check, lint, `flow` and the graph have this order.
- `check`, `lint` and `analyze` read debugging lines as comments, also `WITH DEBUGGING MODE`, where `run` takes them as text (OLC-082).
- The translator of CICS gives a program without `USING` exactly two parameters, but they are taken as not known. So `CAL002` does not report a `CALL` of it with more than two arguments, nor one with arguments of another size.
- Level numbers below 01 are not indented by their depth: all begin at the same column.
