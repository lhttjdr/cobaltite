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

One function of semantics decides which entries can have the clause, for every dialect: `blank_when_zero_of_no_number` in `crates/cobaltite-semantics/src/build.rs`, beside `blank_when_zero_with_star`. Its issues are `Certainty::Sure` with the ID `check.data.blank-when-zero`, so `check` and `lint` tell them at the clause, and `run`, `compile` and `java` refuse the program before anything runs (`lower.rs` turns each sure issue into an error). The IR, the runtime and Java have no rule of their own.

It is called at the end of the building of a program, after `record_areas`, once all entries are there: those of the data division, of the Object-Storage Section, of a call prototype without headers and of the types in a procedure division header.

**First the entries which are items** (`Program::items`), each which is written (`copy_of` is none) and has a `blankWhenZeroClause` of its own as a child of its node. The first that holds is told:

| Order | What holds | Words (`X` is the name, or `FILLER`; ` (page)` as below) |
| --- | --- | --- |
| 1 | A sure issue is at this clause already (NOBWZSTAR, a clause beside `USAGE type-name`) | nothing more |
| 2 | Class NCHAR: `Usage::Other` of `NCHAR` or `JAPANESE`, or `Usage::Display1` with the directive NCHAR | nothing here: `national.rs` refuses it with its own page (HRLHLHEDBC0O) |
| 3 | It has items in it, those of its type and the parts of `VARYING` included | `X cannot have BLANK WHEN ZERO, as it has items in it, and the clause is only for elementary items (page)` |
| 4 | Its picture is known and of another category than `Numeric` and `NumericEdited` | `X cannot have BLANK WHEN ZERO, as its picture X(3) is neither numeric nor numeric-edited (page)` |
| 5 | Its USAGE is known and neither `Display` nor `National` | `X cannot have BLANK WHEN ZERO, as its USAGE, its own or that of a group around it, is not DISPLAY (page)` |
| 6 | Its picture is `Numeric` and `signed`: it has S | `X cannot have BLANK WHEN ZERO, as its picture S99 has the sign S: a picture with - or + instead shows the sign (page)` |

- **The USAGE of a group is known there.** `DataItem::usage` has it from the making of the entry (`own_usage`, that of GROUP-USAGE, the inherited one, in this order), through any number of groups; what the settings change is in it too: `COMP"DISPLAY"` is `Display`, so the clause is allowed, and a numeric-edited item in a COMP group of Micro Focus is `Display` (HRLHLHPDF40Q).
- **Order 5 for a USAGE which is no variant of its own** (`Usage::Other`): known if `rules.storage.usage` has its first word, if it has its number of bytes (`given_bytes`), if it is a pointer (`is_pointer`) or a pseudotype (`sql_pseudo`). Any other one is unknown: nothing is told, and the refusal is that of the layout ("the rules of … do not tell the size of USAGE …").
- **NATIONAL is let through** in every dialect: only IBM executes such items, and its page allows them; the others refuse the item itself. S with NATIONAL is order 6.
- **Micro Focus and S**: the page of the clause does not name S. Message 0212 (`emsynt` of Server Express 4.0 SP2) has S taken away, and the picture of a numeric-edited item, which the clause makes of a numeric one, has no S among its symbols (HRLHLHPDF40G). The message names P and V too; `9V99` is numeric, which HRLHLHPDF404 allows, so both are taken.
- **Order 6 only for `Numeric`.** `Picture::signed` of an edited picture is also set by `+`, `-`, `CR` and `DB`, which are allowed.
- An item without a picture and without items in it, whose USAGE is `Display`, is told by the layout ("no PICTURE").
- **Each clause is told once.** A type, or the item of SAME AS, is told where its clause is written, also if nothing uses it; the items which get it have no clause of their own, and the copies of what is in it have `copy_of`. An item of the Linkage Section, of a contained program and of a call prototype is an item as any other. Micro Focus refuses a clause beside `USAGE type-name` already: order 1.
- With a gap in the program (`Program::gaps`) the issues are `Unsure`, as those of `pictures_of_groups`: the lost text can be a clause or a level.

