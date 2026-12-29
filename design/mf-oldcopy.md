# OLDCOPY of Micro Focus

`COPY` as the standard of 1968 has it: with the directive `OLDCOPY`, `01 name COPY member` and `77 name COPY member` put the first entry of the member in the place of the whole entry, under the name before `COPY`. Everything else about `COPY` is on [the page of COPY and REPLACE](copy-replace.md). Cases: [cases/mf-oldcopy.tsv](cases/mf-oldcopy.tsv). The code does not have this yet: every row is `no-test`, and `OLDCOPY` is refused where it is written.

## Purpose and limits

- Micro Focus only, every release, off by default (`NOOLDCOPY`, HRCDRHCDIR90). `$SET` can have it anywhere, and it counts for the `COPY` statements after it. The lists of `DIALECT` have `NOOLDCOPY`, so a `DIALECT` after it turns it off.
- Done while the lines are read. Nothing behind the parser knows of it: the text which it makes is that of `COPY member REPLACING ==01 OLD== BY == ==`, which layout, run, compiled programs, Java part, check, lint and graph read today.
- Left to others: `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE`, which the page does not name; `cobaltite find copies` and the formatter, which read the statement as it is written.

## What the pages say

| Page | What |
| --- | --- |
| zzo1742953059363 (VC 12.0), with its result | `01 PRODUCT-CODE COPY COPYPROD.` and a member with `01 PROD-CD.` and two items give `01 PRODUCT-CODE.` and the two items. "Only the data name from the copying statement will be available" |
| cmh1742952254017 (VC 12.0), HRLHLHCOMP02 | The entire entry is replaced by the text, "except that the data-name preceding the COPY statement replaces the corresponding data-name" |
| IBM GC26-3857-3, pp. 408 and 409 (`LANGLVL(1)`, to which Micro Focus refers) | The forms: `01 name COPY`; `01 [name] COPY` of a report group; `77 name COPY`; `01` or `77 name REDEFINES name COPY` |
| IBM GC28-6394-6, pp. 314 and 315 | The same forms, and for all other places only `COPY member` is replaced. With `REPLACING A BY PAYROLL B BY PAY-CODE …` the items are renamed too. The member's own name inside the member stays: `DEPENDING ON B OF A` "has not been changed" |

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-rules/directives/MF.toml` | `[OLDCOPY]`: `page = "HRCDRHCDIR90"`, `set = "any"`, and both forms, plain and with `NO`, `nothing = true` |
| `crates/cobaltite-grammars/src/dialects.rs` | `WordDirectives` gets `old_copy: bool`, set by `OLDCOPY` and cleared by `NOOLDCOPY`. `CONDITION_POINTS` gets `UDI031`, so that the level of the policy reaches the parser |
| `old_copy.rs`, new, beside `copy_include.rs` | `Entry`, which knows the entry being read, and the comparison for `REPLACING`. No access to files or to the stack |
| `crates/cobaltite-parser/src/preprocessing/copy_include.rs` | Asks `Entry` at each `COPY`, looks at the start of the member, drops the two words, or refuses. The one place which decides |
| `crates/cobaltite-parser/src/preprocessing/replacing.rs` | `RenameNames` can start inside an entry of a given level |
| `crates/cobaltite-parser/src/parser.rs` | Makes the refusals errors of the program when it is executed, warnings else |
| `crates/cobaltite-rules/unspecified/directives.toml` | The narrowed text of `UDI031` |

## Data and states

`Entry` is fed one `Data` after the other and keeps:

- `first` and `second`: the tokens of the first two runs of the sentence; `more`: whether a third began;
- `section`: `Data`, `Report` or `Screen`.

A **run** is what stands between spaces, so `:TAG:-REC`, four tokens here, is one. The rules for the next piece of data:

| Data | Effect |
| --- | --- |
| a tree, custom data, a token tagged `SKIPPED` or `COMMENT` | none |
| `-` tagged `INDICATOR_AREA` | the next word goes on the last run: names are joined only behind this stage, by `ContinuationOfLines` |
| a token without `PROGRAM_TEXT_AREA` | none |
| a space, an end of line, a comma, a semicolon | the run ends. After a period, a space or an end of line also ends the sentence: `first`, `second` and `more` are cleared |
| a period | the run ends; whether the sentence does, the next token tells. A word right after it (`VALUE 1.77`) sets `more` instead |
| `END-EXEC` | the sentence ends, as its period can be missing |
| `SECTION` | `section` by the word before it: `REPORT`, `SCREEN`; `FILE`, `WORKING-STORAGE`, `LOCAL-STORAGE`, `THREAD-LOCAL-STORAGE`, `OBJECT-STORAGE`, `LINKAGE` and `COMMUNICATION` give `Data`; any other, as in `BEGIN DECLARE SECTION`, changes nothing |
| `DIVISION` | `section` is `Data` |
| another word | goes on the open run, or begins the next one |

It answers:

- `level`: `first` as a number, if it has digits only;
- `name`: whether there is a `second` which can be a name. One token which the dialect reserves (`FILLER`, `PIC`, `REDEFINES`) is none; a run of several tokens is one.

`CopyInclude` has two of these new fields: `entry`, fed in `anything_up_to_copy_becomes_pending` beside `Places::see`, but with every piece of data; and `refused: Vec<Problem>`. `with_replacing` keeps, beside the position, the instructions and phrases of the statement.

## Steps

At a `COPY` statement which was parsed, in `handle_copy_statement`:

1. **Is it one of the forms?** Only with `old_copy`, and where `entry.level` is 1 or 77. Otherwise all goes on as without the directive: `COPY` after a period, in a paragraph, in an entry of another level, in the procedure division.
2. **The entry before `COPY`**, before any file is looked for: refusals R1 to R5 below, in this order.
3. All that `COPY` does today up to the reading of the member, with its problems (a missing copybook, a recursion, a forbidden operand). They stay problems, as today.
4. **Push** the rest of the line, the end of the replacements, the member and the start of the replacements on the stack, as today. The two `ReplacementData` are pushed even without `REPLACING`, with an empty list: the one which does not activate is the end of the member for step 5. For `PREFIXING`, `SUFFIXING` and `JOINING` the phrase starts inside an entry of the level before `COPY`, since the level-number of the member goes: else the name after `REDEFINES` in an entry of level 01 would be changed.
5. **Look at the start of the member**: read from `self.source` into a list, feeding a second `Entry`, until one of these is met. What was met is in the list too. The runs of this `Entry` are taken from it before a sentence end clears them (`01 OLD.`), each with the positions of its tokens in the list.
   - the `ReplacementData` which ends the member;
   - the word `COPY` or `EXEC` with a space before and after it, or an `-INC` or `++INCLUDE` which its directive has done (level 2; also `++INCLUDE` in a comment line). Behind such a word nothing may be read: what it includes is pushed on the stack, and text already read would come before it;
   - the first word or period behind the second run, or the end of the sentence. With `REPLACING`, of this statement or of one around it, as many text-words more as the longest operand has.
6. **Judge** the list: R6 to R9, then with `REPLACING` the comparison R10.
7. **Taken:** take out of the list the tokens of the first two runs, and each hyphen in the indicator area up to the first word which stays on its line. Give the rest back with `unshift`, last first. Then `set_applied`, `set_copybook`, `handled`, `with_replacing`, as today. The result is the entry before `COPY`, the tree of the statement, and the member without its first level-number and name.
8. **Refused:** read and drop everything up to and with the `ReplacementData` which ends the member, put the message into `refused`, and return `false` without `set_applied`. The rest of the line is on the stack already and comes next.

After a `COPY` which was not applied, or could not be parsed, `entry` is cleared, so that the next entry is not taken for a part of this one.

A member whose first entry has a `COPY` itself (`01 Q COPY ELEM.`) needs nothing more: `01 Q` goes, `entry` still has `01 P`, and the inner `COPY` meets step 1 with it.

### The comparison for REPLACING

`REPLACING` is done behind `CopyInclude`, on text which no longer has the two words. A phrase which matches them together with more would give another result in the other order. So both orders are worked out for the start of the member, and the program runs where they agree:

- `X(list)`: the tokens which come out of `ContinuationOfLines`, `DebuggingLines` if the dialect counts them, and `Replacing` with the text-words of Micro Focus, for a `ListSource` of the `ReplacementData` of the phrases and the list. These are the stages of `tokens.rs`, not a copy of their rules.
- `a = X(list)` is judged by R7 to R9 in place of the list itself: `01 FILLER` with `FILLER BY NEW` has a name.
- `b = X(list without its first two runs)`. The text-words of `a` behind its first two runs have to be those of `b`.
- With a statement with `REPLACING` around this one, `O` with its phrases: `O(first and second of the entry before COPY)` has to be the same level and one name, and `O(entry before COPY, then the rest of the member)` has the text-words of the first followed by those of `O(rest)`.
- A list which ends at `COPY` or `EXEC` while an operand has that word: refused too, as the match cannot be seen.

`PREFIXING`, `SUFFIXING` and `JOINING` change names only, one word into one word, and need no comparison.

## Decisions

- **The two words of the member go, and those before `COPY` stay.** The entry before `COPY` keeps its place for messages, and the items of the member have theirs with the chain of `COPY`.
- **Refused is decided before `set_applied`, and it stops the program by itself.** A problem alone is told and the program runs. An unapplied `COPY` does not always stop it either: in an entry with a `PICTURE`, `01 X PIC X(4) COPY M.`, the rest is complete without it. So `refused` is handed to the parser, which makes it an error when executing.
- **77 as 01**, by GC26-3857-3, p. 409. The page of Micro Focus refers to that behaviour.
- **`REDEFINES` before `COPY` is refused.** IBM shows the form, but "the entire entry is replaced" takes the clause away word for word, and no example shows the result.
- **Report groups are refused as not yet**, though IBM tells them: `01 [name] COPY`, where the name can be missing.
- **The same level is asked for, 01 or 77.** No page has a 77 whose member begins with 01, or the other way round.
- **Only the first name is changed.** A second `01` in the member is a record of its own, and `OF OLD` in the member then names what is not there, an ordinary error (GC28-6394-6, p. 315).
- **`REPLACE` needs no comparison**: it sees the text after all `COPY` (HRLHLHCOMP03).

## Refusals

All in `copy_include.rs`, before anything runs. Text: `not supported: COPY <member as written> with OLDCOPY, at <file>:<line>:<column>: <why>`, the place being that of the word `COPY`. All but R2 are the point `UDI031`: the text goes through `registry().decide("UDI031", …)` with the level of `level_of_condition_point`, and `Refusal::with` adds the code and what was searched. The point has no values, so it is refused at every level.

| | When | `<why>` |
| --- | --- | --- |
| R1 | `section` is `Screen` | `it is in the Screen Section, and the pages tell it of data descriptions` |
| R2 | `section` is `Report` | `a report group, not yet` (no point) |
| R3 | the level alone, or no name behind it (`01 COPY M`, `01 FILLER COPY M`) | `the entry of level <level> before it has no data-name` |
| R4 | `more`, and the third run is `REDEFINES` | `the entry before it has REDEFINES, and no page tells whether that stays when the entry is replaced` |
| R5 | `more` otherwise | `the entry before it has more than its level-number and its data-name` |
| R6 | the member begins with `COPY`, `EXEC`, `-INC` or `++INCLUDE` | `the copybook begins with <word>, not with an entry` |
| R7 | the first run is no number, or there is none | `the copybook does not begin with a data description entry` |
| R8 | the level is not that before `COPY`, compared as a number | `the copybook begins with an entry of level <level>, not <level before COPY>` |
| R9 | no name behind the level | `the first entry of the copybook has no data-name` |
| R10 | the comparison differs | `REPLACING changes more than the name of the first entry of the copybook, or of the entry before COPY, and no page tells which of the two comes first` |

The first which holds is told: R2 comes before R3, as a report group may lack its name. `Entry` keeps the text of the third run for R4.

The parser (`parser.rs`, where the `COPY` statements which stayed are told):

- adds the texts of `refused` to `unclear`, so `run`, `compile` and `java` give them as errors and write or run nothing, and the other commands as warnings, as for `USR011`;
- adds their places to `told`, so that the statement does not get the message of a `COPY` in replaced text as well.

`check` also reports the length of an entry which has no `PICTURE` left, as with a missing copybook, and then ends with 1. For R5 it can end with 0 and the warning.

The text of `UDI031`:

- `what`: `what OLDCOPY makes of an entry of level 01 or 77 which has more or less than a data-name before COPY, or of a copybook which does not begin with such an entry`
- `searched`: `docs/evidence/micro-focus.md#mf-oldcopy: HRCDRHCDIR90 (OLDCOPY) of Visual COBOL, the page of COPY and its example of Visual COBOL 12.0 (cmh1742952254017, zzo1742953059363), and COPY of IBM (GC28-6394-6, pp. 314-315; GC26-3857-3, pp. 408-409)`

