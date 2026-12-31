# ANY LENGTH: a parameter with the length of its argument (Micro Focus)

`01 P PIC X ANY LENGTH.` in the LINKAGE SECTION of a program has the length of the argument which a CALL gives it. Cases: [cases/mf-any-length.tsv](cases/mf-any-length.tsv); their programs: [probes/mf-any-length/programs.txt](probes/mf-any-length/programs.txt).

## Purpose and limits

- Micro Focus only. In a contained program from the release on which has the clause, in an outermost one from Visual COBOL and Enterprise Developer 5.0 on (HRLHLHPDF403).
- `run` and compiled programs. Java refuses such a program before it writes anything.
- A parameter `PIC X` of a program, named after USING of its header, BY REFERENCE. Not here, and refused by name: functions, methods, prototypes, the item after RETURNING or ENTRY, `PIC N`.

## Parts

| Part | What it does |
| --- | --- |
| `types.any-length` of the rule files, `Rules::any_length` in cobaltite-rules | where the dialect has the clause: `not-taken`, `contained`, `programs` |
| `any_length.rs`, a new file in `crates/cobaltite-ir/src` | what keeps an item from being such a parameter, the hidden count, the place, the gate of the statements, and the words of all refusals but those of a statement which has its own |
| `Program::any_lengths` in cobaltite-ir (new) | for each such parameter its number, its position in the source and the place of its count. **The one answer to "is this a parameter with ANY LENGTH"** for run, compiled programs and Java |
| `Argument::length` in cobaltite-ir (new) | how long the argument is, where its place does not say it. **The one answer for the argument** |
| `parameters_for`, `enter_program_at` of the interpreter; `call_found_to` of cobaltite-llvm, `cbl_any_length` of cobaltite-native (new) | put the length into the count |
| `crates/cobaltite-semantics/src/user_functions.rs` | the words for such an item as the argument of a function |
| `crates/cobaltite-semantics/src/layout.rs` | unchanged: the item has no layout. So check, lint and the graph say that its length is not known, and a constant from it is refused |

## Data and states

### The rule

`types.any-length`, an enum `AnyLength { NotTaken, Contained, Programs }`:

| File | Value | Page |
| --- | --- | --- |
| `common.toml` | `not-taken` | for the others no page was read for this |
| `MF.toml`, `[types]` | `contained` | HRLHLHPDF403 of 2.1 to 4.0; lrpdf4 of Net Express 4.0 |
| `MF.toml`, `[since."VC-5.0".types]` | `programs` | HRLHLHPDF403 of 5.0 and later |

`MF` without a version has `programs`. Before level 12 the grammar refuses the clause, whatever the rule says.

### The count

A hidden number of 8 bytes in the memory of the program, `Repr::Native` in the byte order of the rules, named `(length of P)`, starting as -1. Its range is in `Program::local`.

- So each activation has its own: a recursive program has its length again when the inner call came back (ANL-010, ANL-011). A count in WORKING-STORAGE would keep the length of the inner call.
- -1 is never read: every way into a program which gives no length is refused before (below). It is there so that a way which somebody forgets stops with the words of `statements::occurrences`, and does not show an empty item.

### The place

The `Place` of the item, from `Lowerer::storage_of`:

- `area`: `Area::Parameter(n)`, `address` 0, no subscripts, `kind` from `kind_of`, `item` the item;
- `size`: `MOST_UNBOUNDED`, 999,999,998, as a group with OCCURS UNBOUNDED;
- `cut`: `Cut { count: the hidden number, max: MOST_UNBOUNDED, min: 0, least: 0, is_point: false, stride: 1, is_inside: false, within: [] }`.

`range_at` of the interpreter and `within_with` of cobaltite-llvm shorten a place by its cut, whether it is a group or not. So LENGTH OF, FUNCTION LENGTH, a part, STRING, INSPECT and all others find the length of now without a change. A parameter which was not given is told before the count is read (`area_at`, `parameter`), so its LENGTH OF stops too (ANL-015, ANL-016).

**`Lowerer::layout` stays an error for the item.** Whoever goes by the layout and not by the place, and would take the greatest length for the size of a copy, is refused by that without a list.

### The length of an argument

`Argument` gets the field `length: ArgumentLength`:

