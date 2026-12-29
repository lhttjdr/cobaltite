# Data description entries

## Purpose and limits

What an entry of the Data Division of a Micro Focus program makes: which storage, at which place, with which first value, and which entries are refused.

- Cases: [cases/data-descriptions.tsv](cases/data-descriptions.tsv). Each row is a program in `apps/cobaltite-cli/tests/data_cases.txt`; `data_cases` runs it with `run`, compiled and in Java, asks `check --json --for run,compile,java` for what is refused, and looks for the items and their lengths in the graph of `analyze`; `rows_and_programs` keeps table and programs the same.
- The pages are those of Enterprise Developer 2.1 in English, unless another edition is named.
- Not here: what MOVE, arithmetic and editing do with the items ([move-arithmetic.md](move-arithmetic.md)), the order of operators of level 78 ([mf-level-78.md](mf-level-78.md)), tables in the Linkage Section ([tables-and-linkage.md](tables-and-linkage.md)), records of files ([files.md](files.md)), entries of screens and reports, and items of classes.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-semantics/src/build.rs` | The entries as a tree of items with their clauses; types put in where they are used; which clauses exclude each other | all |
| `crates/cobaltite-semantics/src/picture.rs` | A picture as its category, digits, scale and size | all |
| `crates/cobaltite-semantics/src/storage.rs`, `layout.rs` | The bytes of a usage by the rules of the dialect; offsets, slack bytes, redefinitions | all, and `layout` and the graph |
| `crates/cobaltite-semantics/src/constant_expressions.rs` | Values of level 78 | all |
| `crates/cobaltite-semantics/src/number_clauses.rs` | Which entries can have BLANK WHEN ZERO, and which pictures S | all |
| `crates/cobaltite-semantics/src/types.rs` | Which VALUE fits which item | check, and the refusals of the three ways |
| `crates/cobaltite-ir/src/lower.rs` | An item as the kind which the operations work with; first values; what is not executed | run, compiled, Java |
| `crates/cobaltite-java/src/data.rs` | The items as fields and views | Java |

## Data and states

| Usage | Bytes without IBMCOMP | With IBMCOMP |
| --- | --- | --- |
| COMP, BINARY, COMP-4, COMP-5 | the fewest which hold the digits; an unsigned item of 7 or 12 digits needs one less than a signed one (HRLHLHCLANU935) | 2, 4 or 8; SYNCHRONIZED puts the item on a multiple of them |
| COMP-X | those of its X picture, or as COMP; never aligned (HRLHLHCLANU943) | the same |
| COMP-3 | half a byte for each digit and the sign (HRLHLHCLANU942); never aligned | the same |
| COMP-1, COMP-2 | 4, 8 (HRLHLHCLANU941) | the same; with SYNCHRONIZED the item has no known place |
| DISPLAY | one for each position; one more for SEPARATE | the same |

Working-Storage gets its first values once and keeps them between calls. Local-Storage gets them at each call. In the Linkage Section a VALUE does nothing at the call (HRLHLHPDF40R).

## Steps

1. The entries are read in their order; the level-number tells what an entry belongs to. A lower number than that of the entry before, which no entry had, is allowed (HRLHLHCLANU927).
2. USAGE and SIGN of a group go to the items in it, except where an item, or a nearer group, has its own SIGN.
3. The lengths are computed from the items up, then the offsets from the record down. A redefinition begins where its object does, and the larger of the two counts.
4. VALUE clauses are put into the storage in the order of the entries.

## Decisions

- **SYNCHRONIZED without IBMCOMP is documentary** (HRLHLHPDF40N). RIGHT and no word are one thing, LEFT has no effect.
- **VALUE is never justified, blanked or edited by its item**, if it is a text (HRLHLHPDF40R).
- **VALUE with FROM gives the literals in turn**, the innermost subscript first, up to TO or the last element; of two parts for one element the last holds, and an element without a part is as one without VALUE (HRLHLHPDF40R).
- **The Thread-Local-Storage Section is the Working-Storage Section**, as there is one thread (HRLHLHPDF304); EXTERNAL is refused in it. That of a class or a method is not done yet.
- **A redefinition of a SYNCHRONIZED item begins at the item.** The slack bytes before it are a FILLER outside the boundaries which delimit it (HRLHLHPDF40N, HRLHLHCLANU936; [search record](../docs/evidence/micro-focus.md#mf-sync-redefined)).
- **With NOODOSLIDE, the default, a group with a table DEPENDING ON has all occurrences where something follows the table in its record** (HRLHLHPDF40F), as a sending and as a receiving item: [tables-sort.md](tables-sort.md#decisions) has the rule and what it rests on. In a record which ends with the table, and with ODOSLIDE, a sending group has the length of the occurrences in use; a receiving one has the longest length, if it has the item of DEPENDING ON itself (General Rules of Format 2, marked ANS85, and HRLHLHCLANU020).
- **SET of a condition-name to TRUE places the literal as VALUE does** (HRLHLHPDFC03, HRLHLHPDF40R): JUSTIFIED does not count.
- **A table DEPENDING ON gets first values in all its occurrences**, whatever the number is at first (HRLHLHPDF40R).
- **A pointer of Working-Storage without a VALUE has the bytes of DEFAULTBYTE** (HRLHLHCPRO01U052). That it is NULL is marked ISO2002 (HRLHLHPDF40R), and `ISO2002"2"` adds it (HRCDRHCDIR3V); the default is `NOISO2002`.
- **BLANK WHEN ZERO is effective with asterisks**: BWZSTAR is the default (tzv1742953130986). HRLHLHPDF404 has zero suppression override the clause, and does not name the directive.
- **LENGTH, SIZE and START in a level 78 take an identifier** (HRLHLHPDF40R): qualified, or with subscripts which are integers or constants, and then it is that element. A subscript out of its table leaves the constant without a value.
- **An item in a COMP or COMP-3 group whose picture is no number is DISPLAY** (HRLHLHPDF40Q). In a COMP-5 group an item of 1 to 8 X stays a number, as the same page has it.
- **VALUE with a text gives the PICTURE which is left out**, from level 12 on (HRLHLHPDF402).

## BLANK WHEN ZERO

One file of semantics decides which entries can have the clause, and which pictures can have S, for every dialect: `crates/cobaltite-semantics/src/number_clauses.rs`, `check(p: &mut Program)`. `check` and `lint` tell its issues at the clause or at the picture; a sure one stops `run`, `compile`, `java` and `test` before anything is computed. The IR, the runtime and Java have no rule of their own.

`analyze_by` calls it for each program directly after `layout::compute`. Then all entries are there (those of the data division, of the Object-Storage Section, of a call prototype without headers, of the types in a procedure division header), and an item without PICTURE has the picture which its VALUE gives it.

### Where the lowering stops

The first values are computed in the lowering (`cleared_value`, `initial_value_of`, `describe_screens`), so a refusal which is only collected comes too late. `lower_as` of `crates/cobaltite-ir/src/lower.rs`, which `run`, `compile`, `java` and `test` all go through, ends once, for all of them:

- **Where:** behind the end for `NAMES_NUMBER_SIGN`, before the loop over the programs, so before the storage and the first values of any program.
- **When:** any program of the model, a prototype or a contained one too, has a `Certainty::Sure` issue whose ID begins with `check.data.` or `check.types.`.
- **What is told:** for every program of the model what `prototypes::errors` collects: the refused places, what is not understood, the gaps and all sure issues, each once. It leaves out `check.moves.not-integer`, as `Lowerer::check` does: a literal which is no integer has a result which the manual tells, so it is no error. Refusals which only the lowering finds are told after the data description is corrected.
- No function which computes a value gets a guard of its own.

### The order

**First the items** (`Program::items`) which are written (`copy_of` is none). Two kinds are left to the messages which they have, for the picture and for the clause: an item whose picture is wrong for its USAGE or missing, which is a **sure** `check.layout.length` at its entry (`PIC SZZ9 COMP`, `PIC X(3) COMP`, no PICTURE), and one whose USAGE names a type which is not found (a `typedefName` in its usage clause, but no `type_of`), as a missing copybook can have a number in it. A length which is only unknown, an unsure `check.layout.length`, changes nothing: the clause does not depend on the size. For any other the first that holds is told, and nothing after it:

| Order | What holds | ID, place | Words (`X` is the name, or `FILLER`; the page follows in brackets) |
| --- | --- | --- | --- |
| 0 | Its own picture begins with S and is of another category than `Numeric`; with or without the clause | `check.data.picture`, at the picture | `the picture SZZ9 of X has S, which is only for a picture of 9, V and P: write - or + for the sign of an edited number, such as -ZZ9, or leave S out` |
| 1 | `check.data.bwz-star` is at this clause already (NOBWZSTAR) | none | nothing more |
| 2 | Class NCHAR: `Usage::Other` of `NCHAR` or `JAPANESE`, or `Usage::Display1` with the directive NCHAR | none | nothing here: `national.rs` refuses it with its own page (HRLHLHEDBC0O) |
| 3 | It has items in it, those of its type and the parts of `VARYING` included | `check.data.blank-when-zero`, at the clause | `X cannot have BLANK WHEN ZERO, as it has items in it, and the clause is only for elementary items: write it at each number in the group` |
| 4 | Its picture, written or given by its VALUE, is of another category than `Numeric` and `NumericEdited` | the same | `X cannot have BLANK WHEN ZERO, as its picture X(3) is neither numeric nor numeric-edited: leave the clause out, or write the picture of a number, such as ZZ9`; for a picture by VALUE `as the picture X(3), which its VALUE gives it, is neither …` |
| 5 | Its USAGE, whether its size is known or not, is neither `Display` nor `National`, or it is `National` and the page does not allow that | the same | with a picture, COMP-1 or COMP-2: `X cannot have BLANK WHEN ZERO, as its USAGE, its own or that of a group around it, is not DISPLAY: show the number through an item with an edited picture, such as ZZ9 BLANK WHEN ZERO`; any other USAGE, as INDEX or POINTER: `… is not DISPLAY: leave the clause out` |
| 6 | Its picture is `Numeric` and `signed`: it has S | the same | `X cannot have BLANK WHEN ZERO, as its picture S99 has the sign S: write a picture which shows the sign, such as -99 or +99` |

- **A comma at the end of the picture.** `PIC S99, COMP` and `PIC S99, .` have a separator comma, which the parser puts into the picture string. One `,` at the end is always left out before the picture is asked, for orders 0, 4 and 6, also where nothing follows in the entry. The item itself is still read with the comma, see Known limits.
- **The USAGE of a group is known.** `DataItem::usage` has it from the making of the entry (`own_usage`, that of GROUP-USAGE, the inherited one, in this order), through any number of groups; what the settings change is in it too: `COMP"DISPLAY"` is `Display`, so the clause is allowed, and a numeric-edited item in a COMP group of Micro Focus is `Display` (HRLHLHPDF40Q).
- **NATIONAL** is order 5 only for ILE and TANDEM. Among the dialects which run, only IBM executes such items, and its page allows them; the others refuse the item itself. S with NATIONAL is order 6.
- **Micro Focus and S**: the page of the clause does not name S. Message 0212 (`emsynt` of Server Express 4.0 SP2) has S taken away, and the picture of a numeric-edited item, which the clause makes of a numeric one, has no S among its symbols (HRLHLHPDF40G). The message names P and V too; `9V99` is numeric, which HRLHLHPDF404 allows, so both are taken.
- **Order 6 only for `Numeric`.** `Picture::signed` of an edited picture is also set by `+`, `-`, `CR` and `DB`, which are allowed.
- **ISO:1985 and S is a registered point**, `UDT072`: the standard of 1985 "did not specify whether" it was valid (ISO/IEC FCD 1989:2001, p. 829, item 34), and no other source settles it. Words: `not supported: BLANK WHEN ZERO of X, whose picture S99 has the sign S: write a picture which shows the sign, such as -99 or +99`, and the text of the registry behind it (`refusal.with`). The point has no value, so it is refused at every level.
- **Each clause is told once.** A type, or the item of SAME AS, is told where its clause is written, also if nothing uses it; the items which get it have no clause of their own, and the copies of what is in it have `copy_of`. A clause beside `TYPE T` counts with the picture and the items of T. `check.types.refused`, which tells that no clause can be given beside a type, goes, sure or unsure, when one of the orders 3 to 6 is told as sure at the same clause, and stays when none holds. The new issue may not give way to the old one: that of ISO:1985 rests on an assumed rule, so `Program::doubt` makes it unsure afterwards, and nothing would stop the run.
- An item of the Linkage Section, of a contained program and of a call prototype is an item as any other.
- An IBM item with S or COMP, the clause and a numeric VALUE has two messages for two faults: the VALUE of a numeric-edited item has to be a nonnumeric literal, also when S is gone.

**Then the entries of the Report and Screen Sections**, which are no items: each `reportGroupDescriptionEntry` and `screenDescriptionEntry` below the data division of the program. The name is its `dataName` or `screenName`. The picture is read by `Picture::parse` as the lowering does; one which cannot be read is told where it is read today. An entry is a group if the next entry of the same section has a higher level number. The first that holds:

| Order | What holds | Told |
| --- | --- | --- |
| 0 | As above | as above |
| 1 | As above | nothing more |
| 3 | It is a group; not in the Screen Section of Micro Focus | as above |
| 3 | It is a group in the Screen Section of Micro Focus, where the clause counts for the items in it which can have it (HRLHLHPDF501), and an entry in it, at any depth, has a PICTURE of `Numeric` or `NumericEdited`, no clause of its own, and none of the orders 0, 4 and 6. Without such an entry the clause changes nothing, and the program runs | `not yet: BLANK WHEN ZERO of the screen group X, which counts for the items in it: write it at each number in the group (HRLHLHPDF501)` |
| 4, 6 | As above | as above |

- The USAGE needs no look: the grammar, or the lowering, takes only DISPLAY there.
- The clause is a `blankWhenZeroClause` or, in a screen, also a `blankWhenZero` (`screens.rs` reads both).
- **A screen item of GnuCOBOL with FROM or USING and without PICTURE** has the picture of the item which it names. cobc 3.2 shows spaces for 0 in a zoned or binary number, and shows an edited or alphanumeric item as it is (measured, `design/probes/blank-when-zero/screen.out`). So the clause counts for a number alone, where it is not carried out yet: `like_item_for_gnucobol` of `crates/cobaltite-ir/src/screens/gnucobol.rs` gets `blank_when_zero` and, for `Kind::Number` with FROM or USING, ends at the entry with `not yet: BLANK WHEN ZERO of X, which has no PICTURE and shows a number: write the picture of the number, such as PIC ZZ9 (cobc 3.2, measured)`. This one refusal is in the lowering, as only there the item is known; `check --for run,compile,java` tells it. An edited or alphanumeric item runs.
- The other dialects need nothing for it: Micro Focus refuses such an entry without the clause too ("an item of the screen with FROM, TO or USING needs a PICTURE"), and with IBM, RM/COBOL and ISO:1985 no screen is shown, so that the clause has no effect. A report entry with SOURCE or SUM and no PICTURE is refused in every dialect ("needs a PICTURE").
- **An entry without a picture and without a number runs**: a literal of VALUE, BELL, a line without items. There is no zero to blank, so the result is the same by every reading, and cobc 3.2 takes them. That is why the picture by VALUE of order 4 counts only for items.
- The sign of a Micro Focus screen item without SEPARATE is told once: the lowering, which refuses that sign too, is not reached.

### Pages and certainty

The page comes from `Rules::page_of_blank_when_zero(which)` beside `page_of_one_value`, `which` being `Clause`, `Sign` or `EditedSign`. With a page the issue is `Sure`; without one it is `Unsure`, and the words have no brackets. With a gap in the program (`Program::gaps`) all are `Unsure`, as those of `pictures_of_groups`: the lost text can be a clause or a level. The "not yet" for a screen group of Micro Focus is `Sure`.

**`Program::doubt` leaves `check.data.blank-when-zero` alone.** `analyze` compares with a second model without the rules which are assumed or open, and makes unsure what that one does not have. With ISO:1985 all storage rules are open, so there the picture by VALUE is missing. The clause is wrong with and without it: without it the item has no PICTURE at all. So an issue with this ID stays sure, `UDT072` included.

| Dialect | Orders 3 to 5: `Clause` | Order 6: `Sign` | Order 0: `EditedSign` |
| --- | --- | --- | --- |
| Micro Focus | `HRLHLHPDF404, HRLHLHPDF40Q` | `HRLHLHPDF404; message 0212` | `HRLHLHPDF40G` |
| IBM | `SC27-8713-03, p. 195` | the same | `SC27-8713-03, p. 218` |
| GnuCOBOL | `cobc 3.2, measured` | the same | the same |
| `ISO:1985` | `X3.23-1985, VI-22` | the point `UDT072` | `X3.23-1985, VI-30` |
| ISO, later ones | `ISO/IEC FCD 1989:2001, 13.16.8.2` | the same | `ISO/IEC FCD 1989:2001, 13.16.38` |
| RM/COBOL | `RM/COBOL Language Reference 12, p. 117` | the same, and `; not yet: the compile option S, with which the sign is a trailing +` | `RM/COBOL Language Reference 12, p. 125` |
| ILE | `SC09-2539-11, p. 164`; NATIONAL is told too | the same | `SC09-2539-11, p. 188` |
| ACUCOBOL-GT | the page of the clause in its reference, whose ID the function has | the same | that of PICTURE |
| Fujitsu | `B1WD-3304-05, p. 155` | the same | `B1WD-3304-05, p. 167` |
| TANDEM | `HPE NonStop COBOL Manual, p. 229`; NATIONAL is told too | none, unsure: the page does not name S | `HPE NonStop COBOL Manual, p. 206` |
| Hitachi, and without a dialect | none, unsure: the book with the rule is not in `reference/` | none, unsure | none, unsure |

## Refusals

| What | Where |
| --- | --- |
| BLANK WHEN ZERO of a group, of a picture which is no number or has S, and of a USAGE which is not DISPLAY, in items, reports and screens, in every dialect; of a screen group of Micro Focus with a number in it, and of a screen item of GnuCOBOL which shows a number without PICTURE: not yet | `crates/cobaltite-semantics/src/number_clauses.rs`: [the rule](#blank-when-zero), `check.data.blank-when-zero`; the last one in `crates/cobaltite-ir/src/screens/gnucobol.rs`; `UDT072` for S with ISO:1985 |
| S in a picture with other symbols than 9, V and P | the same file, order 0, `check.data.picture` |
| Any sure issue of a data description or of a type | `lower_as` of `crates/cobaltite-ir/src/lower.rs`: the lowering ends [before a first value is computed](#where-the-lowering-stops) |
| USAGE NATIONAL and literals `N""` and `NX""` with Micro Focus | `crates/cobaltite-ir/src/national.rs`: the manuals do not tell how the items are shown and compared |
| START and NEXT of level 78 outside of the Linkage Section and EXTERNAL records | where the constant is used: no page tells how far apart the records are. NEXT less START OF an item before it in the same record, or in one which it redefines, does not depend on that and has a value |
| A group with a table DEPENDING ON within another table, as a whole, with NOODOSLIDE | where a statement uses the group: it needs ODOSLIDE (GUID-C0AA0079) |
| Offsets behind COMP-1, COMP-2 or a pointer with SYNCHRONIZED and IBMCOMP | where the item is used: the pages tell that bytes can be added, not how many (HRLHLHCLANU941, HRLHLHCLANU944) |

## Known limits

- Unsettled, as the pages do not agree or do not say it: whether an external floating-point item can have a VALUE (HRLHLHPDF40R) or not (HRLHLHPDF40G). It is refused.
- Not yet: UTF-8 items, DYNAMIC LENGTH, ANY LENGTH, external floating-point items, pointers to events, monitors, mutexes and semaphores. They are refused.
- `*` with BLANK WHEN ZERO is refused only for Micro Focus with NOBWZSTAR. IBM (SC27-8713-03, p. 195), RM/COBOL (p. 117), ILE (p. 164) and ACUCOBOL-GT forbid it as they forbid S, and cobc 3.2 refuses it; here the program runs, and the item is blank when it is zero.
- Not yet: the compile option S of RM/COBOL, with which S beside BLANK WHEN ZERO is a trailing `+` (RM/COBOL Language Reference 12, p. 117). It is refused.
- Not yet: BLANK WHEN ZERO of a group of the Screen Section of Micro Focus with a number in it, which counts for that number (HRLHLHPDF501), and of a screen item of GnuCOBOL which shows a number by FROM or USING and has no PICTURE. They are refused.
- A comma behind a picture, as in `PIC S99, COMP`, is a separator (HRLHLHCLANU904), but is read as a symbol of the picture: the item becomes numeric-edited and one byte longer, or is refused.
- An older level of the dialect takes what later editions added to level 78, to USAGE and with CONSTANT; the rows with `MF:VC-2.1` say which.
- The rows of state `defect` in the table: valid entries which are refused, and entries which the pages forbid and which are executed.
- PROPERTY, CUSTOM-ATTRIBUTE, VOLATILE, the class forms of USAGE and the entries of classes are on the list of open forms.
