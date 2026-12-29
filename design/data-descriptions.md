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

Micro Focus only (`is_micro_focus(&p.settings.rules) && !p.settings.acu`), at every release. No program of a class counts (`Program::is_object`), as CONSTANT is another clause there. All rules are in one new file, `forbidden.rs` in the folder `crates/cobaltite-semantics/src`. Each finding is a `Certainty::Sure` issue, or an unsure one [beside a gap](#certainty-and-the-end-of-the-lowering), and that is all: `lower.rs` turns each sure issue into an error, so `run`, `compile` and `java` refuse the program before anything runs, and `check` and `lint` tell it. The IR, interpreter, runtime, LLVM and Java have no rule and no change. Three forms which no page settles are points of the registry, refused by default: `UDT073`, `UDT074` and `UDT075`. `analyze` refuses nothing: the graph has the items and their lengths as before, and does not tell the error.

The programs of the rows, with what they did before the rules, are in [probes/data-forbidden/cases.txt](probes/data-forbidden/cases.txt), in the format of `apps/cobaltite-cli/tests/data_cases.txt`. The mark of `compiled` there is `not-run`, and the rows have `read`: only run, Java, check and graph were tried. The same errors of the lowering stop `compile`.

### Where it is called

In `analyze_by` of `crates/cobaltite-semantics/src/lib.rs`:

| Function | Place | What it needs |
| --- | --- | --- |
| `forbidden::check(p)` | last in the loop over the programs which begins with `layout::compute`, after `refuse_signs_as_operators` | items, types, `redefines` |
| `forbidden::names_before_their_entries(&mut model)` | right after `resolve::references` | what each name stands for |
| `forbidden::check_uses(&mut model)` | right after `uses::analyze`, before `overlaps::check` | `Program::uses` |

One node gets one issue of these rules: a second finding at the same node is dropped. Within a table below the first row that holds is told.

### Certainty and the end of the lowering

- **Beside a gap everything here is unsure.** If the program with the item, or the one with the statement, has a gap (`Program::gaps`), each issue of these rules is `Certainty::Unsure`, with the same words, and no point of the registry is asked. The lost text can hold the item which completes a group, a VALUE, the entry of a constant or the object of a REDEFINES. `Builder::certainty` does the same for REDEFINES today. The gap itself stops the program (DAT-600).
- **The code for BLANK WHEN ZERO comes first; this one is written on top of it.** Its end of `lower_as` stands before the storage of any program and stops at each sure issue whose ID begins with `check.data.`. All three IDs here do, also those told at a statement of the Procedure Division. No second end is needed.
- **What is told with both in place:** every sure issue of every program of the model, what is not understood, and the gaps, each once. Two faults of one entry, such as BLANK WHEN ZERO on a signed number and CONSTANT at level 02, are both told. What only the lowering finds is not told until the data description is right: DAT-494 has the message of CONSTANT alone, and no longer `K has the picture 1`.
- `forbidden::check` runs behind `number_clauses::check`, which stands directly behind `layout::compute`. Neither reads the issues of the other. `Program::doubt` treats the issues here as all others.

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
| 5b | Elementary, and `Float`; `Double` or `Decimal`; or a pointer type: `Pointer`, `ProcedurePointer`, or `Usage::Other` whose first word is `POINTER-32`, `FUNCTION-POINTER`, `PROGRAM-POINTER`, `EVENT-POINTER`, `MONITOR-POINTER`, `MUTEX-POINTER`, `SEMAPHORE-POINTER` or `THREAD-POINTER` | `its USAGE is COMP-1`; `COMP-2`; the word of the pointer, as `EVENT-POINTER` | `leave CONSTANT out` |
| 5c | Elementary, and `Bit` or a picture of `Category::Boolean` | `its picture is that of a boolean item` | `describe it with PIC X, or leave CONSTANT out` |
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

- `u.access` is `Write`, `Update` or `ReadWrite`, implicit or not: FILE STATUS, CRT STATUS, keys, the items of a screen at ACCEPT, SQL `INTO` and CICS are in it, and so are condition-names, level 66 and what CORRESPONDING and INITIALIZE reach; or
- `u.access` is `Any`, and it stands at one of the places which [the table of the `Any` places](#places-where-uses-does-not-tell-what-happens) refuses.

It is **a constant** by the first that holds:

| | Message |
| --- | --- |
| A1. The item is its own record (`record_of`) and `is_constant` | `K cannot be given a value, as it is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move K to another item and change that` |
| A2. Its record is another item and `is_constant` | `A cannot be given a value, as K, which it is in, is described with CONSTANT (GUID-7F6B6B3B): leave CONSTANT out, or move A to another item and change that` |
| B1. It, or an item around it, is **constant by its type** | `U cannot be given a value, as its type T is described with CONSTANT (HRLHLHPDF40Q): leave CONSTANT out of the type, or move U to another item and change that` |
| B2. An item below it is constant by its type, and the name in the statement has no reference modification; with a subscript it is that element, whose own items change (`V(2)`, DAT-631) | `V cannot be given a value, as V1 in it, whose type T is described with CONSTANT, would change (HRLHLHPDF40Q): leave CONSTANT out of the type, or change the other items of V` |
| B3. It is a whole item (`is_whole` of `overlaps.rs`), and an item which is constant by its type shares bytes with it: `bytes` of `overlaps.rs` gives the same storage for both, and the ranges meet. That is a redefinition, or a level 66 | `W cannot be given a value, as V1, which shares its storage and whose type T is described with CONSTANT, would change (HRLHLHPDF40Q): leave CONSTANT out of the type, or change items beside V1` |
| C. As B1, B2 or B3, with a **group type** in place of the elementary one | the point `UDT075`, below |

- **Constant by its type**: `type_of` of the item, or of what it is a copy of (`copy_of`), or the `type_of` of that and so on, is a TYPEDEF (`is_type()`) with `is_constant`. The kind is that of this TYPEDEF: elementary without children, a group with them.
- "an elementary item with the same attributes as the programmer-defined usage" (HRLHLHPDF40Q) settles the elementary type.
- **Such an item can stand at any level and be redefined.** The rules for the entry are about the clause, which stands at the type. What is refused is only the change: DAT-607 reads through a redefinition and changes the bytes beside the item.
- **B2 and B3 tell only what is certain.** B2 goes by the description alone, so a table around the item, or the item as a table, makes no difference. Nothing is told with `V(1:n)` (DAT-608), nor by B3 for an item in a table or a place which is not known (`bytes` gives none): Known limits.
- `bytes` and `is_whole` of `overlaps.rs` become `pub(crate)`. The constants by type are collected once for each program.
- A statement which is never reached counts too: the page speaks of the item as an operand.

**`UDT075`**: whether the item of a group type has the CONSTANT of the type. The page gives the item what is subordinate in the type, and the clause stands at the type itself ([search record](../docs/evidence/micro-focus.md#mf-constant-address-redefines-01)). The point is asked where the item is changed, not at its entry. Place: `not supported: TA is given a value, and it is in an item of the group type T, which is described with CONSTANT (HRLHLHPDF40Q): leave CONSTANT out of the type`; for the item of the type itself `U is given a value, and it is an item of the group type T, …`; for B2 and B3 `V is given a value, and U, which would change, is an item of the group type T, …`.

**SET ADDRESS OF.** For each `Use` with `Access::Any` take `uses::path(&u.node)`, whose first node is the `setStatement`.

- **A sender**: the second node is `to`, an `addressOf` follows, and behind that there is neither `subscript` nor `referenceModifier` (the `I` of `ADDRESS OF E(I)` is only read, and `K(2:1)` names `K` before its modifier).
- **A receiver**: the second node is `addressOf`, again without a subscript or modifier. The receivers of a sender are those with the same `program` and `step`, in the uses of all programs.

| What holds | Told, at the name |
| --- | --- |
| The sender is a constant by A1, A2 or B1, and a receiver is neither a constant by A1 or B1 nor of a group type with CONSTANT. The first such receiver is named | `the address of K cannot be given to L, as K is described with CONSTANT and could be changed through L (COBCH1966): move K to another item and take the address of that`; by B1 `… to L, as its type T is described with CONSTANT and it could be changed through L (COBCH1966): …` |
| A receiver is a constant by A1 or B1, whatever is behind TO | the point `UDT073` |
| A command of EXEC CICS gives ADDRESS OF the item another address, as `GETMAIN SET(ADDRESS OF L)` or `ADDRESS CWA(ADDRESS OF L)`: `Use::new_address` is `Some`, with either value, and the item is a constant by A1 or B1. It has no `setStatement` in its path | the point `UDT073`, with the same words (DAT-629) |

- **`UDT073`**: whether ADDRESS OF a CONSTANT record of the Linkage Section can be a receiver, in SET or in a command of EXEC CICS. The bytes of the record stay as they are, and the page forbids "an operand that the statement could modify" without telling whether this is one. Place: `not supported: the address of L is set, and L is described with CONSTANT (bfc1742953038379): leave CONSTANT out of L`.
- Where each receiver is a constant too, COBCH1966 is not told: nothing could be changed "indirectly" (`iqj1742953274468`). `UDT073` is asked there as well (DAT-573, DAT-611).
- A receiver or sender of a group type (C) is not asked here: `UDT075` is asked where the item is changed.
- `SET pointer TO ADDRESS OF K` has no `addressOf` in second place and runs. So does `SET ADDRESS OF L TO ADDRESS OF V` for a group with a constant by type in it (DAT-609): COBCH1966 names the address of the constant itself.

### Places where `uses` does not tell what happens

`Access::Any` stands where `uses` does not know whether the item is changed. A constant there is refused only where the page or the statement makes the change certain. The sources are `tests/reads/any.tsv` (parts of statements without an answer), `decided` and `reference` in `uses.rs`, and `embedded.rs`.

| Place | Decision, and why |
| --- | --- |
| RETURNING or GIVING of CALL and INVOKE: `u.implicit` is false and `uses::access(&u.node)` is `Write` with the name resolved to one item | refused: the item gets the value |
| `PROCEDURE DIVISION … RETURNING K` with K of the Linkage Section | runs: no page tells that the header gives K a value (DAT-625). One of Working-Storage is refused already, `P is not in the LINKAGE SECTION` |
| `PROCEDURE DIVISION USING K` with K of the Working-Storage Section: `u.step` is none, the `dataName` is in the `using` of the `header`, `section` is `WorkingStorage` | refused: the contents of the argument are "moved to data-name-1 prior to executing the first statement" (`rxe1765796229471`), DAT-628 |
| The same with K of the Linkage Section | runs: K is a description of the argument (DAT-577) |
| CALL USING, BY REFERENCE or without a word | runs: valid by `bfc1742953038379` |
| INVOKE USING or BY REFERENCE, INVOKE … AS, an argument in parentheses with REFERENCE or OUTPUT | runs: the method says what it does |
| ENTER with a name as an argument; PERFORM of a section with arguments by reference | runs, as the CALL |
| `ENTRY … USING K` with K of the Working-Storage Section: the `dataName` is in the `entryStatement` of `uses::path` | refused, as in the header: the contents of the argument are "moved to data-name-1" (HRLHLHPDF902), DAT-630 |
| The same with K of the Linkage Section, also in a prototype | no finding of this rule: K is a description of the argument. ENTRY with USING in a program is refused as not supported, with its own message |
| USE FOR DEBUGGING ON K | runs: K is only watched |
| CORRESPONDING, for the group itself where the items are not known; a name with several meanings | runs, or is refused with its own message; the items which are known have uses of their own |
| A key or another item of a file where no page tells what the statement does with it | runs |
| FROM, TO and USING in the entry of a screen | the entry runs; ACCEPT of the screen has a use with `Write` |
| ALLOCATE K; ACCEPT … FROM WINDOW; SET without TO, UP or DOWN | runs |
| ADDRESS OF K outside of SET ADDRESS OF | runs |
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

### LENGTH, SIZE and START in a level 78

`check`, ID `check.data.level-78`, at the entry of the constant, whether anything uses it or not. For each constant whose node is a `constantEntry` with a `constantValueClause`, each name behind LENGTH, SIZE or START is looked up with `named_item` of `constant_expressions.rs`; one it does not find is told where it is told today. The entries are those of `entries_in` of the same file. An item which its type gives is where the item with the type is written: go up `parent` to the first written one.

1. The entry of the item is behind that of the constant: `L has LENGTH OF T, which is described only after it (HRLHLHPDF40R): put the level 78 behind T`.
2. LENGTH and SIZE of a group with at least one written item in it, and no entry between the two which completes it: `L has LENGTH OF T, a group which is not complete there (HRLHLHPDF40R): put the level 78 behind the next item of the same or a lower level number, or describe such an item between the two`. What completes it is a `dataDescriptionEntry` whose level is none of 66 and 88 and not higher than that of the group, with 77 taken as 1; its section does not matter.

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
| The expression of another level 78, subscripts included | each operand of `flatten` with `is_name`, split into words without OF and IN: the constant of that name has its entry behind this one, or is this one itself | the entry of the constant with the expression |

What to do is by the place of the name; the first that holds:

| Place | Words |
| --- | --- |
| In the entry of K itself | `write a value which does not need K` |
| Below `environmentDivision` | `write its value here, as no level 78 entry can stand before the ENVIRONMENT DIVISION` (DAT-559, DAT-622) |
| Below `fileSection` | `write its value here, or put its level 78 entry in a WORKING-STORAGE SECTION before the FILE SECTION` (DAT-551, DAT-624; DAT-622, DAT-623) |
| Any other | `put its level 78 entry before this one, or write its value here` (DAT-553, DAT-554) |

"the length of P is not known", which the layout tells at the item, stays beside it: it is a consequence, and true.

### Order and helpers

- `named_item`, `Named::item`, `entries_in` and `flatten` become `pub(crate)` as far as needed.
- `DATA_REDEFINES` in `ids.rs` gets the text `REDEFINES of what is not an earlier item at the same level, or has other storage behind it`. New: `DATA_LEVEL_78 = "check.data.level-78"`, `a level 78 which is used before its entry, or measures an item which comes later or is not complete`; `DATA_CONSTANT_ITEM = "check.data.constant-item"`, `CONSTANT of an item which cannot have it, or an item with it which could be changed`. The table of `docs/using/json.md` has the same words, in three languages.
- **The three points** go into `crates/cobaltite-rules/unspecified/data.toml`, each with `class = "unknown"`, `scope = "MF"`, `searched` with the search record and its pages, and one value for `unguaranteed`. They are asked in `forbidden.rs` with `registry().decide(code, &p.settings.rules.unspecified).noted()`, `p` being the program with the statement or entry: a refusal gives a sure issue with `refusal.with(place)`, a value gives none. `docs/unspecified-behaviour.md` (three languages) and `docs/unspecified-inventory.tsv` get them.

| Code | Name | Value of `unguaranteed`: the program runs as without the rule |
| --- | --- | --- |
| `UDT073` | `unspecified.data.address-of-constant-mf` | `takes-the-address` |
| `UDT074` | `unspecified.data.redefines-past-linkage-record-mf` | `lies-on-its-object` |
| `UDT075` | `unspecified.data.constant-of-group-type-mf` | `can-be-changed` |



### Tests

- `data_cases` has the programs of `cases.txt`, with the marks which the rules give: `wrong` becomes `yes`, and `--- told` stays. The rows get state `refused` or `ok`, `yes` in all ways and the name of the test. DAT-576 stays `unsettled` with `wrong`, DAT-506 a `defect`. DAT-611, 612, 614 and 616 have the option `--unspecified` with their point; before the points it is not known, so their marks in `cases.txt` are from runs without it.
- `forbidden.rs` in `crates/cobaltite-semantics/tests`, a new file, holds what one row for each cause would only repeat, each line with the words of its message:
  - `statements_which_could_change_a_constant_guid_7f6b6b3b`: ACCEPT, ADD, COMPUTE, DIVIDE REMAINDER, INITIALIZE, INSPECT REPLACING, MOVE CORRESPONDING, PERFORM VARYING, READ INTO, RETURN INTO, SEARCH VARYING, STRING INTO and POINTER, UNSTRING INTO, TALLYING and COUNT, SQL `INTO :K`, CRT STATUS, a screen item with USING at ACCEPT, CALL GIVING, INVOKE RETURNING;
  - `what_constant_cannot_be_on_guid_7f6b6b3b`: each line of the table for the item itself and for one below it, and each of COMP-1, COMP-2 and the ten pointer types; none for INDEX in the Linkage Section;
  - `items_which_are_constant_by_their_type_hrlhlhpdf40q`: B1 to B3 and C, with a type of a type, a copy in a type, a level 66, `V(1:n)` without an issue, and `V(2)` of a table with one;
  - `places_where_uses_does_not_tell`: a line for each place of that table which can be written in a program, with an issue where it is refused and none where it runs; `P(:K)` and `:N := :K` in PL/SQL and COMMAREA(K) among them, and `ENTRY … USING K` with K of the Linkage Section, which has no issue with these IDs;
  - `beside_a_gap_nothing_is_sure`: a missing copybook in front of each of the rules: the issue is unsure, and no point is asked;
  - `the_words_for_a_constant_before_its_entry`: each of the four places;
  - `names_before_their_entries_hrlhlhclanu014f005`: THRU, FALSE and `ALL K`, `OCCURS 1 TO K DEPENDING ON`, the picture of a screen item, `78 K VALUE K + 1`, a constant named twice;
  - `other_dialects_are_as_before`: the programs of DAT-121, 511, 530 and 545 with IBM and GnuCOBOL have no issue with these three IDs. DAT-530 and 545 only where the dialect has level 78;
  - `check --json` names the code of each point at the default, and its notice at `unguaranteed` (in `apps/cobaltite-cli/tests/data_cases.rs`);
  - `lint` tells the message of DAT-273 (in `apps/cobaltite-cli/tests/data_cases.rs`, with the command).
- `guide_on_data_descriptions` in `data_cases.rs` runs the examples of the guide in run, compiled and Java, as `guide_on_value` of `control_cases.rs` does with `run`.

### Programs which change

Each ran without a word and is refused now. For the three points `--unspecified <code>=unguaranteed` keeps the old way, with a warning; for the others nothing does. The new guide page `data-descriptions.md` in `docs/using` (en, zh, ja; linked in `docs/README.md`) has this table with the messages, and two examples to copy: DAT-530 with DAT-531, and DAT-273 with DAT-560.

| The program has | It gave | What to do | Row of the remedy |
| --- | --- | --- | --- |
| A statement which gives a CONSTANT item a value, or CALL … RETURNING it | The item was changed | Leave CONSTANT out, or change a copy | DAT-560, DAT-569, DAT-618 |
| A statement which changes an item whose elementary TYPEDEF has CONSTANT, a group with such an item in it, or a redefinition of it | The item was changed | Leave CONSTANT out of the type, or change the items beside it | DAT-606, DAT-607 |
| `PROCEDURE DIVISION USING` a CONSTANT item of the Working-Storage Section | The item got the value of the argument | Describe the parameter in the Linkage Section | DAT-577 |
| A change of an item whose group TYPEDEF has CONSTANT (`UDT075`) | The item was changed | Leave CONSTANT out of the type, or set the point | DAT-617, DAT-616 |
| `SET ADDRESS OF` a CONSTANT item, or EXEC CICS with `SET(ADDRESS OF …)` or another option which sets its address (`UDT073`) | The item got the address | Leave CONSTANT out of the item, or set the point | DAT-613, DAT-611, DAT-612 |
| REDEFINES at level 01 or 77 of the Linkage Section with another record between (`UDT074`) | The redefinition lay on its object | Put it right behind the object, or set the point | DAT-615, DAT-614 |
| SET ADDRESS OF an item TO ADDRESS OF a CONSTANT | The item had the storage of the constant | Take the address of a copy | DAT-572, DAT-606 |
| CONSTANT where the page does not allow it | An item as without the clause | Leave the clause out, or give the VALUE | DAT-498, DAT-500, DAT-504, DAT-603, DAT-619 to 621 |
| REDEFINES with other storage between, at any level (records of the Linkage Section: above) | The redefinition lay on its object | Put it right behind the object | DAT-510, DAT-512 |
| Level 78 with LENGTH OF a group which no item follows yet | The length of the whole group, also of the items behind the constant | Put the level 78 behind the next item | DAT-531, DAT-533 |
| Level 78 with LENGTH, SIZE or START OF a later item | The value of that item | Put the level 78 behind it | DAT-534 |
| A constant before its level 78 entry in VALUE, a condition-name, a file description, SELECT, a screen or the subscript of another level 78 | Its value | Put the level 78 before it, or write the value; in the Environment Division only the value | DAT-553, DAT-554, DAT-622, DAT-623 |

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

- What a CONSTANT is after a place of the table above which runs has changed it, such as a CALL BY REFERENCE: no page tells it. It is changed.
- Not yet: CONSTANT with `REENTRANT"2"` (DAT-506), which the page forbids. The settings do not keep the value of the directive; the result is the same with and without it.

## Refusals

| What | Where |
| --- | --- |
| CONSTANT, REDEFINES and names of level 78 which the pages forbid | `forbidden.rs`, for the whole program: [the section above](#constants-redefines-and-names-of-level-78-which-the-pages-forbid) has the conditions and words |
| `SET ADDRESS OF` a CONSTANT item, and EXEC CICS which sets its address; REDEFINES at level 01 or 77 of the Linkage Section with a record between; a change of an item whose group type has CONSTANT | `forbidden.rs`, the points `UDT073`, `UDT074` and `UDT075` |
| USAGE NATIONAL and literals `N""` and `NX""` with Micro Focus | `crates/cobaltite-ir/src/national.rs`: the manuals do not tell how the items are shown and compared |
| START and NEXT of level 78 outside of the Linkage Section and EXTERNAL records | where the constant is used: no page tells how far apart the records are. NEXT less START OF an item before it in the same record, or in one which it redefines, does not depend on that and has a value |
| A group with a table DEPENDING ON within another table, as a whole, with NOODOSLIDE | where a statement uses the group: it needs ODOSLIDE (GUID-C0AA0079) |
| Offsets behind COMP-1, COMP-2 or a pointer with SYNCHRONIZED and IBMCOMP | where the item is used: the pages tell that bytes can be added, not how many (HRLHLHCLANU941, HRLHLHCLANU944) |

## Known limits

- Unsettled, as the pages do not agree or do not say it: whether an external floating-point item can have a VALUE (HRLHLHPDF40R) or not (HRLHLHPDF40G). It is refused.
- A CONSTANT which is changed through a pointer (`SET P TO ADDRESS OF K`, DAT-576), or in one of [the places which run](#places-where-uses-does-not-tell-what-happens), is changed without a word: no page names the pointer, and the other places do not tell whether the item is changed.
- `PROCEDURE DIVISION RETURNING K` with a CONSTANT K of the Linkage Section runs: no page tells that the header gives K a value, and no statement can.
- A CONSTANT by its type which is changed through a part, `V(1:n)`, through a redefinition which is in a table, or through the address of a group with it, is changed without a word.
- Not yet: UTF-8 items, DYNAMIC LENGTH, ANY LENGTH, external floating-point items, pointers to events, monitors, mutexes and semaphores. They are refused.
- An older level of the dialect takes what later editions added to level 78, to USAGE and with CONSTANT; the rows with `MF:VC-2.1` say which.
- The rows of state `defect` in the table: valid entries which are refused, and entries which the pages forbid and which are executed.
- PROPERTY, CUSTOM-ATTRIBUTE, VOLATILE, the class forms of USAGE and the entries of classes are on the list of open forms.
