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
   - HIGHLIGHT and LOWLIGHT, UPPER and LOWER, ERASE EOS and ERASE EOL are pairs of the same kind, and one function, `change` of `crates/cobaltite-description/src/screens.rs`, does all four: the word gives its form, NO takes away only the form it names (DAT-800 to 804). They count at the item alone.
   - The words of CONTROL are read in this way for every source with the screens of Micro Focus, also of ACU, RM and GC with its rules.

So one item with NO BLANK SCREEN does not keep the screen when another one shown has BLANK SCREEN, which clears all of it; if no item is left with it, nothing is cleared. This follows from the pages, which give the clause to the items and not to the group (DAT-710 to 712, DAT-740 to 746, DAT-748, DAT-749).

- `Piece::clearing` has it (`crates/cobaltite-runtime/src/screen/program.rs`): `clearing_of` of the lowering names for each elementary entry the pieces with its clause and its CONTROL, and `clear_first` of `crates/cobaltite-description/src/screens.rs` reads the words. A group shown has `ByItems`, and one around what is shown has a piece of its own, `Around`, for its colours. GnuCOBOL and the other dialects keep `InTurn`.
- The colours are those of the entry which has the clause, else of the one which has the CONTROL. Of several the last one counts: they hold "until either another screen item with this combination of options is displayed (whether in the same DISPLAY statement or another)" (HRLHLHPDF503, HRLHLHPDF50B).
- After the window syntax it ends the run with `USC038`, as any clearing of a part of the screen (DAT-713).

## Refusals

| What | Where |
| --- | --- |
| BLANK WHEN ZERO of a group, of a picture which is no number or has S, and of a USAGE which is not DISPLAY, in items, reports and screens, in every dialect; but not of a screen group of Micro Focus; of a screen item of GnuCOBOL which shows a number without PICTURE: not yet | `crates/cobaltite-semantics/src/number_clauses.rs`: [the rule](#blank-when-zero), `check.data.blank-when-zero`; the last one in `crates/cobaltite-ir/src/screens/gnucobol.rs`; `UDT072` for S with ISO:1985 |
| S in a picture with other symbols than 9, V and P | the same file, order 0, `check.data.picture` |
| Any sure issue of a data description or of a type | `lower_as` of `crates/cobaltite-ir/src/lower.rs`: the lowering ends [before a first value is computed](#where-the-lowering-stops) |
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
- Unsettled, as the pages do not agree or do not say it: whether an external floating-point item can have a VALUE (HRLHLHPDF40R) or not (HRLHLHPDF40G). It is refused.
- Not yet: UTF-8 items, DYNAMIC LENGTH, ANY LENGTH, external floating-point items, pointers to events, monitors, mutexes and semaphores. They are refused.
- `*` with BLANK WHEN ZERO is refused only for Micro Focus with NOBWZSTAR. IBM (SC27-8713-03, p. 195), RM/COBOL (p. 117), ILE (p. 164) and ACUCOBOL-GT forbid it as they forbid S, and cobc 3.2 refuses it; here the program runs, and the item is blank when it is zero.
- Not yet: the compile option S of RM/COBOL, with which S beside BLANK WHEN ZERO is a trailing `+` (RM/COBOL Language Reference 12, p. 117). It is refused.
- Not yet: BLANK WHEN ZERO of a screen item of GnuCOBOL which shows a number by FROM or USING and has no PICTURE. It is refused.
- CONTROL with the word JUSTIFY does nothing, at an item too, though HRLHLHPDF509 lists it.
- Not yet: SIZE and OCCURS in the Screen Section, at a group too, and every screen in Java.
- GnuCOBOL: cobc 3.2 refuses JUSTIFIED at a group of the screen and hands SIGN down to the items (`design/probes/screen-group/cobc-3.2.txt`); here both are left out at a group (DAT-728, DAT-729).
- An older level of the dialect takes what later editions added to level 78, to USAGE and with CONSTANT; the rows with `MF:VC-2.1` say which.
- The rows of state `defect` in the table: valid entries which are refused, and entries which the pages forbid and which are executed.
- PROPERTY, CUSTOM-ATTRIBUTE, VOLATILE, the class forms of USAGE and the entries of classes are on the list of open forms.
