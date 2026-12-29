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
- **A group with a table DEPENDING ON has the length of the occurrences in use** as a sending item; as a receiving one the longest length, if the group has the item of DEPENDING ON itself (HRLHLHPDF40F, General Rules of Format 2, marked ANS85, and HRLHLHCLANU020). The sentence of the same page for NOODOSLIDE, that such groups "are considered as always having the maximum number of occurrences", is about the place of the items behind the table: it goes on "and therefore the position of the data items following the table is not changed".
- **SET of a condition-name to TRUE places the literal as VALUE does** (HRLHLHPDFC03, HRLHLHPDF40R): JUSTIFIED does not count.
- **A table DEPENDING ON gets first values in all its occurrences**, whatever the number is at first (HRLHLHPDF40R).
- **A pointer of Working-Storage without a VALUE has the bytes of DEFAULTBYTE** (HRLHLHCPRO01U052). That it is NULL is marked ISO2002 (HRLHLHPDF40R), and `ISO2002"2"` adds it (HRCDRHCDIR3V); the default is `NOISO2002`.
- **BLANK WHEN ZERO is effective with asterisks**: BWZSTAR is the default (tzv1742953130986). HRLHLHPDF404 has zero suppression override the clause, and does not name the directive.
- **LENGTH, SIZE and START in a level 78 take an identifier** (HRLHLHPDF40R): qualified, or with subscripts which are integers or constants, and then it is that element. A subscript out of its table leaves the constant without a value.
- **An item in a COMP or COMP-3 group whose picture is no number is DISPLAY** (HRLHLHPDF40Q). In a COMP-5 group an item of 1 to 8 X stays a number, as the same page has it.
- **VALUE with a text gives the PICTURE which is left out**, from level 12 on (HRLHLHPDF402).

## Refusals

| What | Where |
| --- | --- |
| USAGE NATIONAL and literals `N""` and `NX""` with Micro Focus | `crates/cobaltite-ir/src/national.rs`: the manuals do not tell how the items are shown and compared |
| START and NEXT of level 78 outside of the Linkage Section and EXTERNAL records | where the constant is used: no page tells how far apart the records are. NEXT less START OF an item before it in the same record, or in one which it redefines, does not depend on that and has a value |
| A group with items after a table with DEPENDING ON, as a whole, with NOODOSLIDE | where a statement uses the group: HRLHLHPDF40F has two rules for its length, [UDT069](../docs/unspecified-behaviour.md#registered-points), at every level |
| A group with a table DEPENDING ON within another table, as a whole, with NOODOSLIDE | where a statement uses the group: it needs ODOSLIDE (GUID-C0AA0079) |
| Offsets behind COMP-1, COMP-2 or a pointer with SYNCHRONIZED and IBMCOMP | where the item is used: the pages tell that bytes can be added, not how many (HRLHLHCLANU941, HRLHLHCLANU944) |

## Known limits

- Unsettled, as the pages do not agree or do not say it: whether an external floating-point item can have a VALUE (HRLHLHPDF40R) or not (HRLHLHPDF40G). It is refused.
- Not yet: UTF-8 items, DYNAMIC LENGTH, ANY LENGTH, external floating-point items, pointers to events, monitors, mutexes and semaphores. They are refused.
- An older level of the dialect takes what later editions added to level 78, to USAGE and with CONSTANT; the rows with `MF:VC-2.1` say which.
- The rows of state `defect` in the table: valid entries which are refused, and entries which the pages forbid and which are executed.
- PROPERTY, CUSTOM-ATTRIBUTE, VOLATILE, the class forms of USAGE and the entries of classes are on the list of open forms.
