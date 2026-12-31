# Data description entries

## Purpose and limits

What an entry of the Data Division of a Micro Focus program makes: which storage, at which place, with which first value, and which entries are refused.

- Cases: [cases/data-descriptions.tsv](cases/data-descriptions.tsv). Each row is a program in `apps/cobaltite-cli/tests/data_cases.txt`; `data_cases` runs it with `run`, compiled and in Java, asks `check --json --for run,compile,java` for what is refused, and looks for the items and their lengths in the graph of `analyze`; `rows_and_programs` keeps table and programs the same.
- The pages are those of Enterprise Developer 2.1 in English, unless another edition is named.
- Not here: what MOVE, arithmetic and editing do with the items ([move-arithmetic.md](move-arithmetic.md)), the order of operators of level 78 ([mf-level-78.md](mf-level-78.md)), tables in the Linkage Section ([tables-and-linkage.md](tables-and-linkage.md)), records of files ([files.md](files.md)), entries of screens and reports but for BLANK WHEN ZERO and [the clauses of a screen group](#clauses-of-a-group-on-the-screen-of-micro-focus), and items of classes.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-semantics/src/build.rs` | The entries as a tree of items with their clauses; types put in where they are used; which clauses exclude each other | all |
| `crates/cobaltite-grammars/src/base.rs`, rule `pictureString` | Where a PICTURE ends: [below](#where-a-picture-ends) | all, and the formatter |
| `crates/cobaltite-semantics/src/picture.rs` | A picture as its category, digits, scale and size | all |
| `crates/cobaltite-semantics/src/storage.rs`, `layout.rs` | The bytes of a usage by the rules of the dialect; offsets, slack bytes, redefinitions | all, and `layout` and the graph |
| `crates/cobaltite-semantics/src/constant_expressions.rs` | Values of level 78 | all |
| `crates/cobaltite-semantics/src/number_clauses.rs` | Which entries can have BLANK WHEN ZERO, and which pictures S | all |
| `crates/cobaltite-semantics/src/forbidden.rs` | CONSTANT, REDEFINES, VALUE, EXTERNAL and level 78 where the pages forbid them ([below](#constants-redefines-and-names-of-level-78-which-the-pages-forbid)) | check, lint, and the refusals of the three ways |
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
| 3 | It is a group in the Screen Section with the rules of Micro Focus | nothing for a source of Micro Focus: the clause counts for its items, [below](#clauses-of-a-group-on-the-screen-of-micro-focus). For a source of another dialect, if an item in it could get the clause and has none of its own: `not yet: BLANK WHEN ZERO of the screen group X, which counts for the items in it: write it at each number in the group (HRLHLHPDF501)` |
| 4, 6 | As above | as above |

- The USAGE needs no look: the grammar, or the lowering, takes only DISPLAY there.
- The clause is a `blankWhenZeroClause` or, in a screen, also a `blankWhenZero` (`screens.rs` reads both).
- **A screen item of GnuCOBOL with FROM or USING and without PICTURE** has the picture of the item which it names. cobc 3.2 shows spaces for 0 in a zoned or binary number, and shows an edited or alphanumeric item as it is (measured, `design/probes/blank-when-zero/screen.out`). So the clause counts for a number alone, where it is not carried out yet: `like_item_for_gnucobol` of `crates/cobaltite-ir/src/screens/gnucobol.rs` gets `blank_when_zero` and, for `Kind::Number` with FROM or USING, ends at the entry with `not yet: BLANK WHEN ZERO of X, which has no PICTURE and shows a number: write the picture of the number, such as PIC ZZ9 (cobc 3.2, measured)`. This one refusal is in the lowering, as only there the item is known; `check --for run,compile,java` tells it. An edited or alphanumeric item runs.
- The other dialects need nothing for it: Micro Focus refuses such an entry without the clause too ("an item of the screen with FROM, TO or USING needs a PICTURE"), and with IBM, RM/COBOL and ISO:1985 no screen is shown, so that the clause has no effect. A report entry with SOURCE or SUM and no PICTURE is refused in every dialect ("needs a PICTURE").
- **An entry without a picture and without a number runs**: a literal of VALUE, BELL, a line without items. There is no zero to blank, so the result is the same by every reading, and cobc 3.2 takes them. That is why the picture by VALUE of order 4 counts only for items.
- The sign of a Micro Focus screen item without SEPARATE is told once: the lowering, which refuses that sign too, is not reached.

### Pages and certainty

The page comes from `Rules::page_of_blank_when_zero(which)` beside `page_of_one_value`, `which` being `Clause`, `Sign` or `EditedSign`. With a page the issue is `Sure`; without one it is `Unsure`, and the words have no brackets. With a gap in the program (`Program::gaps`) all are `Unsure`, as those of `pictures_of_groups`: the lost text can be a clause or a level.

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

## Where a PICTURE ends

**A comma with a space behind it is a separator and no symbol of the picture.** `PIC 99, VALUE 5` is the picture `99`, as with a semicolon. One place decides it, the native rule `pictureString` of `crates/cobaltite-grammars/src/base.rs`. Everything else asks its node: items, reports, screens, the Linkage Section and prototypes, the window section of Hitachi, `check`, `lint`, the graph, `layout`, `run`, compiled programs and Java. None of them takes a comma off by itself; the one case which needs the meaning of the picture is decided by one function of semantics, `picture::string_of`.

### Steps

1. The tokens are read as far as the first blank, semicolon or end. The rule keeps in mind whether a semicolon or a blank ended it. A blank is:
   - a token which is empty when trimmed: spaces, tabs and, but for `GC`, the ideographic space U+3000 ([below](#blanks-and-semicolons)). Of a token with both kinds of space the first character decides with `GC`;
   - the end of a line, what is behind column 72, a comment, and the end of the text.

   A token skipped by the continuation of a line is no blank, so a picture goes on in a continued line, also behind a comma in column 72.
2. **IBM, ISO from 2002 on, and Hitachi:** if a blank ended it and the last token is `,` or `.`, the rule looks past all blanks. Is the next token a `.` with a blank behind it, then nothing is taken off: `PIC 99, .` is `99,`, and `PIC 99. .` is `99.`. The next `.` ends the entry. The look is between `bookmark` and `rewind`, which give everything back. The parser does not know which pictures are valid, so semantics decides whether the symbol stays ([below](#a-space-before-the-period)).
3. Else the end is taken off and given back to the source, one token at a time, the last one first, with `rewind_data`, as it loses what is behind the token it is given:

| The last token | A blank ended it | A semicolon ended it |
| --- | --- | --- |
| `.` | the period | nothing: `99.;` is the picture `99.` |
| `,` | one comma: `9,999,,` is the picture `9,999,`, and `99, .` is `99` | nothing: `99,;` is the picture `99,` |
| another | nothing | nothing |

4. GnuCOBOL (`GC`) has another table, measured with cobc 3.2 ([cobc-3.2.txt](probes/comma-after-picture/cobc-3.2.txt)):

| The last token | A blank ended it | A semicolon ended it |
| --- | --- | --- |
| `.` | the period, and nothing before it: `99,,.` is `99,,` | the period |
| `,` | up to two commas: `9,999,,` is `9,999`, `9,999,,,` is `9,999,` | one comma: `99,;` is `99` |
| `,`, and a `.` is the last one when the commas are off | the period too, so the entry ends there: `99., VALUE "12."` is refused, as by cobc | nothing more: `99.,;` is `99.` |

The dialect comes with `Parse::with_picture_end`, which both parsers call with `picture_end_of(dialect)` of `crates/cobaltite-grammars/src/decimal_comma.rs`, also for a copybook parsed by itself, whose decimal point is not known. A source which is no program is read again as a copybook, so without it `99., VALUE "12."` of `GC` would be taken. It is an `enum PictureEnd { Separator, BeforePeriod, TwoCommas }`, `Separator` being the default. `TwoCommas` is for `GC`, and `BeforePeriod` for `IBM` (each version), `HITACHI` and `ISO` with another version than 1985. Without a dialect it is `Separator`.

What is given back needs no new code: commas and semicolons are skipped between clauses (`CobolBehavior::can_be_skipped`), and a period ends the entry. The first token of a picture is never a comma, as those before it are skipped (`PIC, 99`), so no picture becomes empty.

### Pages

| Dialect | The rule |
| --- | --- |
| Micro Focus | Comma and semicolon "immediately followed by a space, are separators"; "PICTURE character-strings are delimited only by the separators space, comma, semicolon, or period" (HRLHLHCLANU904). The insertion character `,` or `.` can be the last one of the picture, marked ANS85 (HRLHLHPDF40G) |
| ISO 1985 | X3.23-1985, 4.2.1, pp. IV-4 and IV-5. With an insertion character at the end the clause is the last one of the entry, and a separator period follows at once (p. VI-33) |
| IBM | Enterprise COBOL 6.4 Language Reference, p. 50. "When the last symbol of a PICTURE character-string is a period or a comma, one or more spaces can precede the following separator period" (p. 794, among what COBOL 3 and later versions have; 6.5, p. 814). A comma or period at the end of the picture can have a separator comma or semicolon behind it, and other clauses then (p. 736): `99,, VALUE`, `99., VALUE` |
| ILE COBOL | Language Reference 7.5, p. 183: as ISO 1985 |
| RM/COBOL | Language Reference 12, pp. 6 and 27: a comma, period or semicolon followed by a space "delimits the PICTURE character-string and is not part of" it |
| ACUCOBOL-GT | Reference Manual 8.1.3, 2.1.4 (p. 2-8), and p. 5-57 |
| Fujitsu | NetCOBOL V11.1 Language Reference, separators, and p. 171. BS2000: COBOL85 V2.3 Reference Manual, p. 47, rule 11 |
| HP NonStop | COBOL Manual 862332-003, PICTURE clause: `999.,` "is '999.' followed by a comma separator" |
| ISO from 2002 on | ISO/IEC FCD 1989:2001, 8.3.2: the same separators. Of a space between the last symbol and the period the texts speak against each other: [UDT076](#a-space-before-the-period) |
| Hitachi | COBOL2002 has the functions of ISO/IEC 1989:2002, so as there |
| GnuCOBOL | measured, as above |

### What follows from it

- **DECIMAL-POINT IS COMMA** exchanges comma and period within the picture and in numeric literals (HRLHLHPDF205), not the separators: `PIC 9,99, VALUE 1,5` is `9,99`.
- **`PIC 99, .` and `PIC 99. .`** are `99` with Micro Focus, ISO 1985, RM/COBOL, ILE, ACUCOBOL-GT, Fujitsu and NonStop: the period has to follow the insertion character at once, so with a space the comma is a separator, and the second period is empty. GnuCOBOL has the same, measured. IBM has the comma or the period in the item, where the picture is valid with it.
- **A comma without a space behind it is a symbol**, so `PIC 99,VALUE 5` has the picture `99,VALUE` and is refused with the message of a wrong picture. cobc 3.2 refuses it too.
- **COPY and REPLACE** come before the rule, which sees their result: with `==:P:== BY ==99==`, `PIC :P:, VALUE 5` is `99`. A comma at an end of pseudo-text gets lost there, see Known limits.
- **A picture with a comma or period at its end** is written `PIC 99,.` or `PIC 99..` at the end of an entry, or with a second separator before other clauses.
- `long_words.rs` and `conditional_compilation.rs` follow a PICTURE by themselves, for the length of names and for `PICTURE 1`. They look at where it ends by a space and how it begins, so a comma at its end does not matter, and they stay.

### A space before the period

**Where the parser left a last `,` or `.` with spaces and the period of the entry behind it (step 2), the symbol belongs to the picture only if the picture is valid with it. Else it is the separator and is taken off, for IBM as for ISO and Hitachi:** `PIC X(3). .`, `PIC X(3), .`, `PIC S99, .`, `PIC S99. .` and `PIC 9.99. .` have one reading and run.

- `pub fn string_of(string: &Rc<Tree>, settings: &PictureSettings, constant: &dyn Fn(&str) -> Option<u64>) -> String` in `crates/cobaltite-semantics/src/picture.rs` gives the text of a `pictureString`. It takes the last symbol off if
  - the string ends with `,` or `.`, and the next token of its entry which is no blank and no comment is the `.` which ends the entry and does not stand right behind the string; what the continuation of a line skips is no blank (`fn is_before_a_space(string) -> bool`); and
  - the text with the symbol is not valid: `Picture::parse` refuses it, its category is not `NumericEdited`, it begins with S, the last symbol is the decimal point (`.`, or `,` with DECIMAL-POINT IS COMMA) and a `P` stands anywhere in the string, as in `99P.` and `PP99.`, or one of these stands right before the last symbol, `-(3)` counting as `---`:
    - `CR` or `DB`, which have to be the rightmost characters (Enterprise COBOL 6.4 Language Reference, p. 221);
    - a fixed `+` or `-`, which is the first or the last character (the same page): `ZZ9-,`. The sign is a floating one, and the picture valid, if there is another of the same sign before it and before it stand only that sign, a currency symbol and `,` `.` `B` `0` `/`: `--,`, `-,--.`;
    - `P`, where the last symbol is not the decimal point: `99P,`. The figure on p. 211 lets no P stand before the decimal point, and before a comma only the P to the left of the digits, so `PP99,` is valid. ISO/IEC FCD 1989:2001 has the same (13.16.38, rule 13, and table 11); in Micro Focus P and `.` "cannot both occur" (HRLHLHPDF40G).

    For this test a constant in parentheses has its value: with N = 3, `-(N),` is `---,`, whose sign is floating.
- All who read a picture take the text from there, before constants are put in: `item()` in `build.rs`, `types.rs`, `number_clauses.rs`, and `Lowerer::picture` in `crates/cobaltite-ir/src/reports.rs`, which reports and screens both use. `PIC S99,.` without a space keeps its comma and is refused for its S.
- The other clauses do not take part: `COMP PIC 99, .` is the picture `99,`, which COMP refuses.

**For ISO from 2002 on, and Hitachi, a picture with `,` or `.` as its last symbol, spaces, and the period of the entry is the point `UDT076`, refused by default.**

- ISO/IEC FCD 1989:2001 has both: 13.16.38, rule 8 (p. 321), wants the picture "followed immediately by the separator period"; its list of changes, item 101 (p. 837), says that "one or more spaces may precede the following separator period". The draft of 2009 has the rule. That of 2010 adds "without an intervening separator space" (p. 341; 8.3.2, rule 8 d, p. 85), so there the comma could only be a separator.
- `DataBuilder::space_before_the_period(&division)` in `build.rs`, called behind `blank_when_zero_with_star`, looks at each `pictureString` below the data division. It asks the point if `is_before_a_space` holds, `string_of` still ends with the symbol, and `Rules::space_before_period_of_picture_is_told` does not hold. That goes by the dialect of the source, as the parser does, and not by that of the rules: `--dialect ibm --rules MF` runs, and `--dialect iso:2002 --rules IBM` asks the point (`Rules::read_as`, set by `with_syntax`). The parser leaves such a string for the dialects of step 2 alone, so no other is asked. A string which is followed by `,` or `;` is not meant.
- The issue is `check.data.picture`, `Sure`, at the string, so nothing runs before it. Words, with what the registry adds: `not supported: the picture 99, with a space between its last symbol and the period of the entry: write PIC 99,. for an item which shows the comma, or PIC 99. for one without it`; for a period `… write PIC 99.. for an item which shows the period, or PIC 99. for one without it`.
- `unguaranteed` accepts it with the value `symbol`: it belongs to the picture, as item 101 has it, and there is no other text which gives the space a meaning. No `measured`: cobc 3.2 is evidence for GC alone.

### Blanks and semicolons

- **A tab is a space** in the source of every dialect; cobc has the same (measured).
- **U+3000 is taken as a space** between words by the reader of the source, for every dialect and not only behind a picture. A page has it for Hitachi (日本語空白 "as a separator", COBOL2002 拡張仕様編, 3021-3-605-60, p. 545), and for Micro Focus with `NODBSPACE` and `CONVSPACE`, which make spaces of it (HRCDRHCDIR26, HRCDRHCDIR2J). For Micro Focus with `DBSPACE`, the default, and for IBM no page was found: HRLHLHCLANU904 and p. 50 say "space", and the pages on double-byte spaces are about data. The rule does not change what is taken there.
- **GnuCOBOL refuses U+3000 right behind a picture or its comma** (`invalid PICTURE character`, measured). So with `GC` it is a symbol of the string, and `picture.rs` refuses it. Elsewhere in a source `GC` still takes it as a space, also behind `99;`.
- **A semicolon without a space behind it**, as in `PIC 99;VALUE 5`, ends the picture too. The pages make it a separator only before a space. But a semicolon is no symbol of a picture in any dialect, so the text has one reading; cobc takes it as well (measured).

## Constants, REDEFINES and names of level 78 which the pages forbid

Micro Focus only (`Rules::forbids_constants_which_change`, and not with `settings.acu`), at every release. The data of a class and of its objects do not count (`Program::is_object`), as CONSTANT is another clause there; the data of a method do (DAT-870, DAT-871). All rules are in one file, `crates/cobaltite-semantics/src/forbidden.rs`. Each finding is a `Certainty::Sure` issue, or an unsure one [beside a gap](#certainty-and-the-end-of-the-lowering), and that is all: `lower.rs` turns each sure issue into an error, so `run`, `compile` and `java` refuse the program before anything runs, and `check` and `lint` tell it. The IR, interpreter, runtime, LLVM and Java have no rule and no change. Four forms which no page settles are points of the registry, refused by default: `UDT073`, `UDT074`, `UDT075` and `UDT077`. `analyze` refuses nothing: the graph has the items and their lengths as before, and does not tell the error.

The programs of the rows are in `apps/cobaltite-cli/tests/data_cases.txt`. What those up to DAT-813 did without the rules is in [probes/data-forbidden/cases.txt](probes/data-forbidden/cases.txt).

### Where it is called

In `analyze_by` of `crates/cobaltite-semantics/src/lib.rs`:

| Function | Place | What it needs |
| --- | --- | --- |
| `forbidden::check(p)` | last in the loop over the programs which begins with `layout::compute`, after `refuse_signs_as_operators` | items, types, `redefines` |
| `forbidden::names_before_their_entries(&mut model)` | right after `xml_syntax::check` | what each name stands for, and the constants which an XD cannot use (HRLHLHXMLS16): where that is told, nothing is told here |
| `forbidden::check_uses(&mut model)` | right after `uses::analyze`, before `overlaps::check` | `Program::uses` |

One node gets one issue of these rules: a second finding at the same node is dropped. Within a table below the first row that holds is told.

### Certainty and the end of the lowering

- **Beside a gap everything here is unsure.** If the program with the item, or the one with the statement, has a gap (`Program::gaps`), each issue of these rules is `Certainty::Unsure`, with the same words, and no point of the registry is asked. The lost text can hold the item which completes a group, a VALUE, the entry of a constant or the object of a REDEFINES. `Builder::certainty` does the same for REDEFINES today. The gap itself stops the program (DAT-600). For a constant before its entry a gap in a program around counts too, as the lost text can have a constant of the name.
- **The end of the lowering is that of [BLANK WHEN ZERO](#where-the-lowering-stops).** It stands before the storage of any program and stops at each sure issue whose ID begins with `check.data.`. All IDs here do, also those told at a statement of the Procedure Division. No second end is needed.
- **What is told with both in place:** every sure issue of every program of the model, what is not understood, and the gaps, each once. Two faults of one entry, such as BLANK WHEN ZERO on a signed number and CONSTANT at level 02, are both told. What only the lowering finds is not told until the data description is right: DAT-494 has the message of CONSTANT alone, and not `K has the picture 1`.
- `forbidden::check` runs behind `number_clauses::check`, which stands directly behind `layout::compute`. Neither reads the issues of the other. `Program::doubt` treats the issues here as all others.

Three helpers:

- `is_constant(item)`: the node is a `dataDescriptionEntry` and one of its own tokens (`child_tokens`) is `CONSTANT` and counts (`counts` of `syntax.rs`), as the tokens of a comment in the entry are there too. Right behind the level-number of an entry without a name it is the name, which comes first in an entry (HRLHLHPDF402, HRLHLHPDF408), as the word is not reserved without ISO2002 (HRLHLHARES01U005): `01 CONSTANT PIC X` (DAT-529) and `01 CONSTANT VALUE "AB"` with items in it (DAT-639) are no constants, though the parser takes the word for the clause. `01 CONSTANT CONSTANT PIC X` has the clause. The word is no clause node, and a name is below `entryName`. At level 21 on, `05 CONSTANT PIC X VALUE "Q".` has no name in the parse, yet the rules of CONSTANT take the word right behind the level-number as the name, as for an entry of level 01: it is no constant, so no rule for CONSTANT applies, and `INITIALIZE G WITH FILLER` initializes it as the FILLER it is; this is what runs today.
- `below(p, id)`: all items in a group, in the order of the source, without level 66 and without the parts which Pro\*COBOL makes of `VARYING` (`is_varying_part`).
- `places(node)`: a number for each node of the program in the order of the source, by a walk from the node of the program which leaves out the units in it (`is_unit`). COPY needs nothing: the text of a copybook is in the tree where it is copied.

**A type or an EXTERNAL record with CONSTANT before the other word** (`constantEntry_level01` of `Cobol.kg`): the constant of ISO and GnuCOBOL, `01 K CONSTANT AS 5`, is tried in every dialect, and reads the one word of `01 T CONSTANT TYPEDEF.` as a name. Behind `CONSTANT [globalClause]` stands `%not ([IS] (TYPEDEF | EXTERNAL) .)`, so the entry is a data description. Both words are reserved wherever such a constant is known. With more clauses behind, or in another order, the entry is parsed as one already. CONSTANT may stand with TYPEDEF (bfc1742953038379, Syntax Rules) and EXTERNAL (General Rules).

**The words for an item with the name CONSTANT** (`resolve.rs`, where a name is told as not defined, beside `why_not_used`): for Micro Focus, if the name is CONSTANT and an entry of the program has the word right behind its level-number (the test of `is_constant` below, taken out as `has_constant_for_a_name`): `CONSTANT is not defined: the word is reserved from level 21 on (fac1742952204520), so 01 CONSTANT is an item without a name: give the item another name, or write $SET REMOVE"CONSTANT" before the program`. The level-number is that of the entry. Whether the word is reserved is decided by the source dialect (`source_is_of_micro_focus`), not by the release of `--rules`: with `--dialect MF` and rules of an older release (as `syntax = "MF:VC-2.3"` in a rule file), the word is still reserved and the message with the table and `REMOVE"CONSTANT"` is told (DAT-928); `--dialect MF:VC-2.3` is the level whose words make the name run (DAT-927).

### What CONSTANT cannot be on

`check`, ID `check.data.constant-item`, at the entry, for each written item (`copy_of` is none, the node is a `dataDescriptionEntry`). `K` is the name or `FILLER`. All messages end as shown.

First, for an item with or without CONSTANT: its `redefines` is an item with CONSTANT: `B cannot redefine K, which is described with CONSTANT (GUID-7F6B6B3B): leave out one of the two clauses`.

Then, for an item with CONSTANT, `K cannot have CONSTANT, as <why> (GUID-7F6B6B3B): <what to do>`:

| Order | What holds | why | what to do |
| --- | --- | --- | --- |
| 1 | The level is not 01 | `it is not of level 01` | `describe it at level 01, or leave CONSTANT out` |
| 2 | THREAD-LOCAL beside it, or the Thread-Local-Storage Section (`node.ancestor("threadLocalStorageSection")`) | `it has THREAD-LOCAL`, or `it is in the THREAD-LOCAL-STORAGE SECTION` | `leave CONSTANT out` |
| 3 | `section` is neither `WorkingStorage` nor `Linkage` | `it is not in the WORKING-STORAGE or LINKAGE SECTION` | `describe it there, or leave CONSTANT out` |
| 4 | REDEFINES beside it | `it has REDEFINES` | `leave out one of the two clauses` |
| 5 | The first of the item and those `below` it for which one of the next rows holds | | |
| 5a | `externalFormClause` | `it has EXTERNAL-FORM` | `leave CONSTANT out` |
| 5b | Elementary, and `Float`; `Double` or `Decimal`; or a pointer type: `Pointer`, `ProcedurePointer`, or `Usage::Other` whose first word is `POINTER-32`, `FUNCTION-POINTER`, `PROGRAM-POINTER`, `EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER`, `SEMAPHORE-POINTER` or `THREAD-POINTER` | `its USAGE is COMP-1`; `COMP-2`; the word of the pointer, as `EVENT-POINTER` | `leave CONSTANT out` |
| 5c | Elementary, and a picture of `Category::Boolean` | `its picture is that of a boolean item` | `describe it with PIC X, or leave CONSTANT out` |
| 5d | `indexedBy` in its `occursClause` | `it has the index-name I` | `leave INDEXED BY out and use a subscript` |
| 5e | It has OCCURS and an item around it has OCCURS too | `it is a table in a table` | `describe it as one table, as one level of OCCURS is allowed` |
| 5f | Elementary, no `value_clause` on it or on an item around it, and VALUE is asked for (below) | `it has no VALUE` | `give it VALUE, or leave CONSTANT out` |

- For an item `A` below `K` the why names it: `A in it has EXTERNAL-FORM`, `the USAGE of A in it is COMP-2`, `the picture of A in it is that of a boolean item`, `T in it has the index-name I`, `T2 in it is a table in a table`, `B in it has no VALUE`. For 5e the page is `bfc1742953038379`, in place of GUID-7F6B6B3B, which has the sentence among its general rules.
- **The pointer types are a list of their own**, a function `is_any_pointer` in `forbidden.rs`: the page says "any pointer type", and HRLHLHPDF40Q names these. `Usage::is_pointer` is not changed, as it tells which usages have the storage of an address.
- **USAGE INDEX is no reason.** The page names index-names, and an item of USAGE INDEX has none. In the Linkage Section such a constant runs (DAT-601); in Working-Storage 5f holds for it, as the item can have no VALUE.
- Without CONSTANT an item with PIC 1 and the pointers to events, monitors, mutexes, semaphores and threads are still refused where they are not carried out yet. That is why 5c names PIC X first.
- **The list of the page holds for the items below too.** CONSTANT is only at level 01, and the page asks for VALUE of "every elementary item"; an index-name and a USAGE are of the items in the record.
- **REDEFINES below a constant is refused only by 5f.** COBCH1982 (`zmy1742953275771`) explains the rule as one of the entry with both clauses. An item which redefines another cannot have VALUE itself (HRLHLHPDF40K), so its record needs one: DAT-504 runs.
- **VALUE is asked for** (5f) only in the Working-Storage Section, and not
  - with EXTERNAL, which excludes VALUE (HRLHLHPDF409): "CONSTANT items used for EXTERNAL and LINKAGE SECTION" are only not modified by the program (general rules of the page);
  - in the Linkage Section: `01 p2 pic x(10) constant.` in the example of COBCH1698 (`nye1742953255844`);
  - with TYPEDEF on the entry, or where the item, one below it or one around it has `type_of`: neither can have VALUE (HRLHLHPDF40P, HRLHLHPDF40Q), and the page leaves out TYPEDEF.

### A constant which a statement could change

`check_uses`, ID `check.data.constant-item`, at the name in the statement (`Use::node`), in the program which has the statement (`Use::program`). It asks `Program::uses`, the only place which knows what each statement does with an item, and adds nothing to it.

For each `Use` of each program, `u.item` is **given a value** if

- `u.access` is `Write`, `Update` or `ReadWrite`, implicit or not: FILE STATUS, CRT STATUS, keys, the items of a screen at ACCEPT, SQL `INTO` and CICS are in it, and so are condition-names, level 66 and what CORRESPONDING and INITIALIZE reach. Not the record of a file which READ or RETURN of it fills, or which FDCLEAR clears after WRITE or OPEN: `is_filled_record` asks for one of these four statements and for the name in the record's own entry as the node: only the uses which such a statement has of the records of its file are there. The page has "cannot be used in an operand that the statement could modify" (bfc1742953038379) and names neither files nor records, and the operand of READ is the file (DAT-634). Ours: a data item of FILE STATUS or CRT STATUS and a screen item with USING or TO stay refused, also in the record of a file, as a clause names each of them to be written, while a record is filled as a whole (DAT-507 to 509, DAT-566; [search record](../docs/evidence/micro-focus.md#mf-constant-address-redefines-01)). Not what INITIALIZE does not surely write (`Use::may_keep`). `ALL TO VALUE` leaves an item without a VALUE "specified in the data description entry of the elementary data item", also if its group has one (HRLHLHPDF90B, DAT-525), and REPLACING NATIONAL an item of category DBCS (DAT-526). A record which the statement names, as in WRITE FROM, is refused; or
- `u.access` is `Any`, and it stands at one of the places which [the table of the `Any` places](#places-where-uses-does-not-tell-what-happens) refuses.

It is **a constant** by the first that holds:

| | Message |
| --- | --- |
| A1. The item is its own record (`record_of`) and `is_constant` | `K cannot be given a value, as it is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move K to another item and change that` |
| A2. Its record is another item and `is_constant` | `A cannot be given a value, as K, which it is in, is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move A to another item and change that` |
| B1. It, or an item around it, is **constant by its type** | `U cannot be given a value, as its type T is described with CONSTANT (HRLHLHPDF40Q): leave CONSTANT out of the type, or move U to another item and change that` |
| B2. An item below it is constant by its type, and the name in the statement has no reference modification; with a subscript it is that element, whose own items change (`V(2)`, DAT-631) | `V cannot be given a value, as V1 in it, whose type T is described with CONSTANT, would change (HRLHLHPDF40Q): leave CONSTANT out of the type, or change the other items of V` |
| B3. It is a whole item (`is_whole` of `overlaps.rs`), and an item which is constant by its type shares bytes with it: `bytes` of `overlaps.rs` gives the same storage for both, the ranges meet, and both are in records with the same first description by REDEFINES. That is a redefinition, or a level 66, and not a second record of a file, which no page calls a change of the first (DAT-527) | `W cannot be given a value, as V1, which shares its storage and whose type T is described with CONSTANT, would change (HRLHLHPDF40Q): leave CONSTANT out of the type, or change items beside V1` |
| C. As B1, B2 or B3, with a **group type** in place of the elementary one | the point `UDT075`, below |

- **Constant by its type**: `type_of` of the item, or of what it is a copy of (`copy_of`), or the `type_of` of that and so on, is a TYPEDEF (`is_type()`) with `is_constant`. The kind is that of this TYPEDEF: elementary without children, a group with them.
- "an elementary item with the same attributes as the programmer-defined usage" (HRLHLHPDF40Q) settles the elementary type.
- **Such an item can stand at any level and be redefined.** The rules for the entry are about the clause, which stands at the type. What is refused is only the change: DAT-607 reads through a redefinition and changes the bytes beside the item.
- **INITIALIZE of a group writes only what `initialize::initialized` surely gives a value**, so B2 and B3 ask these items in place of the group: a FILLER, a redefinition and an index data item keep theirs (HRLHLHPDF90B; DAT-632). With a phrase which chooses by category `uses` has the items themselves: DAT-633 writes nothing into the constant and runs. For CORRESPONDING `uses` has the pairs (DAT-636).
- **INITIALIZE leaves out a constant in the group**, as it excludes what is no valid receiving operand of a MOVE (HRLHLHPDF90B). It keeps its value, as FILLER does ([below](#initialize-leaves-a-constant-out)). INITIALIZE which names the constant itself is refused by A and B1, and one of a group in which another item shares bytes with the constant by B3 (DAT-914).
- **B2 and B3 tell only what is certain.** B2 goes by the description alone, so a table around the item, or the item as a table, makes no difference. Nothing is told with `V(1:n)` (DAT-608), nor by B3 for an item in a table or a place which is not known (`bytes` gives none): Known limits.
- `bytes` and `is_whole` of `overlaps.rs` are `pub(crate)`. The constants by type are collected once for each program.
- A statement which is never reached counts too: the page speaks of the item as an operand.

**`UDT075`**: whether the item of a group type has the CONSTANT of the type. The page gives the item what is subordinate in the type, and the clause stands at the type itself ([search record](../docs/evidence/micro-focus.md#mf-constant-address-redefines-01)). The point is asked where the item is changed, not at its entry. Place: `not supported: TA is given a value, and it is in an item of the group type T, which is described with CONSTANT (HRLHLHPDF40Q): leave CONSTANT out of the type`; for the item of the type itself `U is given a value, and it is an item of the group type T, …`; for B2 and B3 `V is given a value, and U, which would change, is an item of the group type T, …`.

**SET ADDRESS OF.** For each `Use` with `Access::Any` take `uses::path(&u.node)`, whose first node is the `setStatement`.

- **A sender**: the second node is `to`, an `addressOf` follows, and behind that there is neither `subscript` nor `referenceModifier` (the `I` of `ADDRESS OF E(I)` is only read, and `K(2:1)` names `K` before its modifier).
- **A receiver**: the second node is `addressOf`, again without a subscript or modifier. The receivers of a sender are those with the same `program` and `step`, in the uses of all programs.

| What holds | Told, at the name |
| --- | --- |
| The sender is a constant by A1, A2 or B1 (by A2 with `K, which it is in,` as above), and a receiver is neither a constant by A1 or B1 nor of a group type with CONSTANT. The first such receiver is named | `the address of K cannot be given to L, as K is described with CONSTANT and could be changed through L (COBCH1966): move K to another item and take the address of that`; by B1 `… to L, as its type T is described with CONSTANT and it could be changed through L (COBCH1966): …` |
| A receiver is a constant by A1 or B1, whatever is behind TO | the point `UDT073` |
| A command of EXEC CICS gives ADDRESS OF the item another address, as `GETMAIN SET(ADDRESS OF L)` or `ADDRESS CWA(ADDRESS OF L)`: `Use::new_address` is `Some`, with either value, and the item is a constant by A1 or B1. It has no `setStatement` in its path | the point `UDT073`, with the same words (DAT-629) |
| A CALL of a routine of the library gives ADDRESS OF the item an address, by the table of the routines (`AddressUse::Given`, `address_by_routine` of `given.rs`), as `CBL_ALLOC_MEM` does. Not one which ends an address, as `CBL_FREE_MEM` | the point `UDT073`, with the same words (DAT-681, 682) |

- **`UDT073`**: whether ADDRESS OF a CONSTANT record of the Linkage Section can be a receiver, in SET or in a command of EXEC CICS. The bytes of the record stay as they are, and the page forbids "an operand that the statement could modify" without telling whether this is one. Place: `not supported: the address of L is set, and L is described with CONSTANT (bfc1742953038379): leave CONSTANT out of L`; by B1 `… and its type T is described with CONSTANT (…): leave CONSTANT out of the type`.
- Where each receiver is a constant too, COBCH1966 is not told: nothing could be changed "indirectly" (`iqj1742953274468`). `UDT073` is asked there as well (DAT-573, DAT-611).
- A receiver or sender of a group type (C) is not asked here: `UDT075` is asked where the item is changed.
- `SET pointer TO ADDRESS OF K` has no `addressOf` in second place and runs. So does `SET ADDRESS OF L TO ADDRESS OF V` for a group with a constant by type in it (DAT-609): COBCH1966 names the address of the constant itself.

### INITIALIZE leaves a constant out

**One mark on the item answers for every place: `DataItem::keeps_constant`.** It is set where the constants by type are found (`Constants::of`), for an item whose elementary type has CONSTANT, before `uses::analyze`; not for one of a group type, which is the point `UDT075`, and not for a CONSTANT at level 01, whose items no INITIALIZE of another group reaches. `kept_by_initialize` goes.

| Place | What it does with the mark |
| --- | --- |
| `initialized` of `semantics/src/initialize.rs` (check, graph `pieces.rs`, `forbidden.rs`) | leaves the item out, unless it is the item which the statement names |
| `initialized_by_category` of `uses.rs` | gives the items one by one also for an INITIALIZE without a phrase, if a marked item is in the group; so the graph has no write to the constant (DAT-917) |
| `initialized_in_group` of `forbidden.rs` | nothing of its own: the targets are those of `initialized`, so B2 does not meet the constant, and B3 does where a target shares its bytes |
| `initialize` of `types.rs` | passes over the item: no remark on a literal which it never gets (DAT-919) |
| `is_receiver` of `ir/src/strings.rs` | false; `elementary`, `addresses_in`, `initial`, `is_initialized` and `bit_items_in` of `bits.rs` ask it |
| `cleared` of `java/src/areas.rs`, for a group which is an area of bytes, and `initialize_method` of `java/src/data.rs`, for one whose items are fields | pass over the item, beside the test for an item without a name. Which of the two a group has depends on what else the program does with it, so DAT-910 has it both ways: with the group shown whole, and with its items shown alone |

- Interpreter, compiled code and the rest of Java get bytes and moves for the other items, as with FILLER today (DAT-632), and need nothing.
- `WITH FILLER` names items without a name, not constants: one which is both is kept (DAT-915).
- A VALUE phrase does not reach it either; its value is that of its type already.

### Places where `uses` does not tell what happens

`Access::Any` stands where `uses` does not know whether the item is changed. A constant there is refused only where the page or the statement makes the change certain. The sources are `tests/reads/any.tsv` (parts of statements without an answer), `decided` and `reference` in `uses.rs`, and `embedded.rs`.

| Place | Decision, and why |
| --- | --- |
| RETURNING or GIVING of CALL and INVOKE: `u.implicit` is false and `uses::access(&u.node)` is `Write` with the name resolved to one item | refused: the item gets the value |
| `PROCEDURE DIVISION … RETURNING K` with K of the Linkage Section | runs: no page tells that the header gives K a value (DAT-625). One of Working-Storage is refused already, `P is not in the LINKAGE SECTION` |
| `PROCEDURE DIVISION USING K` with K of the File Section or the Working-Storage Section: `u.step` is none, the `dataName` is in the `using` of the `header`, `section` is `File` or `WorkingStorage` | refused: the contents of the argument are "moved to data-name-1 prior to executing the first statement" (`rxe1765796229471`), DAT-628, DAT-679 |
| The same with K of the Linkage Section | runs: K is a description of the argument (DAT-577) |
| CALL USING, BY REFERENCE or without a word | runs: valid by `bfc1742953038379` |
| INVOKE USING or BY REFERENCE, INVOKE … AS, an argument in parentheses with REFERENCE or OUTPUT | runs: the method says what it does |
| An argument of a function of the user, which gets it by reference | runs, as the CALL: the function tells what it does (DAT-683) |
| ENTER with a name as an argument; PERFORM of a section with arguments by reference | runs, as the CALL |
| `ENTRY … USING K` with K of the File Section or the Working-Storage Section: the `dataName` is in the `entryStatement` of `uses::path` | refused, as in the header: the contents of the argument are "moved to data-name-1" (HRLHLHPDF902), DAT-630, DAT-680 |
| The same with K of the Linkage Section, also in a prototype | no finding of this rule: K is a description of the argument. ENTRY with USING in a program is refused as not supported, with its own message |
| USE FOR DEBUGGING ON K | runs: K is only watched |
| CORRESPONDING, for the group itself where the items are not known; a name with several meanings | runs, or is refused with its own message; the items which are known have uses of their own |
| A key or another item of a file where no page tells what the statement does with it | runs |
| FROM, TO and USING in the entry of a screen | the entry runs; ACCEPT of the screen has a use with `Write` |
| ALLOCATE K; ACCEPT … FROM WINDOW; SET without TO, UP or DOWN | runs |
| ADDRESS OF K outside of SET ADDRESS OF | runs, but where a command of CICS or a routine of the library gives K the address: `UDT073`, as above |
| ADDRESS OF PROGRAM K | runs: K has the name of a program and is only read (HRLHLHCLANU045F012). `side_of_set` leaves it out, as sender and as receiver |
| EXEC SQL: an argument of a procedure or of CALL without a direction, or with IN OUT; a cursor variable; a LOB which is IN OUT; USING of a prepared statement which can give a value; FREE; a descriptor, and REF in it; WHENEVER … DO CALL; a block of PL/SQL whose structure is not known | runs: only the database, or a later statement, knows |
| EXEC CICS: COMMAREA and other options for which `cics_access` has `Any`; `ADDRESS OF K` where it is only named, so that `Use::new_address` is none | runs: only the program or command which gets them knows |
| EXEC DLI: an option without a rule | runs |

- **In a block of PL/SQL** the target of `:=` and of INTO, and an argument or bind with OUT, are `Write` in `embedded::block_access` already. So the first rule refuses them, and no place in this table is needed (DAT-627).

### REDEFINES behind other storage

`check`, ID `check.data.redefines`, at the `redefinesClause` of each written item with `redefines`: `C cannot redefine A, as B, which is between the two, has storage of its own (HRLHLHPDF40K): put C right behind A`.

The entries between are the items with a number between `redefines` and the item itself which have the same `parent` and the same `section`; the first which defines new storage is told. These define none:

- level 66, and an item with a `redefinesClause` (levels 78 and 88 are no items);
- a TYPEDEF (`is_type()`), which allocates no storage (HRLHLHPDF40P);
- at level 01 and 77 a record of the file of `redefines` (`file` is the same and not none), as the records of one file redefine each other (general rules of HRLHLHPDF40K).

Two sections differ for the records without a parent:

- `Linkage`: the point **`UDT074`**, at the same clause and with the same list of entries between: whether a record there "defines new character positions". "No storage is allocated for data items defined in the Linkage Section" ([search record](../docs/evidence/micro-focus.md#mf-constant-address-redefines-01)). Place: `not supported: L3 redefines L1, and the record L2 of the LINKAGE SECTION is between the two (HRLHLHPDF40K): put L3 right behind L1`. Below level 01 the rule holds there as everywhere.
- `Communication` is not looked at: the records behind a CD redefine its area.

`redefines` is the nearest earlier item of the name with the same parent and section, also when that redefines another one itself, so a chain needs no rule of its own. A table DEPENDING ON in one of the two is not looked at here.

### VALUE where an entry cannot have it

`value`, in `check`, ID `check.data.value-place`, at the `valueClause` of the entry: `C cannot have VALUE, as <why> (<page>): leave VALUE out<what to do>`. The clause counts which the item has by itself or by the type which its USAGE names (`DataItem::value_clause`); one of the type is told at the entry of the item, with `leave VALUE out of its type`. Condition-names and constants have a clause of their own entries, and are no items.

The first line which holds is told, once for each VALUE:

| Why | Page | What to do |
| --- | --- | --- |
| The item, or a group around it, has a `redefinesClause`: `it redefines A`, or `B, which it is in, redefines A` for the nearest one | HRLHLHPDF40K, HRLHLHPDF40R | [Below](#what-to-do-with-the-value-of-a-redefinition) |
| The item or a group around it has an `externalClause`: `it is EXTERNAL`, or `E, which it is in, is EXTERNAL` | HRLHLHPDF409 | By a statement: [below](#what-to-do-with-the-value-of-a-redefinition) |
| Its record is one of a file whose FD has the clause: `its file F is EXTERNAL`. Records are "data description entries subordinate to an FD or SD entry" | HRLHLHPDF409, HRLHLHPDF40D | the same |
| A group around it has a VALUE: `G, which it is in, has one` for the nearest one | HRLHLHPDF40R: "cannot be specified at subordinate levels within this group" | `, or leave it out of G and give the other items in G a VALUE of their own`; with a VALUE at more groups around it, all are named, `out of H and G`, and the outermost has the items |

- **It asks for the clause, and not for `redefines` alone.** The records of a file share their storage without the clause and can have a VALUE each (DAT-828), and the record behind a CD has `redefines` by its place.
- Every section counts, also those where VALUE only tells INITIALIZE something: the two pages name none as an exception.
- Not told here, as it is told already: VALUE of an item in a TYPEDEF (`check.types.value-in-type`), VALUE beside a type (`check.types.refused`) and in an XD (`check.data.xd`).
- The VALUE of a group with items which are not DISPLAY, or are JUSTIFIED or SYNCHRONIZED, runs, though the page forbids it (DAT-139, DAT-140, DAT-333): the page tells the result, as "the group area is initialized without consideration for the individual elementary or group items".
- Two faults of one entry are two messages: REDEFINES behind other storage is told at its clause, and VALUE at its own.

#### What to do with the VALUE of a redefinition

`in_place_of_value`, by the item A which has the storage first, behind all redefinitions around and below. The first line which holds:

| Condition | Words behind `leave VALUE out` |
| --- | --- |
| All bytes of the item have a first value, by a VALUE of A, of items in it or of a group around it | `, as the storage has the first value of A`, or of that group |
| A, or a named item in it, has the same bytes and is described alike (`is_alike`), and can have a VALUE: no type (HRLHLHPDF40Q), no INDEX, not EXTERNAL, and no other VALUE around it or in it | `, and give it to A` |
| The item has no name | `, give the item a name, and the value with a statement, such as MOVE` |
| Else | `, and give the value with a statement, such as MOVE`, or `SET` for an address or an index |

- `is_alike`: both are characters (alphanumeric items of USAGE DISPLAY, or groups of such items which can have a VALUE), or both are elementary with the same USAGE, SIGN and picture. The VALUE ZERO of a COMP item is binary zeros, and at `PIC X(4)` it is the characters `0000` (DAT-860). Neither has OCCURS nor is in a table.
- An item whose layout is not certain, or which is only partly covered by first values, gets the statement: it is right for every kind.

### EXTERNAL where an entry cannot have it

`external_clause`, in `check`, ID `check.data.external-place`, at the `externalClause` of the entry: `E cannot be EXTERNAL, as <why> (<page>): <what to do>`. "The EXTERNAL clause can be specified only in data description entries in the Working-Storage Section whose level-number is 01" (HRLHLHPDF402). The first line which holds is told:

| Why | Page | What to do |
| --- | --- | --- |
| 1. `it is a record of the file F`, or `it is in a record of the file F` | HRLHLHPDF402, HRLHLHPDF409 | `give EXTERNAL to the FD, or leave it out`; for a sort file, or where a record of the file has a VALUE, `leave EXTERNAL out` |
| 2. `it redefines A` | HRLHLHPDF402 | `leave EXTERNAL out, as A has it for the same storage` where the first item of the storage has it; `leave EXTERNAL out, and give it to A if the storage has to be external` where that can have it and no VALUE is in it; else `leave EXTERNAL out` |
| 3. `it is in the LOCAL-STORAGE SECTION` | HRLHLHPDF306, HRLHLHPDF402 | `describe it in the WORKING-STORAGE SECTION, or leave EXTERNAL out` |
| 4. `it is not in the WORKING-STORAGE SECTION` | HRLHLHPDF402, HRLHLHPDF409 | `describe it there, or leave EXTERNAL out` |
| 5. `it is of level 02 and not 01`, 77 too: no example of the manuals has the clause there | HRLHLHPDF402 | `describe it at level 01, or leave EXTERNAL out` |
| 6. `it has no name` | HRLHLHPDF402 | `describe it with a name, or leave EXTERNAL out` |
| 7. `it has THREAD-LOCAL` | HRLHLHPDF402 | `leave out one of the two clauses` |

- Told already, and not here: in the Thread-Local-Storage Section (`Builder::walk`, HRLHLHPDF304), beside TYPEDEF (`check.types.beside-typedef`) and in an XD (`check.data.xd`).
- The REDEFINES is told before section, level and name, as none of these would do for such an entry (DAT-868, DAT-869). In lines 3 to 6 the words have all that the entry lacks: `describe it there at level 01 with a name without THREAD-LOCAL, or leave EXTERNAL out`.
- With a VALUE too, both are told, each at its clause.
- In a method the clause is allowed in the Working-Storage Section (HRLHLHPDF409, DAT-870). Not yet: EXTERNAL of instance data, which that page forbids; it is taken.
- The other dialects keep `not supported: EXTERNAL here` of `lower.rs` (DAT-858).
- Not yet: a record without a name of a file with EXTERNAL or GLOBAL, which the same page forbids. It runs.

### LENGTH, SIZE and START in a level 78

`check`, ID `check.data.level-78`, at the entry of the constant, whether anything uses it or not. For each constant whose node is a `constantEntry` with a `constantValueClause`, each name behind LENGTH, SIZE or START is looked up with `named_item` of `constant_expressions.rs`; one it does not find is told where it is told today. The entries are those of `entries_in` of the same file. An item which its type gives is where the item with the type is written: go up `parent` to the first written one.

1. The entry of the item is behind that of the constant: `L has LENGTH OF T, which is described only after it (HRLHLHPDF40R): put the level 78 behind T`.
2. LENGTH and SIZE of a group with at least one written item in it, and no entry between the two which completes it: `L has LENGTH OF T, a group which is not complete there (HRLHLHPDF40R): put the level 78 behind the next item of the same or a lower level number, or describe such an item between the two`. What completes it is a `dataDescriptionEntry` whose level is not higher than that of the group, with 77 taken as 1 (66 and 88 are higher than any); its section does not matter.

- The word in the message is the one of the source. START does not ask for a complete group: the rule names "LENGTH parameters".
- A group whose items all come from its type is complete with its entry: no item can follow in it (HRLHLHPDF40Q).
- The end of the section or of the Data Division completes nothing: the rule asks for "the appearance of another data item". COBCH1041 has "Value of 0 assumed", without telling its severity, so 0 is no result which the program is known to have.

`items_measured(clause)` in `constant_expressions.rs` gives the pairs of word and name. It goes over the pieces of `flatten`: OF is passed over, LENGTH, SIZE and START are kept, and the next operand with `is_name` ends the pair; any other word forgets it.

### A constant before its level 78 entry

`names_before_their_entries`, ID `check.data.level-78`: `K is used before it has been described (HRLHLHCLANU014F005): <what to do>`. A constant counts if its node is a `constantEntry` of the same program: those of the directive CONSTANT, inherited ones and GLOBAL ones of a program around it have none there. "Behind" compares `places`.

| Where the name is | How it is found | At |
| --- | --- | --- |
| VALUE, a condition-name, OCCURS, FD, SELECT, the Screen and Report Sections | each of `Program::references` with `Outcome::Resolved` to such a constant of this program whose entry is behind the name; not below `assignClause`, where such a name is refused today with HRLHLHPDF209 | the name |
| A picture, as `X(K)`, in any section | each `pictureClause` of the program (`all_below`, without the units in it): the names in the parentheses of its `pictureString`, as `with_constants` of `build.rs` takes them. Told if a constant of the name is described behind the clause and none before it, one of a directive included | the `pictureString`; other issues whose node is in this clause are taken away, as `refuse_in_data` does |
| The expression of another level 78, subscripts included | each operand of `flatten` with `is_name`, split into words without OF and IN: each constant of that name has its entry behind this one, or is this one itself | the entry of the constant with the expression |

**`UDT077`: a GLOBAL constant of a program around has the name too.** At the place of the use only that one is described, and a constant "can only be used after it has been described" (HRLHLHCLANU014F005); by the scope of names the own one is meant (HRLHLHCLANU909), but that page does not list constant-names ([search record](../docs/evidence/micro-focus.md#mf-constant-address-redefines-01)). The point is asked at each place of the table above, with one answer: refused by default; `unguaranteed` takes the outer one (DAT-670 to 675; the remedies: DAT-677, 678). Without an own entry behind the use the outer one is meant (DAT-676). PICTURE, OCCURS and the value of a level 78 have it by then, as they are read in the order of the source (`constant_around` and `constant_of_level_78_around` of `build.rs`, `after_layout`); for a name of `Program::references` the outcome is set to the outer constant, which all that follows reads. Place: `not supported: K is used before its level 78 entry, and a program around has a constant K too (HRLHLHCLANU014F005, HRLHLHCLANU909): put its level 78 entry before this one, or write its value here, or give the later one another name`.

What to do is by the place of the name; the first that holds:

| Place | Words |
| --- | --- |
| In the entry of K itself | `write a value which does not need K` |
| Below `environmentDivision` | `write its value here, as no level 78 entry can stand before the ENVIRONMENT DIVISION` (DAT-559, DAT-622) |
| Below `fileSection` | `write its value here, or put its level 78 entry in a WORKING-STORAGE SECTION before the FILE SECTION` (DAT-551, DAT-624; DAT-622, DAT-623) |
| Any other | `put its level 78 entry before this one, or write its value here` (DAT-553, DAT-554) |

"the length of P is not known", which the layout tells at the item, stays beside it: it is a consequence, and true.

### Order and helpers

- `named_item`, `Named::item`, `entries_in` and `flatten` are `pub(crate)` as far as needed.
- `DATA_REDEFINES` in `ids.rs` has the text `REDEFINES of what is not an earlier item at the same level, or has other storage behind it`. Beside it: `DATA_LEVEL_78 = "check.data.level-78"`, `a level 78 which is used before its entry, or measures an item which comes later or is not complete`; `DATA_CONSTANT_ITEM = "check.data.constant-item"`, `CONSTANT of an item which cannot have it, or an item with it which could be changed`. The table of `docs/using/json.md` has the same words, in three languages.
- **The four points** go into `crates/cobaltite-rules/unspecified/data.toml`, each with `class = "unknown"`, `scope = "MF"`, `searched` with the search record and its pages, and one value for `unguaranteed`. They are asked in `forbidden.rs` with `registry().decide(code, &p.settings.rules.unspecified).noted()`, `p` being the program with the statement or entry: a refusal gives a sure issue with `refusal.with(place)`, a value gives none. `docs/unspecified-behaviour.md` (three languages) and `docs/unspecified-inventory.tsv` get them.

| Code | Name | Value of `unguaranteed`: the program runs as without the rule |
| --- | --- | --- |
| `UDT073` | `unspecified.data.address-of-constant-mf` | `takes-the-address` |
| `UDT074` | `unspecified.data.redefines-past-linkage-record-mf` | `lies-on-its-object` |
| `UDT075` | `unspecified.data.constant-of-group-type-mf` | `can-be-changed` |
| `UDT077` | `unspecified.data.constant-of-program-around-mf` | `takes-the-outer-one` |

### Tests

- `data_cases` has the programs of the rows in all ways. DAT-576 is `unsettled` and DAT-506 a `defect`: both are executed. DAT-611, 612, 614 and 616 have the option `--unspecified` with their point.
- `crates/cobaltite-semantics/tests/forbidden.rs` holds what one row for each cause would only repeat, each line with the words of its message:
  - `statements_which_could_change_a_constant_guid_7f6b6b3b`: ACCEPT, ADD, COMPUTE, DIVIDE REMAINDER, INITIALIZE, INSPECT REPLACING, MOVE CORRESPONDING, PERFORM VARYING, READ INTO, RETURN INTO, SEARCH VARYING, STRING INTO and POINTER, UNSTRING INTO, TALLYING and COUNT, CRT STATUS, a screen item with USING at ACCEPT, CALL GIVING and RETURNING, each beside the same statement which only reads K;
  - `what_constant_cannot_be_on_guid_7f6b6b3b`: each line of the table for the item itself and for one below it, and each of COMP-1, COMP-2 and the ten pointer types; none for INDEX in the Linkage Section;
  - `items_which_are_constant_by_their_type_hrlhlhpdf40q`: B1 to B3 and C, with a type of a type, a copy in a type, a level 66, `V(1:n)` without an issue, and `V(2)` of a table with one;
  - `places_where_uses_does_not_tell`: a line for each place of that table which can be written in a program, with an issue where it is refused and none where it runs; `P(:K)` and `:N := :K` in PL/SQL and COMMAREA(K) among them, and `ENTRY … USING K` with K of the Linkage Section, which has no issue with these IDs;
  - `a_record_with_a_constant_by_its_type_bfc1742953038379`: READ, WRITE and REWRITE run, WRITE FROM and MOVE to the record are refused;
  - `entries_which_define_new_character_positions_hrlhlhpdf40k` and `groups_which_a_level_78_measures_hrlhlhpdf40r`: each entry which stands between or completes a group, and each which does not;
  - `beside_a_gap_nothing_is_sure`: a missing copybook in front of each of the rules: the issue is unsure, and no point is asked;
  - `the_words_for_a_constant_before_its_entry`: each of the four places;
  - `names_before_their_entries_hrlhlhclanu014f005`: THRU, FALSE and `ALL K`, `OCCURS 1 TO K DEPENDING ON`, the picture of a screen item, `78 K VALUE K + 1`, a constant named twice;
  - `other_dialects_are_as_before`: the programs of DAT-121, 511, 530 and 545 with IBM and GnuCOBOL have no issue with these three IDs. DAT-530 and 545 only where the dialect has level 78;
  - `a_value_in_a_redefinition_hrlhlhpdf40k_hrlhlhpdf40r`: the forms of the clause, the sections, what to do by the first item, one message for each VALUE, and the entries beside which are valid;
  - `a_value_in_a_group_with_value_hrlhlhpdf40r`: the same for a group with VALUE;
  - `a_value_in_an_external_record_hrlhlhpdf409`: the same for EXTERNAL, of items and of files;
  - `an_external_clause_out_of_its_place_hrlhlhpdf402`: each line of the table for EXTERNAL, and the valid entries beside it;
  - `records_of_the_precompilers_have_their_values`: the copybooks which Cobaltite has have no issue. The SQLCA which OpenESQL makes without one is no item of the program.
- `points_of_constants_and_redefines_udt073` in `data_cases.rs`: `check --json` names the code of each point at the default, and each way tells it once; at `unguaranteed` each way warns once.
- `forbidden_forms_are_told_once_guid_7f6b6b3b` there: run, compile, java, `check` and `lint` tell the words once.
- `guide_on_data_descriptions` in `data_cases.rs` runs the examples of the guide and each remedy as it is written there, in run, compiled and Java, and tries the setting of the page.

### Programs which change

Each ran without a word and is refused now. For the four points `--unspecified <code>=unguaranteed` keeps the old way, with a warning; for the others nothing does. The guide page [data-descriptions.md](../docs/using/data-descriptions.md) has this table with the messages, and three examples to copy.

| The program has | It gave | What to do | Row of the remedy |
| --- | --- | --- | --- |
| A statement which gives a CONSTANT item a value, or CALL … RETURNING it | The item was changed | Leave CONSTANT out, or change a copy | DAT-560, DAT-569, DAT-618 |
| A statement which changes an item whose elementary TYPEDEF has CONSTANT, a group with such an item in it, or a redefinition of it | The item was changed | Leave CONSTANT out of the type, or change the items beside it | DAT-606, DAT-607 |
| `PROCEDURE DIVISION USING` or `ENTRY … USING` a CONSTANT item of the Working-Storage Section, or a record of a file whose type has CONSTANT | The item got the value of the argument | Describe the parameter in the Linkage Section | DAT-577 |
| A change of an item whose group TYPEDEF has CONSTANT (`UDT075`) | The item was changed | Leave CONSTANT out of the type, or set the point | DAT-617, DAT-616 |
| `SET ADDRESS OF` a CONSTANT item, EXEC CICS with `SET(ADDRESS OF …)` or another option which sets its address, or `CBL_ALLOC_MEM` with ADDRESS OF it (`UDT073`) | The item got the address | Leave CONSTANT out of the item, or set the point | DAT-613, DAT-611, DAT-612 |
| REDEFINES at level 01 or 77 of the Linkage Section with another record between (`UDT074`) | The redefinition lay on its object | Put it right behind the object, or set the point | DAT-615, DAT-614 |
| SET ADDRESS OF an item TO ADDRESS OF a CONSTANT | The item had the storage of the constant | Take the address of a copy | DAT-572, DAT-606 |
| CONSTANT where the page does not allow it | An item as without the clause | Leave the clause out, or give the VALUE | DAT-498, DAT-500, DAT-504, DAT-603, DAT-619 to 621 |
| INITIALIZE of a group with an item whose TYPEDEF has CONSTANT | The constant was changed | Nothing: it keeps its value | DAT-637, DAT-638, DAT-910 to 919 |
| A constant before its entry, with a GLOBAL one of the program around (`UDT077`) | The outer one in PICTURE and OCCURS, the own one in VALUE and a condition-name | Put the entry before, or give one of the two another name, or set the point | DAT-677, DAT-678, DAT-675 |
| REDEFINES of an item with CONSTANT | The redefinition lay on it | Leave out one of the two clauses | DAT-528 |
| REDEFINES with other storage between, at any level (records of the Linkage Section: above) | The redefinition lay on its object | Put it right behind the object | DAT-510, DAT-512 |
| VALUE at an item with REDEFINES, or at one in it | The first value of the redefined item was overwritten; in the Linkage Section only INITIALIZE TO VALUE used it | A statement, once in a program which is called again; or VALUE at the item with the same bytes; or none, where the storage has a value | DAT-815, DAT-832, DAT-863, DAT-865, DAT-867, DAT-874, DAT-875 |
| VALUE at a group and at an item in it | The value of the item, over that of the group | Give each item its VALUE, and the groups none; or leave that of the item out | DAT-835, DAT-836, DAT-873 |
| VALUE in an EXTERNAL record or in a record of an EXTERNAL file | The item started with spaces; only INITIALIZE TO VALUE used it | Give the value with a statement in the program which runs first | DAT-844 |
| EXTERNAL below level 01, in the Linkage Section, or beside REDEFINES | None: other programs did not see the item | Describe the item at level 01 of Working-Storage, give the clause to the redefined item or to the FD, or leave it out | DAT-855, DAT-856, DAT-857 |
| EXTERNAL at level 77, or beside THREAD-LOCAL | The item was external | Level 01; one of the two clauses | DAT-855 |
| Level 78 with LENGTH OF a group which no item follows yet | The length of the whole group, also of the items behind the constant | Put the level 78 behind the next item | DAT-531, DAT-533 |
| Level 78 with LENGTH, SIZE or START OF a later item | The value of that item | Put the level 78 behind it | DAT-534 |
| A constant before its level 78 entry in VALUE, a condition-name, a file description, SELECT, a screen or the subscript of another level 78 | Its value | Put the level 78 before it, or write the value; in the Environment Division only the value | DAT-553, DAT-554, DAT-622, DAT-623 |

A constant before its entry in PICTURE or OCCURS was refused before, without the cause, unless a program around has one of the name. As an operand of another level 78 it was refused only where that one was used; now it is always refused, with the cause.

Programs of the tests which had such forms by accident have the entry in its valid place:

| Test | Change |
| --- | --- |
| `crates/cobaltite-interp/tests/micro_focus.rs`: `constant_expressions`, `length_of_an_item_in_a_picture_hrlhlhpdf40r` | `01 G9 PIC X.` behind each group which a level 78 measures |
| `crates/cobaltite-java/tests/micro_focus.rs`: `constants_of_level_78`, `length_of_an_item_in_a_picture_hrlhlhpdf40r` | the same |
| `crates/cobaltite-interp/tests/micro_focus_p64.rs`, the constant `L` with `LENGTH OF G` | the same |
| `apps/cobaltite-cli/tests/arithmetic_cases.txt`, NUM-015 | `01 x redefines a` right behind `a` |
| `apps/cobaltite-cli/tests/directive_cases.txt`, mdv-215 | `01 red redefines a` right behind `a` |
| `crates/cobaltite-semantics/tests/uses.rs`: `operands_which_share_storage_hrlhlhdpf60ru031` | `XJ` right behind `XR`; it asks only for another ID and is not red |

### Not here

- What a CONSTANT is after a place of the table above which runs has changed it, such as a CALL BY REFERENCE: no page tells it. It is changed.
- Not yet: CONSTANT with `REENTRANT"2"` (DAT-506), which the page forbids. The settings do not keep the value of the directive; the result is the same with and without it.

## Clauses of a group on the screen of Micro Focus

"A clause that appears in the description of a group screen item applies to all the elementary subordinate items in that group in whose descriptions it would be allowed", and of the same clause given twice "the lowest level" counts (HRLHLHPDF501). The lowering does it, in `crates/cobaltite-ir/src/screens.rs`: `describe_screens` goes through the entries and keeps for each group around an entry what it hands down (`Handed`), its own clauses over those from outside. An entry of a lower or the same level number ends a group. `run` and compiled programs get the same pieces; Java refuses every screen. `check`, `lint` and `analyze` have no rule of their own: `check --for` asks the lowering, and the graph does not depend on these clauses.

| Clause at a group | What an item gets |
| --- | --- |
| BLANK WHEN ZERO | It counts if `Program::takes_blank_when_zero_of_group` allows it: the picture is `Numeric` without S or `NumericEdited` (HRLHLHPDF506), and has no `*` where NOBWZSTAR holds at the clause (HRCDRHCDIR1L). This function of `number_clauses.rs` is the only owner of the question |
| JUSTIFIED | It counts for the categories `Alphabetic` and `Alphanumeric`: "the normal rules for MOVE" (HRLHLHPDF50G) have it neither for numeric nor for edited items (HRLHLHPDF40B). `kind_by_picture` leaves it out there |
| AUTO, FULL, REQUIRED, SECURE, PROMPT, ZERO-FILL, colours, HIGHLIGHT or LOWLIGHT, BLINK, REVERSE-VIDEO, UNDERLINE, CONTROL | The clause itself, in `Handed::options`, before those of the item, so that the item's own wins. Those for input do nothing at an output or literal field. PROMPT at an item takes that of a group around it away, so that one without a character has none |
| BLANK SCREEN | Not handed down, [below](#when-blank-screen-clears) |
| BELL, ERASE, BLANK LINE | `USC051`, `only_for_items`: refused, or with `unguaranteed` once, when the group itself is displayed |
| SIGN | `USC052`, the same function: refused, or with `unguaranteed` left out |
| LINE, COLUMN | The place of the group's entry, from which the next entry counts |
| USAGE DISPLAY | Nothing. Any other USAGE, SIZE, OCCURS, GLOBAL, GRID, LEFTLINE and OVERLINE are refused at a group as at an item |

- **BELL, ERASE, BLANK LINE and SIGN have two readings.** Their pages allow them "only with elementary items", so at a group they are an error; or "a clause that appears in the description of a group screen item applies to all the elementary subordinate items in that group in whose descriptions it would be allowed", and in those of elementary items they are allowed, so they count for each of them. Neither page names the other. No example has one at a group ([evidence](../docs/evidence/micro-focus.md#mf-screen-group-clauses)).
- **The rows**: DAT-690 to 727 and DAT-740 to 749. Each option handed down is compared with the same one at the item (DAT-722), for the pieces of the lowering, which `run` and compiled programs share; DAT-712, DAT-718 to 720 and DAT-740 to 749 run in both, DAT-747 with colours.
- **A zero in the field with the cursor is shown**: BLANK WHEN ZERO "has no effect when the cursor is in the field" (HRLHLHPDF506). `FieldOptions::shows_zero`, which `typed_screen` sets, has `Field` of `crates/cobaltite-runtime/src/screen.rs` edit without the clause; `left` and `changed` give the spaces when the cursor is elsewhere and for the item. An item of the data with the clause (ACCEPT at a place) keeps its spaces: the page is that of the Screen Section.
- **SIZE at a group has no point**: its page has the same words (HRLHLHPDF50S), but every entry with SIZE is refused as not yet done, so no reading runs and no level could accept one.
- **Only for a source of Micro Focus** (`Lowerer::is_by_pages`, `Rules::source_is_of_micro_focus`). With `--dialect ACU --rules MF`, and so for RM and GC, the options are handed down, JUSTIFIED and SIGN of a group are left out, BELL, ERASE and BLANK LINE act once, BLANK SCREEN clears when its turn comes, and BLANK WHEN ZERO of a group with a number is refused as not yet done (DAT-707, DAT-727; RM and GC: `groups_with_the_rules_of_micro_focus_for_another_dialect_hrlhlhpdf501`).
- **One remedy for each refusal**: the first elementary item with its LINE and COLUMN for BELL, ERASE and BLANK LINE, as the first item can be a group and an entry of its own begins at another place; SIGN with SEPARATE for SIGN, as SIGN without it is not done at an item. DAT-706 runs them.
- **GnuCOBOL** goes through `describe_entry` too; nothing of the above but the options is done for it.

### When BLANK SCREEN clears

DISPLAY of a screen item clears the screen once, before anything of it is shown ("no matter where it appears", HRLHLHPDF505), **if BLANK SCREEN takes effect for at least one elementary entry which is shown**, whether the statement names the whole, a group or one item. For an elementary entry:

1. The BLANK clause is its own, else that of the nearest group with one, as a clause of a group applies to the elementary items in it and "the lowest level" counts (HRLHLHPDF501). BLANK LINE and BLANK SCREEN are two forms of one clause in the diagram, so BLANK LINE at the item takes away BLANK SCREEN of the group.
2. Its CONTROL is its own, else that of a group around it; there is never a second one, as CONTROL "must not be nested" (HRLHLHPDF509) and is refused. Its words "override any statically defined attributes" (HRLHLHPDF509), so what takes effect is by this table, in which "none" is no BLANK clause at the item or at a group around it:

   | Word in the item of CONTROL | Own BLANK SCREEN | Own BLANK LINE | BLANK SCREEN of a group | none |
   | --- | --- | --- | --- | --- |
   | no such word, as with spaces | SCREEN | LINE | SCREEN | nothing |
   | BLANK SCREEN | SCREEN | SCREEN | SCREEN | SCREEN |
   | BLANK LINE | LINE | LINE | LINE | LINE |
   | NO BLANK SCREEN | nothing | LINE | nothing | nothing |
   | NO BLANK LINE | SCREEN | nothing | SCREEN | nothing |

   - A word without NO replaces the clause, as the two are forms of one. A word with NO takes away only the form which it names; the page does not say more of NO than its place in the diagram, so this is the plain reading of the two words.
   - Several words count one after another. BLANK or NO BLANK without LINE or SCREEN, which the diagram has, ends the run as not supported.
   - BLANK LINE of a group is not in the table: it is `USC051`, and with `unguaranteed` it acts once for the group.
   - HIGHLIGHT and LOWLIGHT, UPPER and LOWER, ERASE EOS and ERASE EOL are pairs of the same kind, and one function, `change` of `crates/cobaltite-description/src/screens.rs`, does all four: the word gives its form, NO takes away only the form it names (DAT-800 to 804). CONTROL is at the item or at a group around it (step 2), and what its words change is the clause which counts for the item.
   - The words of CONTROL are read in this way for every source with the screens of Micro Focus, also of ACU, RM and GC with its rules.

So one item with NO BLANK SCREEN does not keep the screen when another one shown has BLANK SCREEN, which clears all of it; if no item is left with it, nothing is cleared. This follows from the pages, which give the clause to the items and not to the group (DAT-710 to 712, DAT-740 to 746, DAT-748, DAT-749).

- `Piece::clearing` has it (`crates/cobaltite-runtime/src/screen/program.rs`): `clearing_of` of the lowering names for each elementary entry the pieces with its clause and its CONTROL, and `clear_first` of `crates/cobaltite-description/src/screens.rs` reads the words. A group shown has `ByItems`, and one around what is shown has a piece of its own, `Around`, for its colours. GnuCOBOL and the other dialects keep `InTurn`.
- The colours are those of the entry which has the clause, else of the one which has the CONTROL. Of several the last one counts: they hold "until either another screen item with this combination of options is displayed (whether in the same DISPLAY statement or another)" (HRLHLHPDF503, HRLHLHPDF50B).
- After the window syntax it ends the run with `USC038`, as any clearing of a part of the screen (DAT-713).

## AS with a TYPEDEF in SET

`SET P2 TO P1 AS T`, `SET P2 TO ADDRESS OF G AS T` and `SET P2 AS T TO …` are the coercion of a typed pointer (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0): it tells the type and changes nothing else. `AS` with a class is an object view of managed COBOL (HRLHLHCLANU045F010).

- The grammar cannot tell them apart. It reads both as `objectView`, in the innermost identifier: that of `ADDRESS OF G AS T` is in G.
- `pointer_coercion.rs` of `cobaltite-semantics` settles it, once, behind `table_elements`: in SET, a view with only a name which is a TYPEDEF becomes `pointerCoercion`, beside the operand. A typedef is looked for in the program and those around it, then in all before it in the source, where a class of the REPOSITORY of that name is nearer. All readers (the check of the types, SET, EXEC CICS ADDRESS EIB, the graph) know only `pointerCoercion`.
- A name which is neither is refused for Micro Focus, with `there is no TYPEDEF … in this program for AS` (DAT-934, DAT-956).
- Other statements than SET and MOVE refuse `AS` with a typedef.

The rows: DAT-929 to DAT-936. [MOVE](#pointers-in-set-and-move) has the same.

## Pointers in SET and MOVE

`MOVE P TO Q` of Micro Focus does what `SET Q TO P` does, with the same operation, `Point`. Cases: DAT-929 to DAT-936 (`AS` in SET), DAT-940 to DAT-978, GRF-170 to GRF-173.

### Pages

- **MOVE**: "If the sending or receiving item is a pointer data item or an ADDRESS OF operand, then the other operands of the MOVE statement must also be pointer data items or ADDRESS OF operands or, in the case of the sending item, NULL"; for a program-pointer "all other operands of the MOVE statement must be of the same type or, in the case of the sending item, NULL" (HRLHLHPDFA02 (ED 2.1 en)).
- **The version**: Visual COBOL and Enterprise Developer from 2.1 on. The Japanese pages of 2.1 to 4.0 say that a pointer cannot be an operand, against the English page of the same version, which has the longer sentence; from 5.0 on both agree. The English pages of 11.0 and 12.0 have no sentence on data pointers and keep the one on program-pointers; the Japanese page of 11.0 has both, and the USAGE pages of both versions still say "set or moved". Server Express and Net Express (`lrpdfa`, `lhpdfa02`) do not allow a pointer in MOVE.
- **Types**: "If a typed pointer is set or moved to another typed pointer, the types must match"; "Pointer coercion can be specified after the pointer or ADDRESS OF identifier to ensure the types match"; a type of PIC X fits any PIC X(n) (USAGE, orn0QZ4XgkL2ETAB_kfGIw of Visual COBOL 10.0). So `AS` stands behind the sender and behind each receiver, in SET and in MOVE, from level 23 on.
- **Order**: the receivers get the address in the order in which they stand; a subscript of a receiver "is evaluated immediately before the data is moved to the respective data item", that of the sender once, before the first (HRLHLHPDFA02 (ED 2.1 en)). SET works so already: `SET ADDRESS OF L PT(LI) TO P` takes LI from the new storage of L.

### One tree for both statements

The grammar has `ADDRESS OF X` as `addressOf` in SET and as `identifier` with `dataAddressIdentifier` in MOVE. All readers of an address know `addressOf`. So the step of `pointer_coercion.rs` which settles `AS`, before anything reads the tree, settles this too, for Micro Focus and for MOVE without CORRESPONDING:

1. An operand of MOVE, the child of `sending` or a receiver, which is an `identifier` with `dataAddressIdentifier`, becomes the node `addressOf` with the children of that. A receiver is then a child of `moveStatement`, as it is one of `setStatement`; the sender is in `sending`, as the value of SET is in `to`.
2. A view with only the name of a TYPEDEF becomes `pointerCoercion` behind its operand, as in SET; that of the sender stands behind `sending`, not in it. The condition of the level stays: `colons` is `NamesAndPointers`. Step 1 has no level.

`uses.rs` (`addressOf` is `Any`: "set or used"), the check of missing arguments, `given.rs:254`, `registers_of`, `pointer_target` and `is_no_program_address` then answer for MOVE as for SET without a change. GnuCOBOL keeps its tree, as it has no `MOVE … TO ADDRESS OF`.

Two functions of `pointer_coercion.rs` tell what a statement does with addresses. Every place which knew only `setStatement` asks one of them:

- `address_moves(statement) -> Vec<AddressMove>`: for SET each group of receivers with its `TO`, `UP` or `DOWN`, for MOVE the one sender with all receivers, for other statements nothing. `AddressMove` has `receivers: Vec<End>` and `from: From`, which is `Value(End)` or `Moved` (`UP`, `DOWN`); `End` has the node and its `pointerCoercion`. It looks at the tree alone: whether an operand is a pointer the caller finds out.
- `gets_address(address_of) -> bool`: whether this `addressOf` is a receiver, a direct child of `setStatement` or of `moveStatement`.

| Place | Today | Asks |
| --- | --- | --- |
| `semantics/src/resolve.rs:658` `typed_pointers_set` | SET alone; called at `:311` | `address_moves`, called for `moveStatement` too; the comparison below |
| `graph/src/address.rs:303` `sets` | SET alone: with MOVE the definition through the record of the Linkage Section is missing, or its statement is `unknown: address` | `address_moves`; the kinds of `Source` stay |
| `ir/src/cics.rs:1206`, the uses of a pointer to the EIB which are allowed | SET alone | `address_moves` with one record or more as receivers, all `addressOf` |
| `semantics/src/given.rs:540` `gets_address` | SET, GIVING and RETURNING | the arm `"setStatement"` also has `"moveStatement"`, the arm of the values also `"sending"` |
| `ir/src/one_storage.rs:173` `how` | SET, GIVING | `gets_address` for `How::Set`: so UCA078 and `STICKY-LINKAGE` are asked before the storage is laid out |
| `semantics/src/forbidden.rs:859` `side_of_set` | SET | `gets_address` for the receiver, `sending` beside `to` for the sender: COBCH1966 and UDT073 |
| `ir/src/pointers.rs:513` `move_address` | GnuCOBOL alone | below |

The readers of all children of a `moveStatement` get `pointerCoercion` and `addressOf` among them: `move_statement` of `ir/src/statements.rs` leaves out the first; `floating_stores.rs:95` asks for the place of each receiver and takes none if one has no place; `types.rs:777` takes the children `identifier` alone, and an `ADDRESS OF` has no kind to compare. After step 1 `sending` can have `addressOf` instead of `identifier`: `gift` of `semantics/src/calls.rs:2194` takes either and answers for an address as today; `texts.rs:331` does not get there, as a pointer is no text; `ADDRESS OF L` as a receiver gives L no value, so neither finds it among the receivers (DAT-941, 959, 972).

### The types

`types_match(statement, value, receivers)` of `resolve.rs` is the one comparison, for each `AddressMove` whose `from` is a value. It works on `End`s.

1. **At level 23 and above**, or without a version, the name behind `AS` of the value and of each receiver, where the operand is a pointer or `ADDRESS OF`: is it a typedef? The question is `is_typedef` of `pointer_coercion.rs`, which knows the programs around and before. If not: `check.dereference.no-typedef` (`ids::DEREFERENCE_NO_TYPEDEF`) at the name, `<statement>: there is no TYPEDEF KIND3 in this program for AS`. It is asked first and for each operand, whether the types match or not, and an operand with such a name is not compared any more. That a type is not found by `type_of_operand` does not mean that the name is unknown: that one looks in its own program alone (DAT-957).
2. **Below level 23**, in MOVE alone and whatever the name is: `<statement>: AS in a MOVE came with typed pointers in Visual COBOL and Enterprise Developer 10.0, level 23 (USAGE, orn0QZ4XgkL2ETAB_kfGIw)`.
3. **The types** of the value and of each receiver, by `type_of_operand`; one which has none, an untyped pointer, NULL or a type of another program, is not compared. The words are those of today, with the statement as it is written: `move p1 to p2: P2 is a pointer to KIND2, and P1 is of TYPE1: the types must match, which AS can make them (USAGE, …)`. `ADDRESS OF G` as the value, and `ADDRESS OF L` as a receiver, have the type of the item.

**SET changes only where the page speaks**: step 1, which is for Micro Focus from level 23 on. There two kinds of SET which ran stop: that with a name behind `AS` of a receiver pointer which is no typedef (DAT-956), and that with a type behind it which does not match, or with such a receiver before one with `AS` (DAT-976), as no receiver up to the last one with `AS` was compared; behind the value and behind `ADDRESS OF` both were refused already. Below level 23, and with IBM and GnuCOBOL, SET with `AS` does what it did, whatever the name is: behind a receiver pointer it runs, elsewhere it is refused where no coercion was made of it (DAT-973 to DAT-975). So for them the comparison of SET keeps the branch of today for a view which is left, with its words, also where the types of two pointers do not match, and compares only the receivers behind the last one with `AS`. GnuCOBOL has the coercion too (`colons`), so the condition of step 1 is Micro Focus and `colons`, not `colons` alone. `SET Q TO O AS KC` with a class of CLASS-CONTROL and an earlier typedef of that name goes on: `is_class` is not changed.

### What `check` tells of the kinds

- `[move]` of `rules/MF.toml`: `pointer = { index = false, pointer = true }`. So PRT001 disappears for a pointer to a pointer, for Micro Focus alone.
- `moved` of `types.rs`, which SET does not use: for Micro Focus, if exactly one side is a pointer and the other is no index, the answer is that of `Some(false)`, "… so it cannot be moved to …", for an item, a number and ZERO. The table keeps no answer for these pairs, as `SET` asks it too.
- A MOVE from a pointer to one which shares storage with it is the point `URR061`, as `SET` is ([shared-storage.md](shared-storage.md)): `pairs` of `shared.rs` takes `Point` of both statements by `sets`, so run, compiled programs and Java stop before the receiver changes, with `MOVE with PO and PX, which share storage`, and `overlaps.rs` tells it in `check` (DAT-977). `MOVE P TO P` and `ADDRESS OF` as the sender are no pair. With `URR061=unguaranteed` it goes on (DAT-978).
- MOVE of a group with pointers in it is a move of characters and stays (DAT-961). MOVE CORRESPONDING is not changed.

### The lowering

`move_address(from, to, s)` gives `None` where no address is moved. In this order:

1. Micro Focus, `from` is no address, and a receiver is `addressOf`: `<sender> is not an address, so it cannot be moved to ADDRESS OF L (HRLHLHPDFA02)`, at the receiver. Where a receiver is a pointer item the way of today refuses it.
2. `from` is no address: `None`.
3. Micro Focus without `pointers-in-move`: `not supported: a pointer in a MOVE at level 12 of Micro Focus, as it came with Visual COBOL and Enterprise Developer 2.1: the Language Reference of Net Express and Server Express does not allow it (lrpdfa, lhpdfa02); use SET`. `check` tells the same: the text comes from one function, `pointer_in_move_refused` of the rules, which `types_match` reports as `check.moves.kinds` at the statement; the lowering tells it only if that is not told already.
4. Neither Micro Focus nor GnuCOBOL: "a pointer cannot be in a MOVE, only in SET", as today.
5. Micro Focus: a receiver `addressOf` gives the registers of `registers_of`, all records which move along, as in `set_pointers`; another one is asked with `pointer_target`, and what is none is refused with the words of today, `N is not a pointer, so no address can be moved to it`.
6. A program-pointer: sender and receiver have the same USAGE, or the sender is NULL; else `<receiver> is <usage>, and <sender> <usage>: both need the same type in a MOVE (HRLHLHPDFA02)`. A program-pointer to a data pointer and the other way is refused by `point`.
7. `point`, as for SET.

- **`pointers-in-move`** is a rule of the dialect (`of_dialect.rs`, `dialects/MF.toml`): `not-allowed`, and `as-set` from level 16 on and without a version. `common.toml` has `by-run-rules`: there `run.pointers` tells whether MOVE takes a pointer. It is what the code asks in place of the name of the dialect.
- **Run, compiled programs and Java** have no change: `Point` with several receivers, `ADDRESS OF` and NULL runs there for SET of Micro Focus and for MOVE of GnuCOBOL. In Java the statement goes through `move_statement`, which has the arm for `Point`.
- **`WRITE`, `REWRITE` and `RELEASE FROM`** go through `move_one`. A record which is a pointer cannot be written, and a pointer cannot be moved to a record of another kind, so both stay refused (DAT-963). **`READ INTO`** and `RETURN INTO` from a record which is a pointer run in run and compiled programs; Java does not take the `READ INTO`, not yet (DAT-964). The types are not compared there.
- **`MOVE O AS C TO …`** with a class stays an object view, which is not executed. `MOVE` of an object reference is refused with "which is set with SET, not moved": the page allows it, not yet.
- `AS` in IF, CALL and PERFORM stays refused: no page names it there. `MOVE ADDRESS OF PROGRAM … TO` is not understood by the grammar, not yet: write SET.

### What changes for existing programs

| Program | Before | Now |
| --- | --- | --- |
| Micro Focus: MOVE with a pointer, NULL or ADDRESS OF | refused | runs |
| Micro Focus: MOVE of a pointer to another type, or to an item which is no pointer | `run` refused it, `check` had the remark PRT001 or nothing | both refuse it with the reason |
| Micro Focus from level 23: `SET P AS NAME TO Q`, where NAME is no typedef | it ran without a word | refused: `there is no TYPEDEF NAME in this program for AS`; describe the TYPEDEF, or leave out AS |
| Micro Focus from level 23: the same where NAME is not the type of Q, or a receiver before P has another type | it ran without a word | refused: the types must match |

## Refusals

| What | Where |
| --- | --- |
| BLANK WHEN ZERO of a group, of a picture which is no number or has S, and of a USAGE which is not DISPLAY, in items, reports and screens, in every dialect; but not of a screen group of Micro Focus; of a screen item of GnuCOBOL which shows a number without PICTURE: not yet | `crates/cobaltite-semantics/src/number_clauses.rs`: [the rule](#blank-when-zero), `check.data.blank-when-zero`; the last one in `crates/cobaltite-ir/src/screens/gnucobol.rs`; `UDT072` for S with ISO:1985 |
| S in a picture with other symbols than 9, V and P | the same file, order 0, `check.data.picture` |
| Any sure issue of a data description or of a type | `lower_as` of `crates/cobaltite-ir/src/lower.rs`: the lowering ends [before a first value is computed](#where-the-lowering-stops) |
| CONSTANT, REDEFINES, VALUE, EXTERNAL and names of level 78 which the pages forbid | `forbidden.rs`, for the whole program: [the section above](#constants-redefines-and-names-of-level-78-which-the-pages-forbid) has the conditions and words |
| `SET ADDRESS OF` a CONSTANT item, and EXEC CICS which sets its address; REDEFINES at level 01 or 77 of the Linkage Section with a record between; a change of an item whose group type has CONSTANT | `forbidden.rs`, the points `UDT073`, `UDT074` and `UDT075` |
| A constant before its entry, where a program around has a GLOBAL one of the name | `forbidden.rs`, the point `UDT077` |
| USAGE NATIONAL and literals `N""` and `NX""` with Micro Focus | `crates/cobaltite-ir/src/national.rs`: the manuals do not tell how the items are shown and compared |
| START and NEXT of level 78 outside of the Linkage Section and EXTERNAL records | where the constant is used: no page tells how far apart the records are. NEXT less START OF an item before it in the same record, or in one which it redefines, does not depend on that and has a value |
| A group with a table DEPENDING ON within another table, as a whole, with NOODOSLIDE | where a statement uses the group: it needs ODOSLIDE (GUID-C0AA0079) |
| A space between a last `,` or `.` of a picture and the period of the entry, where the picture is valid with it, ISO from 2002 on and Hitachi: `UDT076` | `build.rs`, [above](#a-space-before-the-period) |
| A letter which is no symbol, as in `PIC 99,VALUE 5` | `picture.rs`, told at the picture: `unsupported symbol L in picture 99,VALUE`. The three ways refuse the program where the item is used |
| Offsets behind COMP-1, COMP-2 or a pointer with SYNCHRONIZED and IBMCOMP | where the item is used: the pages tell that bytes can be added, not how many (HRLHLHCLANU941, HRLHLHCLANU944) |

## Known limits

- A comma at an end of pseudo-text is dropped by `REPLACE` and `COPY … REPLACING`: `==:P:== BY ==99,==` with `PIC :P:.` gives the picture `99`, where cobc 3.2 has `99,`. Not yet: it is the reading of pseudo-text, not that of the picture (DAT-654, 655).
- U+3000 as a space with Micro Focus and `DBSPACE`, and with IBM, has no page ([above](#blanks-and-semicolons)).
- `Picture::parse` takes `99CR,`, `99CR.`, `99-,`, `99-.` and `99P,`, which the pages forbid, where the period of the entry or another separator follows at once: such an item has the symbol. `string_of` leaves it so.
- Not told: a picture with an insertion comma or period at its end which is not the last clause of its entry, where the page asks for that (ISO 1985, ILE, ACUCOBOL-GT, Fujitsu), and one at a level of Micro Focus without ANS85. The program runs, as the picture has one meaning.
- HRLHLHPDF40R, later than HRLHLHPDF40G, allows a VALUE on an external floating-point item: a text literal of its external form is taken and stored as its bytes; other forms are refused "not yet" ([mf-external-floating.md](mf-external-floating.md)).
- A CONSTANT which is changed through a pointer (`SET P TO ADDRESS OF K`, DAT-576), or in one of [the places which run](#places-where-uses-does-not-tell-what-happens), is changed without a word: no page names the pointer, and the other places do not tell whether the item is changed.
- `PROCEDURE DIVISION RETURNING K` with a CONSTANT K of the Linkage Section runs: no page tells that the header gives K a value, and no statement can.
- The record of a file with an item whose type has CONSTANT is filled by READ without a word (DAT-634), and changed through another record of the file (DAT-527).
- An item with the name CONSTANT: the word is reserved from level 21 on by the tables of 10.0 to 12.0 (fac1742952204520, LANGLEVEL21), so a statement which names it is refused, with the reason (DAT-925). Below level 21 and with `REMOVE"CONSTANT"` it runs (DAT-926, 927). The source dialect decides whether the word is reserved (`source_is_of_micro_focus`), not the release of `--rules`: `--dialect MF` with rules of an older release tells the message (DAT-928), while `--dialect MF:VC-2.3` runs.
- A CONSTANT by its type which is changed through a part, `V(1:n)`, through a redefinition which is in a table, or through the address of a group with it, is changed without a word.
- Not yet: UTF-8 items, DYNAMIC LENGTH, pointers to events, monitors, mutexes and semaphores. They are refused. External floating-point items are on their own page: [mf-external-floating.md](mf-external-floating.md).

- `*` with BLANK WHEN ZERO is refused only for Micro Focus with NOBWZSTAR. IBM (SC27-8713-03, p. 195), RM/COBOL (p. 117), ILE (p. 164) and ACUCOBOL-GT forbid it as they forbid S, and cobc 3.2 refuses it; here the program runs, and the item is blank when it is zero.
- Not yet: the compile option S of RM/COBOL, with which S beside BLANK WHEN ZERO is a trailing `+` (RM/COBOL Language Reference 12, p. 117). It is refused.
- Not yet: BLANK WHEN ZERO of a screen item of GnuCOBOL which shows a number by FROM or USING and has no PICTURE. It is refused.
- CONTROL with the word JUSTIFY does nothing, at an item too, though HRLHLHPDF509 lists it.
- Not yet: SIZE and OCCURS in the Screen Section, at a group too, and every screen in Java.
- GnuCOBOL: cobc 3.2 refuses JUSTIFIED at a group of the screen and hands SIGN down to the items (`design/probes/screen-group/cobc-3.2.txt`); here both are left out at a group (DAT-728, DAT-729).
- An older level of the dialect takes what later editions added to level 78, to USAGE and with CONSTANT; the rows with `MF:VC-2.1` say which.
- The rows of state `defect` in the table: valid entries which are refused, and entries which the pages forbid and which are executed.
- PROPERTY, CUSTOM-ATTRIBUTE, VOLATILE, the class forms of USAGE and the entries of classes are on the list of open forms.