| Value | When | The length is |
| --- | --- | --- |
| `OfPlace` | all others | that of `place` |
| `Of(Place)` | BY CONTENT, each item with a part, whatever its start and length are: `argument_of` makes the copy as long as the whole item, also for `A (2:3)` | that of this place, the sender of the copy (ANL-021, 026 to 029, 052 to 054) |
| `NotTold(String)` | below | not settled; the text says why and what to do |

`NotTold` is set in `argument_of` from the operand as it is written, before `with_length(…, Length::Passed)` and before `copied` take away what tells it, for BY REFERENCE and BY CONTENT:

1. The place varies in its own length, `cut` or `slides.size`, and it has no part, or a part without a length. Not an element of the table, not an item behind it, and not a part with a length: these have one length (ANL-124).
2. `Kind::Dbcs` in each of its forms, and the national kinds. Items of USAGE NATIONAL do not get here for Micro Focus (ANL-125).
   A group with something behind its table has one length under NOODOSLIDE, as it is "considered as always having the maximum number of occurrences" (HRLHLHPDF40F): `slides` gives it no `cut`, and it is passed with that length (ANL-059). With ODOSLIDE its length varies in `slides.size` (ANL-128). A group which ends with its table varies under both (ANL-120).
3. Its bytes are not told: the conditions at the start of `Lowerer::length` (an address, a RETURN-CODE). They become one function, `untold_length(&Place) -> Option<String>`, which both ask.
4. In `delimited_argument` of a call prototype: the copy has x"00" behind it, and no page tells whether that counts.

### Beside the size of a parameter

`any_lengths` says which parameters take the length of the argument, and where it goes. How many bytes a parameter is described with is another question: where the IR has that (`parameter_sizes`, for the marks of READ of the mainframe dialects), such a parameter has no layout and so `None`. The two do not meet in one program, as `types.any-length` is `not-taken` for these dialects.

## Steps

### While a program is lowered

1. In the loop over the records in `storage`, right after the place of a parameter is known and before `item.layout` is asked: an item of LINKAGE with `anyLengthClause` which is a parameter (`number.is_some()`) or the returning item goes to `any_length_parameter`.
2. That asks for the first of these which holds, in this order. Each fails the item once, at its entry, and the loop goes on with the next item:

   | No. | Condition | Rows |
   | --- | --- | --- |
   | 1 | the rule is `not-taken` | ANL-134 |
   | 2 | the unit is a function or a method | MUF-062 |
   | 3 | the level is not 01; a clause other than PICTURE and USAGE; the PICTURE is not the one letter X or N | ANL-070, 071, 073 to 075, 083, 084 |
   | 4 | the letter is N | ANL-072 |
   | 5 | the program is not in another one and the rule is `contained` | ANL-060, DAT-352 |
   | 6 | it is BY VALUE; it is the item of RETURNING, also as the first parameter with the convention 1024; an ENTRY statement names it (`entry_names`), also beside the header | ANL-076 to 079 |
   | 7 | the program is one for CICS (`cics_area`) | ANL-110 |
   | 8 | its address is used or moved (`is_addressed`, `is_moved_with_others`), or links are kept (`keeps_all_links`, `keeps_links_at_entries`): it would be a based record | ANL-100 to 102 |

3. Otherwise the count is made (`counter`), its range goes to `local`, its first value -1 to `values`, from which `memory` is made, the item goes to `records` and to `any_lengths`.
4. An item of LINKAGE which redefines such an item is refused at its own entry (ANL-082).
5. An item with the clause which is no parameter is left alone, as every item of LINKAGE without storage: unused, the program runs (ANL-081).

`without_storage` gives, for an item with the clause, the error of step 2 again, with its position and its words, or, if there is none, that it is not in the header (ANL-080). `fail` keeps the same error once. So each program has one message for the item, and `nor is it a parameter` is not said of a parameter.

### At a statement: the gate

`storage_of` makes the place only where the statement around the name can use it. The statement is the nearest node `statement` above the name; no list is kept while lowering. The statements which can:

MOVE, DISPLAY, EXHIBIT, ACCEPT, ADD, SUBTRACT, MULTIPLY, DIVIDE, COMPUTE, IF, EVALUATE, PERFORM, SEARCH, SET, INITIALIZE, STRING, UNSTRING, INSPECT, READ, WRITE, REWRITE, RELEASE, RETURN.