## What changes for existing programs

- No program which runs today changes: with `OLDCOPY` none does, and without it nothing is different.
- A program with `OLDCOPY` runs if its `COPY` statements are of the two forms, or are where the directive changes nothing. The others are refused at the statement and no longer at the directive.
- Who has a refused form writes `$SET NOOLDCOPY` before the statement and `$SET OLDCOPY` behind it, and the statement as today's COBOL has it: `01 X REDEFINES Y. COPY M REPLACING ==01 OLD.== BY == ==.`

## To be changed with the code

| Where | What |
| --- | --- |
| `apps/cobaltite-cli/tests/source_cases.json` and `source_cases.rs` | The rows of this table with a program; `every_row_has_its_program` reads both tables. `CPR-046` becomes `ok`: `$SET OLDCOPY` in a program without `COPY` runs |
| `crates/cobaltite-interp/tests/micro_focus_defaults.rs`, `crates/cobaltite-rules/src/options.rs`, `crates/cobaltite-rules/tests/mf_directives.rs` | `OLDCOPY` leaves the lists of what is refused; `mf_directives.rs` has it as `Accepted` with both forms |
| `apps/cobaltite-cli/tests/unspecified.rs` | The test of refused directives takes `CMPR2` (`UDI032`, HRCDRHCDIR8K) in its place |
| `crates/cobaltite-rules/tests/options_dump`, `crates/cobaltite-java/src/Unspecified.java` | Generated again; for Java with `COBALTITE_WRITE_UNSPECIFIED=1` |
| `docs/unspecified-inventory.tsv` | The row of `UDI031`: its place is `copy_include.rs` |
| `docs/dialects/compatibility/options.md` and `option-effects.md`, three languages | `OLDCOPY` leaves the table of what is refused whole (25 others) and the list of refused ones, and gets a line beside `TRUNCCOPY`: what it does, the refused forms, the pages |
| `docs/using/copybooks.md`, three languages | A section on `COPY` of 1968: the example of the vendor, where to set the directive, the messages R1 to R10 with what to write instead. `guide_copybooks.rs` runs its examples and checks the messages |

## Known limits

- Report groups: not yet.
- `REPLACING` whose operand has `COPY` or `EXEC` in it, where the start of the member has that word too, is refused without looking whether it matches.
