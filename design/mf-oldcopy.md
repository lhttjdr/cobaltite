# OLDCOPY of Micro Focus

`COPY` as the standard of 1968 has it: with the directive `OLDCOPY`, `01 name COPY member` and `77 name COPY member` put the first entry of the member in the place of the whole entry, under the name before `COPY`. Everything else about `COPY` is on [the page of COPY and REPLACE](copy-replace.md). Cases: [cases/mf-oldcopy.tsv](cases/mf-oldcopy.tsv). The code does not have this yet: every row is `no-test`, and `OLDCOPY` is refused where it is written.

## Purpose and limits

- Micro Focus only, every release, off by default (`NOOLDCOPY`, HRCDRHCDIR90). `$SET` can have it anywhere, and it counts for the `COPY` statements after it. The lists of `DIALECT` have `NOOLDCOPY`, so a `DIALECT` after it turns it off.
- Done while the source is read. The text which it makes is that of `COPY member REPLACING ==01 OLD== BY == ==`, which layout, run, compiled programs, Java part, check, lint and graph read today. One part behind the parser has to know that a copybook made the entry: the host variables of Pro\*COBOL, below.
- Left to others: `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE`, which the page does not name; `cobaltite find copies` and the formatter, which read the statement as it is written.

## What the pages say

| Page | What |
| --- | --- |
| zzo1742953059363 (VC 12.0), with its result | `01 PRODUCT-CODE COPY COPYPROD.` and a member with `01 PROD-CD.` and two items give `01 PRODUCT-CODE.` and the two items. "Only the data name from the copying statement will be available" |
| cmh1742952254017 (VC 12.0), HRLHLHCOMP02 | The entire entry is replaced by the text, "except that the data-name preceding the COPY statement replaces the corresponding data-name" |
| IBM GC26-3857-3, pp. 408 and 409 (`LANGLVL(1)`, to which Micro Focus refers) | The forms: `01 name COPY`; `01 [name] COPY` of a report group; `77 name COPY`; `01` or `77 name REDEFINES name COPY` |
| IBM GC28-6394-6, pp. 314 and 315 | The same forms (6 to 9). For options 1 to 5 and 10, among them `SELECT`, `FD`, `SD`, `RD` and paragraphs, only `COPY member` is replaced. An entry of another level is in no option. With `REPLACING A BY PAYROLL B BY PAY-CODE …` the items are renamed too. The member's own name inside the member stays: `DEPENDING ON B OF A` "has not been changed" |
| cmh1742952254017 (VC 12.0), General Rules for Format 1 | "The leftmost library text-word … is the first text-word used for comparison": `REPLACING` is matched on the text of the library, so before the name changes |
| GUID-0499C071 (Oracle Pro\*COBOL Programmer's Guide 26) | "files included with the COPY command should not contain definitions of Host variables" |

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-rules/directives/MF.toml` | `[OLDCOPY]`: `page = "HRCDRHCDIR90"`, `set = "any"`, and both forms, plain and with `NO`, `nothing = true` |
| `crates/cobaltite-grammars/src/dialects.rs` | `WordDirectives` gets `old_copy: bool`, set by `OLDCOPY` and cleared by `NOOLDCOPY`. `CONDITION_POINTS` gets `UDI031`, so that the level of the policy reaches the parser |
| `crates/cobaltite-parser/src/preprocessing/copy_include.rs` | With `old_copy` at the `COPY`, puts a mark before and behind the text of the member. It decides nothing else |
| `old_copy.rs`, new, beside `copy_include.rs` | `OldCopy`, a stage of its own behind the first `Replacing`: the one place which knows the entry before `COPY`, drops the two words of the member and refuses |
| `crates/cobaltite-parser/src/tokens.rs` | Puts `OldCopy`, with the dialect, between `replaced` and `Replace`, for a dialect which has the directive (Micro Focus) |
| `crates/cobaltite-parser/src/parser.rs` | Makes the refusals errors of the program when it is executed, warnings else |
| `crates/cobaltite-core/src/trees.rs` | A mark on a statement beside `is_applied`: `set_replaces_entry()` and `replaces_entry()`, a `Cell<bool>` which `copied()` hands on. `tree_is_small` has to stay at 64 bytes |
| `crates/cobaltite-semantics/src/pro_cobol.rs`, `crates/cobaltite-semantics/src/resolve.rs` | One function tells whether an entry comes from a copybook of `COPY` |
| `crates/cobaltite-rules/unspecified/directives.toml` | The narrowed text of `UDI031` |

## Data and states

**The marks** are `Data::Custom`, as `ReplacementData` is: `Start { name, place, replacing }` with the member as written, the place of the word `COPY`, and whether this statement or one around it has `REPLACING` (`copied_with_replacing`); and `End`. The stages up to `Replacing` hand such data on.

**`OldCopy`** is a `Source` with an `inner()`, as `find_source` of the parser looks for the stages behind it. It has the entry being read, the texts of its refusals, and a queue of what it read ahead. What it reads ahead stays in this queue and is never given back to its source.

It works on text in which continued words are joined and the replacements are made. It takes no notice of trees, tokens tagged `SKIPPED` or `COMMENT` and tokens without `PROGRAM_TEXT_AREA`. Of the rest it keeps, for the sentence being read, `first` and `second`, the tokens of the first two runs, `third`, the text of the third, and the `section`. A **run** is what stands between spaces: `X-REC` can be several tokens.

| Data | Effect |
| --- | --- |
| a space, an end of line, a comma, a semicolon | the run ends. After a period, a space or an end of line also ends the sentence, and the runs are cleared |
| a period | the run ends; whether the sentence does, the next token tells. A word right after it (`VALUE 1.77`) goes on with the sentence |
| `END-EXEC` | the sentence ends, as its period can be missing |
| `SECTION` | by the word before it: `REPORT`: `Report`; `SCREEN`: `Screen`; `FILE`, `WORKING-STORAGE`, `LOCAL-STORAGE`, `THREAD-LOCAL-STORAGE`, `OBJECT-STORAGE`, `LINKAGE`, `COMMUNICATION`: `Data`. Any other, as in `BEGIN DECLARE SECTION`, changes nothing |
| `DIVISION` | after `DATA`: `Data`; after another word: `Other` |
| another word | goes on the open run, or begins the next one |

The first state is `Data`, for a copybook which is read alone. A sentence has a **level** if `first` has digits only, and a **name** if there is a `second` which is not one token that the dialect reserves (`FILLER`, `PIC`, `REDEFINES`).

## Steps

1. **`CopyInclude`** does all that it does today, with its problems (a missing copybook, a recursion). With `old_copy` it pushes on the stack, in this order: the rest of the line, the end of the replacements, `End`, the member, `Start`, the start of the replacements. Then `set_applied`, as today. A `COPY` which is not applied (missing, recursive, refused, or no preprocessing) has no marks, and `OldCopy` has no rule for it: the general refusal of a `COPY` left in the text, which comes before this slice and is told on [the page of COPY](copy-replace.md), stops the program.
2. **`Replacing`** makes the replacements, those of statements around it too, on the whole text of the member and so before the name changes (General Rules for Format 1). `PREFIXING`, `SUFFIXING`, `JOINING` and `DISJOINING` are such phrases too, whether through `RenameNames` or `phrases_for_joining`, and see the member with its level-number and name: neither needs a change. The name of the first entry gets its prefix and is then dropped.
3. **`OldCopy` meets `Start`** and takes it out. If the section is `Other`, or the sentence being read has no level, nothing is done: `COPY` behind a period, in `SELECT`, `FD`, `SD`, `RD`, in a paragraph.
4. Else it judges **the entry before `COPY`**: R1 to R6, in this order.
5. It reads **the start of the member** into its queue, with a second record of the same kind, until the end of the second run, the end of the sentence, the `End` of this member, or a tree by which another text was copied: `copyStatement` or `execSqlIncludeStatement` with `is_applied()`, or a directive with a node which has a `copybook()` (`-INC`, `++INCLUDE`). It judges it: R7 to R11. Only where one level is 1 and the other 77 it reads on for R10, to the first word behind the period which ends the first entry. This goes past `End`, into the text of the program behind `COPY` or of a next copybook, as an item below the entry can stand there; at the end of the source there is none. Trees and marks met on the way go into the queue and do not stop it. All that is in the queue is afterwards taken as if it came then, so a next `Start` in it is judged by steps 3 to 8.
6. **The first two runs of the member are taken out** of the queue if they are a level and a name, refused or not. So a refused program gives `check` few further messages. All else goes on as it is. The record of the entry before `COPY` stays open and is fed with what goes on.
7. A `copyStatement` which is applied is kept back until the next data is seen, as `Start` comes right behind it. Where the two words were taken out, it gets `set_replaces_entry()`; then it is handed on. No other `COPY` gets the mark.
8. A refusal goes into `refused`, at most one for each `COPY`, the first which holds.

`Start` and `End` never leave the stage. A second `COPY` in the first entry of the member (`01 Q COPY ELEM.`) needs nothing more: `01 Q` is gone, the open entry is `01 P`, and the inner `Start` meets step 3 with it.

**Why the program stops although the `COPY` is marked as applied:** a problem of `CopyInclude` is only told, and the program runs if it is complete without the text. `refused` is not such a problem. The parser takes it when the source is read, as it takes what `Replacing` found for `USR013`, and with `executing` the parse is not accepted. Nothing was run or written then.

### Host variables of Pro\*COBOL

The entry of `01 P COPY ELEM.` begins in the program, and its description is in the copybook, which Pro\*COBOL does not read. `in_copybook_of_copy`, `generated_qualifiers`, `refuse_host_variables_in_copybooks` and, for the entry of a part of a `VARYING` item, `native_binaries` look at the first token of the entry only. They all ask one new function of `pro_cobol.rs` in its place: `copied_at(entry) -> Option<Position>`.

- As today: the start of the first token of the entry, if its `replaced()` has a `copybook()`.
- Else, if the entry has a `copyStatement` below it with `replaces_entry()`: the start of the first program-text token of the entry whose `replaced()` has a `copybook()`, or that of the statement if there is none.
- Else none, as today: also for an entry which goes on in a copybook without the mark. A member of `EXEC SQL INCLUDE` is none (`by_precompiler`).

Then `:P` is refused with the message there is, `not supported: the host variable P, declared in a copybook of COPY (<file>: line <n>), which Pro*COBOL does not read: …`, for an elementary item and for a group. An item which no `EXEC SQL` uses stays the compiler's. The clause `USAGE` in `native_binaries` is asked by its own first token, as today.

## Decisions

- **The two words of the member go, and those before `COPY` stay.** The entry before `COPY` keeps its place for messages, and the items of the member have theirs with the chain of `COPY`.
- **Behind `Replacing` and not in `CopyInclude`.** The pages have one order, the text of the library first. Ruled out: to drop the words in `CopyInclude`, which would have to work out the replacements a second time.
- **77 as 01**, by GC26-3857-3, p. 409. The page of Micro Focus refers to that behaviour.
- **01 against 77 runs if the item is elementary.** Whether the level of the member or that before `COPY` is taken, it is the same item. With items below it, 77 would be no valid entry: R10.
- **Other levels are refused.** IBM has them in no option, and the page of Micro Focus says "the entire entry" without a level. So `05 G COPY` can be the entry or only its rest.
- **`REDEFINES` before `COPY` is refused.** IBM shows the form, but "the entire entry is replaced" takes the clause away word for word, and no example shows the result.
- **Report groups are refused as not yet.** IBM tells `01 name COPY` for them. But `GENERATE`, `USE BEFORE REPORTING`, `SUM … UPON` and the page breaks use the group by its name, and `01 COPY` without a name is a form of its own there: they need cases of their own.
- **Only the first name is changed.** A second `01` in the member is a record of its own, and `OF OLD` in the member then names what is not there, an ordinary error (GC28-6394-6, p. 315).
- **`REPLACE` sees the text after all `COPY`** (HRLHLHCOMP03), so behind this stage.

## Refusals

All in `old_copy.rs`. Text: `not supported: COPY <member as written> with OLDCOPY, at <file>:<line>:<column>: <why>; <what to write>`, the place being that of the word `COPY`. All but R3 are the point `UDI031`: the text goes through `registry().decide("UDI031", …)` with the level of `level_of_condition_point`, and `Refusal::with` adds the code and what was searched. The point has no value to accept, so it is refused at every level, the default too.

| | When | `<why>` |
| --- | --- | --- |
| R1 | the level is not 1 or 77 | `no page tells whether it replaces an entry of level <level> or goes on with it` |
| R2 | `Screen` | `it is in the Screen Section, and the pages tell it of data descriptions` |
| R3 | `Report` | `a report group, not yet` (no point) |
| R4 | no name behind the level, and at most `FILLER` | `the entry of level <level> before it has no data-name` |
| R5 | the third run, or the second without a name, is `REDEFINES` | `the entry before it has REDEFINES, and no page tells whether that stays when the entry is replaced` |
| R6 | anything else behind the level and the name | `the entry before it has more than its level-number and its data-name` |
| R7 | a copied text begins before the level and the name are read | `the copybook begins with <statement>, not with an entry` |
| R8 | the first run is no number, or there is none | `the copybook begins with <word>, not with a data description entry`; without a word: `the copybook has no data description entry`. With `replacing`, `after REPLACING ` comes before `the copybook` |
| R9 | the level is a number, but not 1 or 77 | `the copybook begins with an entry of level <level>, not 01 or 77` |
| R10 | 01 on one side, 77 on the other, and the first word behind the first entry, in the copybook or behind `COPY` in the program, is a level from 02 to 49 | `the entry has level <level before COPY>, that of the copybook <level> and items below it` |
| R11 | no name behind the level | `the first entry of the copybook has no data-name` |

`<what to write>`, where the words in brackets are left out if the start of the member is not a level and a name:

| For | Text |
| --- | --- |
| R1 to R3, R5, R6 | `write $SET NOOLDCOPY before the entry and $SET OLDCOPY behind it[, and REPLACING ==<level> <name>== BY == == in the COPY]`. With `replacing` the brackets have instead `, and take the level-number and the data-name of the copybook away with REPLACING` |
| R4 | `give the entry a data-name, or, if the copybook goes on with the entry, write $SET NOOLDCOPY before the entry and $SET OLDCOPY behind it` |
| R7 | `name the copybook which it copies in the COPY of the entry` |
| R8 | `let the copybook begin with the entry, or, if it goes on with the entry before COPY, write $SET NOOLDCOPY before the entry and $SET OLDCOPY behind it`. With `replacing`, before it: `leave out the phrase which takes the level-number and the data-name away, as OLDCOPY does that; ` |
| R9 | `write 01 <name before COPY> with a period before COPY, if the entries of the copybook are below it` |
| R10 | `give both level 01` |
| R11 | `write $SET NOOLDCOPY before the entry and $SET OLDCOPY behind it, and take the level-number and FILLER of the copybook away with REPLACING`; without `FILLER`, `the level-number` alone |

For R1 to R6 the start of the member is read (step 5) before the message is made, and only the first refusal is told.

The parser (`parser.rs`, beside `USR013`) adds the texts of `refused` to `unclear`, so `run`, `compile` and `java` give them as errors and write or run nothing, and the other commands as warnings, as for `USR011`: `check` ends with 0 if there is nothing else.

The text of `UDI031`:

- `what`: `what OLDCOPY makes of an entry before COPY which is not a data description of level 01 or 77 with a data-name alone, or of a copybook which does not begin with such an entry`
- `searched`: `docs/evidence/micro-focus.md#mf-oldcopy: HRCDRHCDIR90 (OLDCOPY) of Visual COBOL, the page of COPY and its example of Visual COBOL 12.0 (cmh1742952254017, zzo1742953059363), and COPY of IBM (GC28-6394-6, pp. 314-315; GC26-3857-3, pp. 408-409)`

## What changes for existing programs

- With `OLDCOPY` no program runs today, so none changes. One runs if its `COPY` statements are of the two forms, or are where the directive changes nothing. The others are refused at the statement and no longer at the directive.
- Without `OLDCOPY` nothing changes, host variables included.

## To be changed with the code

| Where | What |
| --- | --- |
| `apps/cobaltite-cli/tests/source_cases.json` and `source_cases.rs` | The rows of this table with a program; `every_row_has_its_program` reads both tables. `CPR-046` becomes `ok`: `$SET OLDCOPY` in a program without `COPY` runs |
| `crates/cobaltite-interp/tests/micro_focus_defaults.rs`, `crates/cobaltite-rules/src/options.rs`, `crates/cobaltite-rules/tests/mf_directives.rs` | `OLDCOPY` leaves the lists of what is refused; `mf_directives.rs` has it as `Accepted` with both forms |
| `apps/cobaltite-cli/tests/unspecified.rs` | The test of refused directives takes `CMPR2` (`UDI032`, HRCDRHCDIR8K) in its place |
| `crates/cobaltite-rules/tests/options_dump`, `crates/cobaltite-java/src/Unspecified.java` | Generated again; for Java with `COBALTITE_WRITE_UNSPECIFIED=1` |
| `docs/unspecified-inventory.tsv` | The row of `UDI031`: its place is `old_copy.rs` |
| `docs/using/input/procobol-options.md` and `docs/dialects/compatibility/README.md`, three languages | Where they tell of host variables in copybooks: also an item of `01 name COPY` with `OLDCOPY`, with the message, and the item in a member of `EXEC SQL INCLUDE` in its place |
| `docs/dialects/compatibility/options.md` and `option-effects.md`, three languages | `OLDCOPY` leaves the table of what is refused whole (25 others) and the list of refused ones, and gets a line beside `TRUNCCOPY`: what it does, the refused forms, the pages |
| `docs/using/copybooks.md`, three languages | A section on `COPY` of 1968: the example of the vendor, where to set the directive, the messages R1 to R11, each with its program before and after. `guide_copybooks.rs` runs its examples and checks the messages |

## Known limits

- Report groups: not yet, for the reason under Decisions.

## Without OLDCOPY (own step, after this slice)

**Not to be coded with `OLDCOPY`: this slice leaves today's result of every program without the directive.** Cases: OLC-072 and OLC-073.

Pro\*COBOL does not read copybooks of `COPY` (GUID-0499C071), but three host variables are not refused today, as the first token of their entry is not from the copybook:

- `01 X COPY PICM.`: the entry goes on in the copybook;
- `01 P COPY ELEM REPLACING ==01 OLD== BY == ==.`: the same, the usual form without `OLDCOPY`;
- `COPY ELEM REPLACING ==01 OLD== BY ==01 NEW==.`: the first token is one of `REPLACING`.

The step widens the second rule of `copied_at`: any entry with a program-text token whose `replaced()` has a `copybook()`, or with a `copyStatement` below it with `is_applied()`, and no longer only one with the mark. The mark then goes.

It stops programs which run today. So the guide pages of Pro\*COBOL above tell it with the example `01 X COPY PICM.`, the message and the member of `EXEC SQL INCLUDE` to write instead, and the commit has a line `Changed-results:` for each program of the tests which stops.