- In every other statement, and outside of one (`ASSIGN TO P`), it is refused: `P, ANY LENGTH, in <the verb, two words for EXEC, XML and JSON>` or `outside of a statement`. A new statement is refused until somebody adds it with its row.
- In CALL the words depend on where the name stands: below `arg` and in RETURNING or GIVING those of the page, also for a part (ANL-090 to 093, 096); in LENGTH OF as an argument ANL-094; else ANL-095.

Within a statement of the list:

| Where | What | Row |
| --- | --- | --- |
| `fields_of` in `screens.rs`, before the comparison with `MAX_SIZE`, also for a part | refused | ANL-103, 104 |
| `initialize` in `strings.rs`, in the loop over its items, before `initialized`: without a phrase | one `Step::Constant` with SPACE to the place, and neither `initialized` nor `initial`, which work with the layout | ANL-042 |
| `initialize`: with FILLER, VALUE, REPLACING or DEFAULT | refused | ANL-106 |
| `bytes_held` in `held.rs`, which then gives a `Result` | refused, unless the place has a part whose length is a number | ANL-107 |
| `hold_every`, `result_for`, `item_held` | an internal error with the same words: no program was found which reaches them, as the item is no table and no number, and a MOVE of a function to several receivers finds each in its turn in one operation | |
| `perform_with_arguments`: BY REFERENCE and BY CONTENT to a section | refused: `P, ANY LENGTH, passed to a section`; BY VALUE it is a MOVE | ANL-050, 051 |
| `unless_empty`, `zero_length_false` in `conditions.rs` | the item counts as one which can have the length 0; for ZEROLENGTHFALSE only against a figurative constant, as the page names groups for the other pair | ANL-024, 025 |
| `functions.rs`, the refusal of a group with OCCURS UNBOUNDED | not for this item: it is no group | ANL-043 |

### At the CALL

1. `refused_calls` in `conventions.rs`, before the run: where a CALL by a literal finds one program, or every reading of its name does, and parameter `i` of it is in `any_lengths` and argument `i`, after `returning_first` and `taken`, is `NotTold`, the CALL is refused with the text.
2. `passed_as` in `calls.rs` asks the same with the same function, `not_told_for(called, i, argument)`, for a name in an item and a pointer: when the CALL is executed, before the program is entered (ANL-122). An argument which is OMITTED has no length to ask for.
3. **run**: `argument_range` gives the start, the end of the storage and the own length, which it has already. `parameters_for` keeps in `pending_lengths` the length of each argument whose parameter is in `any_lengths`; for `Of(place)` that of this place. `enter_program_at` takes them, as `pending_nulls`, and writes them after the frame is pushed, at `local` plus the address of the count: `activation` and `load` have put the first values there before. `enter_program`, the way of the run-time system, clears them.
4. **compiled**: `argument` gives the own length as a third value, through the same `phi` as the other two; for `Of(place)` it is that of this place, found right after the argument.
   In neither way is `Of(place)` looked at for a program without such a parameter. In `call_found_to`, after `enter_program(id)`, which contains `cbl_activation`, and before the function is called: for each entry of `any_lengths` whose number is below the number of arguments, `call void @cbl_any_length(ptr %ctx, i32 id, ptr @m<id>, i64 address, i1 is_little, i64 length)`. It writes at `cbl_local(ctx, id, memory)`. The convention of the functions `@p<id>` does not change: `%lens` stays the distance to the end of the storage.

An entry point whose USING does not name the item gives it OMITTED (`taken`), so it was not given there, and has its length again at the next CALL of the program (ANL-057, ANL-058).

The number of a parameter is that of `Program::parameters`, so fewer and more arguments, USING with one name twice and the convention 1024 need nothing of their own (ANL-013, ANL-020).

### Ways into a program without a length

| Way | What happens |
| --- | --- |
| The first program of the run | refused before the run, beside `returned_by_header`: in `start` of the interpreter and in cobaltite-llvm where `first_starts` is set. Java refuses the item, and `check --for`, which does not know which program starts, says nothing: `S has the parameter P with ANY LENGTH, so it has to be called by another program` (ANL-063). Also with `parm`, `parameters` and the command line, whose text comes from no COBOL program |
| `"invoke"` of an entryCallback | `check_called_by_system` asks it first (ANL-064) |
| A service of OpenTP1 | `run_service` asks the same function, `called_by_system(program, what)`, before `enter_program` (ANL-065) |
| CICS: LINK, XCTL, the first program | step 2, No. 7 |
| IMS: `ENTRY 'DLITCBL' USING` | step 2, No. 6 |
| Declaratives, the test runner | give no parameters |

