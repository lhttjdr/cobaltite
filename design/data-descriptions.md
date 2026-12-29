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
| `forbidden.rs` in `crates/cobaltite-semantics/src`, not written yet | CONSTANT, REDEFINES and level 78 where the pages forbid them ([below](#constants-redefines-and-names-of-level-78-which-the-pages-forbid)) | check, lint, and the refusals of the three ways |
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

## Constants, REDEFINES and names of level 78 which the pages forbid

Micro Focus only (`is_micro_focus(&p.settings.rules) && !p.settings.acu`), at every release. No program of a class counts (`Program::is_object`), as CONSTANT is another clause there. All rules are in one new file, `forbidden.rs` in the folder `crates/cobaltite-semantics/src`. Each finding is a `Certainty::Sure` issue, and that is all: `lower.rs` turns each sure issue into an error, so `run`, `compile` and `java` refuse the program before anything runs, and `check` and `lint` tell it. The IR, interpreter, runtime, LLVM and Java have no rule and no change. The lowering goes on behind such an error to collect the others; it meets no form there which it did not lower before. `analyze` refuses nothing: the graph has the items and their lengths as before, and does not tell the error.

The programs of the rows, with what they did before the rules, are in [probes/data-forbidden/cases.txt](probes/data-forbidden/cases.txt), in the format of `apps/cobaltite-cli/tests/data_cases.txt`. The mark of `compiled` there is `not-run`, and the rows have `read`: only run, Java, check and graph were tried. The same errors of the lowering stop `compile`.

### Where it is called

In `analyze_by` of `crates/cobaltite-semantics/src/lib.rs`:

| Function | Place | What it needs |
| --- | --- | --- |
| `forbidden::check(p)` | last in the loop over the programs which begins with `layout::compute`, after `refuse_signs_as_operators` | items, types, `redefines` |
| `forbidden::names_before_their_entries(&mut model)` | right after `resolve::references` | what each name stands for |
| `forbidden::check_uses(&mut model)` | right after `uses::analyze`, before `overlaps::check` | `Program::uses` |

One node gets one issue of these rules: a second finding at the same node is dropped. Within a table below the first row that holds is told.

Three helpers:

- `is_constant(item)`: the node is a `dataDescriptionEntry` and one of its own tokens (`child_tokens`) is `CONSTANT`. The word is no clause node, and a name is below `entryName`.
- `below(p, id)`: all items in a group, in the order of the source, without level 66 and without the parts which Pro\*COBOL makes of `VARYING` (`is_varying_part`).
- `places(node)`: a number for each node of the program in the order of the source, by a walk from the node of the program which leaves out the units in it (`is_unit`). COPY needs nothing: the text of a copybook is in the tree where it is copied.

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
| 5b | Elementary, and `Float`; `Double` or `Decimal`; `Index`; `Pointer`, `ProcedurePointer` or another `is_pointer()` | `its USAGE is COMP-1`; `COMP-2`; `INDEX`; the word of the pointer, as `POINTER` | `leave CONSTANT out` |
| 5c | Elementary, and `Bit` or a picture of `Category::Boolean` | `its picture is that of a boolean item` | `leave CONSTANT out` |
| 5d | `indexedBy` in its `occursClause` | `it has the index-name I` | `leave INDEXED BY out and use a subscript` |
| 5e | It has OCCURS and an item around it has OCCURS too | `it is a table in a table` | `one level of OCCURS is allowed` |
| 5f | Elementary, no `value_clause` on it or on an item around it, and VALUE is asked for (below) | `it has no VALUE` | `give it VALUE, or leave CONSTANT out` |

- For an item `A` below `K` the why names it: `A in it has EXTERNAL-FORM`, `the USAGE of A in it is COMP-2`, `the picture of A in it is that of a boolean item`, `T in it has the index-name I`, `T2 in it is a table in a table`, `B in it has no VALUE`. For 5e the page is `bfc1742953038379`, in place of GUID-7F6B6B3B, which has the sentence among its general rules.
- **The list of the page holds for the items below too.** CONSTANT is only at level 01, and the page asks for VALUE of "every elementary item"; an index-name and a USAGE are of the items in the record.
- **REDEFINES below a constant is refused only by 5f.** COBCH1982 (`zmy1742953275771`) explains the rule as one of the entry with both clauses. An item which redefines another cannot have VALUE itself (HRLHLHPDF40K), so its record needs one: DAT-504 runs.
- **VALUE is asked for** (5f) only in the Working-Storage Section, and not
  - with EXTERNAL, which excludes VALUE (HRLHLHPDF409): "CONSTANT items used for EXTERNAL and LINKAGE SECTION" are only not modified by the program (general rules of the page);
  - in the Linkage Section: `01 p2 pic x(10) constant.` in the example of COBCH1698 (`nye1742953255844`);
  - with TYPEDEF on the entry, or where the item, one below it or one around it has `type_of`: neither can have VALUE (HRLHLHPDF40P, HRLHLHPDF40Q), and the page leaves out TYPEDEF.

### A constant which a statement could change

`check_uses`, ID `check.data.constant-item`, at the name in the statement (`Use::node`), in the program which has the statement (`Use::program`). It asks `Program::uses`, the only place which knows what each statement does with an item, and adds nothing to it.

For each `Use` of each program, `u.item` is **given a value** if

- `u.access` is `Write`, `Update` or `ReadWrite`, implicit or not: FILE STATUS, CRT STATUS, keys, the items of a screen at ACCEPT, SQL `INTO` and CICS are in it, and so are condition-names, level 66 and what CORRESPONDING and INITIALIZE reach; or
- `u.access` is `Any`, `u.implicit` is false and `uses::access(&u.node)` is one of these three: the item after RETURNING or GIVING of CALL and INVOKE, which `uses` turns into `Any`.

An argument BY REFERENCE is `Any` by both, and nothing is told: such a CALL is valid (`bfc1742953038379`).

It is **a constant** by the first that holds:

| | Message |
| --- | --- |
| The item is its own record (`record_of`) and `is_constant` | `K cannot be given a value, as it is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move K to another item and change that` |
| Its record is another item and `is_constant` | `A cannot be given a value, as K, which it is in, is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move K to another item and change that` |
| It, or an item around it, has as `type_of`, or as the `type_of` of that and so on, an **elementary** TYPEDEF (`is_type()`, no children) with `is_constant` | `U cannot be given a value, as its type T is described with CONSTANT (HRLHLHPDF40Q): leave CONSTANT out of the type, or move U to another item and change that` |

- "an elementary item with the same attributes as the programmer-defined usage" (HRLHLHPDF40Q) settles the elementary type. For a group type the page gives the item only what is subordinate in the type, so nothing is told, and DAT-486 is `unsettled`.
- A statement which is never reached counts too: the page speaks of the item as an operand.

**SET ADDRESS OF** has the ID and place of the rules above. For each `Use` with `Access::Any` whose item is a constant of the first two rows, take `uses::path(&u.node)`: the first node is the `setStatement`, the second is `to`, an `addressOf` follows, and behind that there is neither `subscript` nor `referenceModifier` (the `I` of `ADDRESS OF E(I)` is only read, and `K(2:1)` names `K` before its modifier). The receivers are the items of the uses with the same `program` and `step`, in the uses of all programs, whose path has `addressOf` in second place, again without a subscript or modifier. The first receiver which is no constant is told: `the address of K cannot be given to L, as K is described with CONSTANT and could be changed through L (COBCH1966): move K to another item and take the address of that`.

- If each receiver is described with CONSTANT, nothing can be changed "indirectly", the reason of COBCH1966 (`iqj1742953274468`), and the program runs.
- `SET pointer TO ADDRESS OF K` has no `addressOf` in second place and runs. `SET ADDRESS OF constant TO …` runs: the item gets another address and its bytes stay.

### REDEFINES behind other storage

`check`, ID `check.data.redefines`, at the `redefinesClause` of each written item with `redefines`: `C cannot redefine A, as B, which is between the two, has storage of its own (HRLHLHPDF40K): put C right behind A`.

The entries between are the items with a number between `redefines` and the item itself which have the same `parent` and the same `section`; the first which defines new storage is told. These define none:

- level 66, and an item with a `redefinesClause` (levels 78 and 88 are no items);
- a TYPEDEF (`is_type()`), which allocates no storage (HRLHLHPDF40P);
- at level 01 and 77 a record of the file of `redefines` (`file` is the same and not none), as the records of one file redefine each other (general rules of HRLHLHPDF40K).

No record without a parent is looked at in two sections:

- `Linkage`: whether a record there defines "new character positions" no page tells. Such programs run; DAT-518 is `unsettled`. Below level 01 the rule holds there as everywhere.
- `Communication`: the records behind a CD redefine its area.

`redefines` is the nearest earlier item of the name with the same parent and section, also when that redefines another one itself, so a chain needs no rule of its own. A table DEPENDING ON in one of the two is not looked at here.

### LENGTH, SIZE and START in a level 78

`check`, ID `check.data.level-78`, at the entry of the constant, whether anything uses it or not. For each constant whose node is a `constantEntry` with a `constantValueClause`, each name behind LENGTH, SIZE or START is looked up with `named_item` of `constant_expressions.rs`; one it does not find is told where it is told today. The entries are those of `entries_in` of the same file. An item which its type gives is where the item with the type is written: go up `parent` to the first written one.

1. The entry of the item is behind that of the constant: `L has LENGTH OF T, which is described only after it (HRLHLHPDF40R): put the level 78 behind T`.
2. LENGTH and SIZE of a group with at least one written item in it, and no entry between the two which completes it: `L has LENGTH OF T, a group which is not complete there (HRLHLHPDF40R): put the level 78 behind the next item of the same or a lower level number`. What completes it is a `dataDescriptionEntry` whose level is none of 66 and 88 and not higher than that of the group, with 77 taken as 1; its section does not matter.

- The word in the message is the one of the source. START does not ask for a complete group: the rule names "LENGTH parameters".
- A group whose items all come from its type is complete with its entry: no item can follow in it (HRLHLHPDF40Q).
- The end of the section or of the Data Division completes nothing: the rule asks for "the appearance of another data item". COBCH1041 has "Value of 0 assumed", without telling its severity, so 0 is no result which the program is known to have.

`items_measured(clause)` in `constant_expressions.rs` gives the pairs of word and name. It goes over the pieces of `flatten`: OF is passed over, LENGTH, SIZE and START are kept, and the next operand with `is_name` ends the pair; any other word forgets it.

### A constant before its level 78 entry

`names_before_their_entries`, ID `check.data.level-78`: `K is used before it has been described (HRLHLHCLANU014F005): put its level 78 entry before this one, or write its value here`. A constant counts if its node is a `constantEntry` of the same program: those of the directive CONSTANT, inherited ones and GLOBAL ones of a program around it have none there. "Behind" compares `places`.

| Where the name is | How it is found | At |
| --- | --- | --- |
| VALUE, a condition-name, OCCURS, FD, SELECT, the Screen and Report Sections | each of `Program::references` with `Outcome::Resolved` to such a constant of this program whose entry is behind the name; not below `assignClause`, where such a name is refused today with HRLHLHPDF209 | the name |
| A picture, as `X(K)`, in any section | each `pictureClause` of the program (`all_below`, without the units in it): the names in the parentheses of its `pictureString`, as `with_constants` of `build.rs` takes them. Told if a constant of the name is described behind the clause and none before it, one of a directive included | the `pictureString`; other issues whose node is in this clause are taken away, as `refuse_in_data` does |
| The expression of another level 78, subscripts included | each operand of `flatten` with `is_name`, split into words without OF and IN: the constant of that name has its entry behind this one, or is this one itself | the entry of the constant with the expression |

"the length of P is not known", which the layout tells at the item, stays beside it: it is a consequence, and true.

### Order and helpers

- `named_item`, `Named::item`, `entries_in` and `flatten` become `pub(crate)` as far as needed.
- `DATA_REDEFINES` in `ids.rs` gets the text `REDEFINES of what is not an earlier item at the same level, or has other storage behind it`. New: `DATA_LEVEL_78 = "check.data.level-78"`, `a level 78 which is used before its entry, or measures an item which comes later or is not complete`; `DATA_CONSTANT_ITEM = "check.data.constant-item"`, `CONSTANT of an item which cannot have it, or an item with it which could be changed`. The table of `docs/using/json.md` has the same words, in three languages.
- A gap in the program (`Program::gaps`) changes nothing: what is found is certain with the text which is there.

### Tests

- `data_cases` has the programs of `cases.txt`, with the marks which the rules give: `wrong` becomes `yes`, and `--- told` stays. The rows get state `refused` or `ok`, `yes` in all ways and the name of the test. DAT-576, 486 and 518 stay `unsettled` with `wrong`, DAT-506 a `defect`.
- `forbidden.rs` in `crates/cobaltite-semantics/tests`, a new file, holds what one row for each cause would only repeat, each line with the words of its message:
  - `statements_which_could_change_a_constant_guid_7f6b6b3b`: ACCEPT, ADD, COMPUTE, DIVIDE REMAINDER, INITIALIZE, INSPECT REPLACING, MOVE CORRESPONDING, PERFORM VARYING, READ INTO, RETURN INTO, SEARCH VARYING, STRING INTO and POINTER, UNSTRING INTO, TALLYING and COUNT, SQL `INTO :K`, CRT STATUS, a screen item with USING at ACCEPT, CALL GIVING, INVOKE RETURNING;
  - `what_constant_cannot_be_on_guid_7f6b6b3b`: each line of the table for the item itself and for one below it, and each of COMP-1, COMP-2, INDEX, POINTER and PROCEDURE-POINTER;
  - `names_before_their_entries_hrlhlhclanu014f005`: THRU, FALSE and `ALL K`, `OCCURS 1 TO K DEPENDING ON`, the picture of a screen item, `78 K VALUE K + 1`, a constant named twice;
  - `other_dialects_are_as_before`: the programs of DAT-121, 511, 530 and 545 with IBM and GnuCOBOL have no issue with these three IDs. DAT-530 and 545 only where the dialect has level 78;
  - `lint` tells the message of DAT-273 (in `apps/cobaltite-cli/tests/data_cases.rs`, with the command).
- `guide_on_data_descriptions` in `data_cases.rs` runs the examples of the guide in run, compiled and Java, as `guide_on_value` of `control_cases.rs` does with `run`.

### Programs which change

Each ran without a word and is refused now. No release and no point of the policy keeps the old way. The new guide page `data-descriptions.md` in `docs/using` (en, zh, ja; linked in `docs/README.md`) has this table with the messages, and two examples to copy: DAT-530 with DAT-531, and DAT-273 with DAT-560.

| The program has | It gave | What to do | Row of the remedy |
| --- | --- | --- | --- |
| A statement which gives a CONSTANT item a value, or CALL … RETURNING it | The item was changed | Leave CONSTANT out, or change a copy | DAT-560, DAT-569 |
| SET ADDRESS OF an item TO ADDRESS OF a CONSTANT | The item had the storage of the constant | Take the address of a copy | DAT-572 |
| CONSTANT where the page does not allow it | An item as without the clause | Leave the clause out, or give the VALUE | DAT-498, DAT-500, DAT-504 |
| REDEFINES with other storage between, at any level | The redefinition lay on its object | Put it right behind the object | DAT-510, DAT-512 |
| Level 78 with LENGTH OF a group which no item follows yet | The length of the whole group, also of the items behind the constant | Put the level 78 behind the next item | DAT-531, DAT-533 |
| Level 78 with LENGTH, SIZE or START OF a later item | The value of that item | Put the level 78 behind it | DAT-534 |
| A constant before its level 78 entry in VALUE, a condition-name, a file description, SELECT, a screen or the subscript of another level 78 | Its value | Put the level 78 before it, or write the value | DAT-553, DAT-554 |

A constant before its entry in PICTURE or OCCURS was refused before, without the cause. As an operand of another level 78 it was refused only where that one was used; now it is always refused, with the cause.

Programs of the tests which have such forms by accident and are put right with the code (`Changed-results:` in the commit where `results` of precheck asks for it):

| Test | Change |
| --- | --- |
| `crates/cobaltite-interp/tests/micro_focus.rs`: `constant_expressions`, `length_of_an_item_in_a_picture_hrlhlhpdf40r` | `01 G9 PIC X.` behind each group which a level 78 measures |
| `crates/cobaltite-java/tests/micro_focus.rs`: `constants_of_level_78`, `length_of_an_item_in_a_picture_hrlhlhpdf40r` | the same |
| `crates/cobaltite-interp/tests/micro_focus_p64.rs`, the constant `L` with `LENGTH OF G` | the same |
| `apps/cobaltite-cli/tests/arithmetic_cases.txt`, NUM-015 | `01 x redefines a` right behind `a` |
| `crates/cobaltite-semantics/tests/uses.rs`: `operands_which_share_storage_hrlhlhdpf60ru031` | `XJ` right behind `XR`; it asks only for another ID and is not red |

### Not here

- A CONSTANT BY REFERENCE which the called program changes: the CALL is valid, and no page tells what the change gives. It runs and changes the item.
- Whether a pointer to a CONSTANT can be used to change it (DAT-576), whether the item of a group type gets the CONSTANT of the type (DAT-486), and whether a record of the Linkage Section between two others is storage between them (DAT-518): no page found tells it. These programs run as before the rules.
- Not yet: CONSTANT with `REENTRANT"2"` (DAT-506), which the page forbids. The settings do not keep the value of the directive; the result is the same with and without it.

## Refusals

| What | Where |
| --- | --- |
| CONSTANT, REDEFINES and names of level 78 which the pages forbid | `forbidden.rs`, for the whole program: [the section above](#constants-redefines-and-names-of-level-78-which-the-pages-forbid) has the conditions and words |
| USAGE NATIONAL and literals `N""` and `NX""` with Micro Focus | `crates/cobaltite-ir/src/national.rs`: the manuals do not tell how the items are shown and compared |
| START and NEXT of level 78 outside of the Linkage Section and EXTERNAL records | where the constant is used: no page tells how far apart the records are. NEXT less START OF an item before it in the same record, or in one which it redefines, does not depend on that and has a value |
| A group with a table DEPENDING ON within another table, as a whole, with NOODOSLIDE | where a statement uses the group: it needs ODOSLIDE (GUID-C0AA0079) |
| Offsets behind COMP-1, COMP-2 or a pointer with SYNCHRONIZED and IBMCOMP | where the item is used: the pages tell that bytes can be added, not how many (HRLHLHCLANU941, HRLHLHCLANU944) |

## Known limits

- Unsettled, as the pages do not agree or do not say it: whether an external floating-point item can have a VALUE (HRLHLHPDF40R) or not (HRLHLHPDF40G). It is refused.
- Not yet: UTF-8 items, DYNAMIC LENGTH, ANY LENGTH, external floating-point items, pointers to events, monitors, mutexes and semaphores. They are refused.
- An older level of the dialect takes what later editions added to level 78, to USAGE and with CONSTANT; the rows with `MF:VC-2.1` say which.
- The rows of state `defect` in the table: valid entries which are refused, and entries which the pages forbid and which are executed.
- PROPERTY, CUSTOM-ATTRIBUTE, VOLATILE, the class forms of USAGE and the entries of classes are on the list of open forms.