**Then the entries of the Report and Screen Sections**, which are no items: each `blankWhenZeroClause` below the data division whose entry, the next node above with a name ending in `DescriptionEntry`, is a `reportGroupDescriptionEntry` or a `screenDescriptionEntry`. The picture is that of the entry, read by `Picture::parse` as the lowering does; orders 1, 4 and 6 count, with the same words, and the name is the `dataName` or `screenName` of the entry. A picture which cannot be read is told where it is read today. The USAGE needs no look: the grammar, or the lowering, takes only DISPLAY there.

The page is that of the dialect, from `Rules::page_of_blank_when_zero(is_for_sign)` beside `page_of_one_value`:

| Dialect | Orders 3 to 5 | Order 6 |
| --- | --- | --- |
| Micro Focus | `HRLHLHPDF404, HRLHLHPDF40Q` | `HRLHLHPDF404; message 0212` |
| IBM | `SC27-8713-03, p. 195` | the same |
| GnuCOBOL | `cobc 3.2, measured` | the same |
| `ISO:1985` | `X3.23-1985, VI-22` | `ISO/IEC FCD 1989:2001, 13.16.8.2; X3.23-1985 does not tell what S gives` |
| ISO, later ones | `ISO/IEC FCD 1989:2001, 13.16.8.2` | the same |
| RM/COBOL | `RM/COBOL Language Reference 12, p. 117` | the same, and `; not yet: the compile option S, with which the sign is a trailing +` |
| ACUCOBOL-GT | `BKRFRFDATAS048` | the same |
| Fujitsu | `B1WD-3304-05, p. 155` | the same |
| Hitachi, and without a dialect | none: the words without the brackets | the same |

## Refusals

| What | Where |
| --- | --- |
| BLANK WHEN ZERO of a group, of a picture which is no number or has S, and of a USAGE which is not DISPLAY, in every dialect | `crates/cobaltite-semantics/src/build.rs`: [the rule](#blank-when-zero), `check.data.blank-when-zero` |
| USAGE NATIONAL and literals `N""` and `NX""` with Micro Focus | `crates/cobaltite-ir/src/national.rs`: the manuals do not tell how the items are shown and compared |
| START and NEXT of level 78 outside of the Linkage Section and EXTERNAL records | where the constant is used: no page tells how far apart the records are. NEXT less START OF an item before it in the same record, or in one which it redefines, does not depend on that and has a value |
| A group with a table DEPENDING ON within another table, as a whole, with NOODOSLIDE | where a statement uses the group: it needs ODOSLIDE (GUID-C0AA0079) |
| Offsets behind COMP-1, COMP-2 or a pointer with SYNCHRONIZED and IBMCOMP | where the item is used: the pages tell that bytes can be added, not how many (HRLHLHCLANU941, HRLHLHCLANU944) |

## Known limits

- Unsettled, as the pages do not agree or do not say it: whether an external floating-point item can have a VALUE (HRLHLHPDF40R) or not (HRLHLHPDF40G). It is refused.
- Not yet: UTF-8 items, DYNAMIC LENGTH, ANY LENGTH, external floating-point items, pointers to events, monitors, mutexes and semaphores. They are refused.
- Not yet: the compile option S of RM/COBOL, with which S beside BLANK WHEN ZERO is a trailing `+` (RM/COBOL Language Reference 12, p. 117). It is refused.
- BLANK WHEN ZERO of an entry of the Report or Screen Section without a PICTURE does nothing. For a group of the Screen Section of Micro Focus it should count for the items in it (HRLHLHPDF501).
- An older level of the dialect takes what later editions added to level 78, to USAGE and with CONSTANT; the rows with `MF:VC-2.1` say which.
- The rows of state `defect` in the table: valid entries which are refused, and entries which the pages forbid and which are executed.
- PROPERTY, CUSTOM-ATTRIBUTE, VOLATILE, the class forms of USAGE and the entries of classes are on the list of open forms.