### Java

In the loop of `lib.rs` which refuses OCCURS UNBOUNDED for INVOKE: for each entry of `any_lengths` an error at its position, `not supported in Java: P, whose length is that of the argument (ANY LENGTH); run and compile have it`. Nothing is written.

## Decisions

- **The length is that of the argument, not of its storage**: "where n is the length of the corresponding argument" (HRLHLHPDF403). A MOVE to P leaves what is behind the argument as it was (ANL-001).
- **In bytes for a group and for a number of any usage**: P is `PIC X`, and LENGTH gives the bytes of all of these (HRLHLHPDF70O of 2.1). A numeric literal has the 4 bytes in which it is passed (HRLHLHPDF804).
- **BY CONTENT the copy has the length of the argument** (HRLHLHDPF602).
- **One argument for two such parameters, and arguments which overlap**: each parameter has the length of its own argument. A MOVE from one to the other is the point URR061, as for two parameters `PIC X(n)`: `Operation::Shares` finds the places with the lengths of now (ANL-055, ANL-056).
- **ACCEPT FROM ENVIRONMENT without the variable** leaves the item undefined (HRLHLHPDF801). The marks are put on the range which the place has at the statement, so on the characters of now and not on what is behind the argument; a use of them ends the run as for `PIC X(n)` (ANL-066, ANL-067).
- **A length of 0 is one** (HRLHLHPDF403). It comes from a part with SSRANGE"3" (ANL-018).
- **A part behind the argument** is that of [a LINKAGE item](mf-linkage-parts.md): in the storage there without a check, refused with SSRANGE"2" (ANL-036, 037).
- **An argument with OCCURS DEPENDING ON is refused**: the page speaks of one length, and this argument has two, the occurrences there are and the most. The pages tell the most only for content and returned items (HRLHLHDPF602, HRLHLHPDF620S007).
- **The outermost program needs no prototype from 5.0 on**: "can only be used where COBOL calls COBOL in an outer-most program, which can be a sub-program" (HRLHLHPDF403). All programs of a run are COBOL and are translated together, so the CALL knows the length.
- **PICTURE X(1) is refused**: the character-string "must be one instance of the picture symbols" (HRLHLHPDF403).
- Ruled out: a layout of 1 or 999,999,998 bytes in the semantics, as check would tell of values which are cut and `78 L VALUE LENGTH OF P` would get a number; a new array beside `%lens`, as every way into a program would have to give it.

## Check, lint and graph

- As the argument of a function of the user the item is refused by check, as every wrong argument is. In `user_functions.rs`, before `has_same_definition` is asked: an argument BY REFERENCE with `anyLengthClause` for a parameter without it says so, instead of comparing `PIC X` with `PIC X` (ANL-126, `check.functions.argument`).
- Otherwise plain `check` and `lint` say nothing about the item (ANL-131). `check --for` says what the ways refuse (ANL-133).
- The graph has the item with `unknown: ["layout"]` and without a length, and `linkage-memory` at a part of it (ANL-132). It does not depend on the statement or the argument: the rows with a program say `yes` for the graph of the program as a whole.

## Refusals

The words of each are in its row. They come in this order: the descriptions and the statements of all programs, the first program, the calls by a literal, and then the run. Nothing is executed before the first three.

No level of the policy accepts any of them. Two kinds have other beginnings: what a page forbids says `P cannot have ANY LENGTH` or `cannot be passed on by CALL` with the page; what is not built says `not supported` and `which Cobaltite does not take yet`.

## Programs which change

- None which runs today stops: each program with such a parameter is refused in all three ways, whether it uses the item or not.
- The words of DAT-260, 261, 263, 352 and 353 change. DAT-260 and 353 run in `run` and compiled; DAT-262 stays, as the layout tells it.
- A program with such a parameter has a part of its memory for each call. If it is RECURSIVE, each inner call takes as many bytes as the program has data, as with LOCAL-STORAGE.

## Order with the reach of a CALL

[The bytes after an argument which a CALL uses](unknown-contents.md) (`parameter_sizes`, `reach_behind`, for the mainframe dialects) is coded first, and this on top of it. It changes the same three functions. Look at each again then:

| Function | What it has by then | What has to hold for this page |
| --- | --- | --- |
| `arguments_for` (`entries.rs`) | asks for the bytes behind each argument at its end, for both of its results | `parameters_for`, which it calls, still fills `pending_lengths` before; an error in the question leaves none of them for the next CALL: `enter_program_at` takes them, and `parameters_for` starts with an empty list |
| `parameters_for`, `argument_range` (interpreter, cobaltite-llvm) | their ranges go to the end of the record and are used for the question | the own length is one more value, and the range stays what it is |
| `call_found_to` (`emit.rs`) | asks between the loop over `taken.asks` and `cbl_eib_arguments` | `cbl_any_length` comes after `enter_program(id)`, so behind the question; the loop over the arguments keeps the own length of each beside pointer and length |

`parameter_sizes` is `None` for such a parameter, as it has no layout: that needs no code, but its test gets a parameter with ANY LENGTH.

## Tests

- The rows with a program are in `apps/cobaltite-cli/tests/any_length_cases.txt` beside `apps/cobaltite-cli/tests/data_cases.txt`, run by `data_cases.rs::any_length_cases` with `each_in_every_way`, with an entry in `TABLES` and `apps/cobaltite-cli/tests/data_cases.rs::any_length_cases` in their `test` column; rows with a program of their own name that test in the `test` column. ANL-081 is the case from which the Java runtime is compiled: its item is not in USING, so it is not a parameter with ANY LENGTH and Java executes it too (`java yes`, `check yes`, `graph yes` with `--- items`). Every row whose program has such a parameter is refused by Java, so `java` is `no` with the words of Java behind `--- not yet (java)`; `check` is `no` for a program that runs (status 0 or 3) and `yes` for one refused before the run, except ANL-063 where `check --for` is silent (`n/a`); ANL-064 runs until the INVOKE of the entryCallback (status 3) and its `check` is `no`. ANL-023 has `compiled no` with `--- not yet (compiled) the omitted-argument condition (HRLHLHPDF60L)`. A state is `defect` when a mark is no, `ok` for ANL-081, `refused` for rows tested elsewhere.
- With another input or several files, each a test of its own in `apps/cobaltite-cli/tests/data_cases.rs`: ANL-022, 049, 131 to 135. ANL-065 in `apps/cobaltite-cli/tests/opentp1.rs`. ANL-132 in `apps/cobaltite-cli/tests/graph.rs`.
- Added at the code review: ANL-141 to ANL-146 (ADDRESS OF a part, an ODO group and a DBCS item, BY REFERENCE and BY CONTENT, as the pointer of its own size, not the length of the target); ANL-136 (a name outside of a statement, as `ASSIGN TO P`, refused by the gate), ANL-137 (an argument whose bytes are not told, a pointer without a platform, refused as `NotTold`), ANL-138 (the point `UDT060` accepted as `unguaranteed`), and ANL-139 and ANL-140 (the point `URR061` accepted as `unguaranteed` for two such parameters which share storage).
- `crates/cobaltite-rules/tests/files.rs` and the dump of the options have the new rule, with the value of each dialect and of `MF:VC-4.0` and `MF:VC-5.0`.
- ANL-135: a program takes less than 200 MB, asked of the length of `Program::memory` in a test of cobaltite-ir, which needs no measurement of the process.

## Docs which tell of it

- A new page `any-length.md` in `docs/using` (en, zh, ja), linked from `docs/README.md`: who can use it, an example which runs (ANL-001), what is refused and what to write instead, and that OCCURS UNBOUNDED with the length as one more argument does it from 3.0 on, and in Java. A test runs its examples, as `file_cases.rs` does for `occurs-unbounded.md`.
- `docs/dialects/compatibility/README.md`, "Not yet: `ANY LENGTH`", and its table of compiled programs and of Java; `docs/execution/semantic-rules.md`: `types.any-length`; the Known limits of [data-descriptions.md](data-descriptions.md).
- They stay true: `execution.md` on prototypes with ANY LENGTH, [mf-user-functions.md](mf-user-functions.md), the row MUF-062.
- The question of UDT060 names a group; it gets "or a parameter with ANY LENGTH" in `unspecified/data.toml` and what is written from it.

## Known limits

- Not yet: Java; functions; `PIC N`; the item after ENTRY and after RETURNING; its address; the screen; EXEC SQL, CICS, XML and JSON.
- Not yet: that `check` without `--for` tells what the pages forbid.
- Not settled: an argument with OCCURS DEPENDING ON, and one with DBCS characters. Both are refused.
