# ADDRESS OF PROGRAM of Micro Focus

Cases: [cases/mf-program-address.tsv](cases/mf-program-address.tsv). `SET … TO ENTRY`, which is another statement with another result, and `CALL` are in [calls.md](calls.md).

## Purpose and limits

`ADDRESS [OF] PROGRAM name` is a value of class pointer, category program-pointer: the address of the outermost program with that externalized name, or NULL if there is none (HRLHLHCLANU045F012 of Enterprise Developer 2.1). It is executed for Micro Focus, from level 12 of the dialect on, in two places:

- as the sending operand of `SET`;
- as an operand of a relation condition with `=` or `NOT =`: `IF`, `PERFORM … UNTIL`, `SEARCH … WHEN`, `EVALUATE TRUE WHEN`, abbreviated conditions.

It differs from `SET … TO ENTRY "S"` in three points:

| | `TO ENTRY` (HRLHLHPDFC03) | `ADDRESS OF PROGRAM` (HRLHLHCLANU045F012) |
| --- | --- | --- |
| No program has the name | the address of an error procedure, not NULL | NULL |
| The name of an `ENTRY` statement | the entry point | not looked for: NULL |
| The name of a contained program | refused where it is executed | no externalized name (HRLHLHCLANU005): not looked for |

If both find the same separate program, the two addresses are equal (PGA-009).

Everything else stays refused before the run: see "Known limits".

## Where the code is

Paths are below `crates/`, unless they begin with `apps/`. The lines are those of the tree without the form; whoever writes the code removes this section.

| Place | What it does without the form |
| --- | --- |
| `cobaltite-grammars/kg/Cobol.kg:10413` | Parses the form at every level of MF, and goes on parsing it with another mark. The other two alternatives are not marked for MF |
| `cobaltite-ir/src/pointers.rs:206` `address_of` | Refuses it: `is_plain` knows only `ADDRESS`, `OF`, `IN` and an identifier. This is the only refusal of every form which reaches it |
| `cobaltite-ir/src/pointers.rs:77` `with_address` | Takes the item with the name of the program for one whose own address is taken |
| `cobaltite-ir/src/pointers.rs:242` `pointer_target` | Takes the form for `ADDRESS OF item`, so a receiver is refused with words which do not fit |
| `cobaltite-ir/src/operands.rs:886` | The way of every operand to `address_of`: `SET`, conditions and arguments |
| `cobaltite-ir/src/conditions.rs:1498` `before_net_express_4` | The model for the refusal of a level: conditions which came with level 12 are parsed at every level and refused in lowering. It asks the field `omitted_and_instance_conditions` (`cobaltite-rules/src/of_dialect.rs:162`), which is about those alone |
| `cobaltite-ir/src/pointers.rs:281` `entry_address` | `TO ENTRY`: the name, `MAPNAME`, `TRUNCCALLNAME`. The model for step 2 |
| `cobaltite-ir/src/calls.rs:1357` `value_argument` | Passes any address, so it would pass the form too. `passed_pointer` (1248) and `GIVING` (`cobaltite-ir/src/statements.rs:2731`) refuse what they do not name |
| `cobaltite-ir/src/checks.rs:103, 455`, `cobaltite-ir/src/show.rs:600`, `cobaltite-ir/src/pointers.rs:106`, `cobaltite-java/src/data.rs:343`, `cobaltite-java/src/nest.rs:562`, `cobaltite-java/src/pointers.rs:208`, `cobaltite-interp/src/pointers.rs:154`, `cobaltite-llvm/src/emit.rs:1510` | Exhaustive matches on `Address`: the compiler names them |
| `cobaltite-ir/src/programs.rs:151`, `cobaltite-ir/src/conventions.rs:164`, `cobaltite-java/src/calls.rs:346, 2727, 2760` | Look for `Address::Program` in `Operation::Point` alone, not in conditions, and with a `_` arm: the compiler does **not** name them |
| `cobaltite-ir/src/hostfd.rs:394` `condition_files`, `cobaltite-ir/src/hostfd.rs:605` `refuse_condition_addresses` | Drop every address but `Of` and `In` with `_`. For a name in the record of a closed file `UFI039` would not be asked in a condition; `SET` asks it, as `TO ENTRY` (tried). The compiler does **not** name them |
| `cobaltite-ir/src/hostfd.rs:441`, `cobaltite-ir/src/unknown.rs:185`, `cobaltite-java/src/data.rs:359`, `cobaltite-java/src/pointers.rs:479`, `cobaltite-java/src/missing.rs:434`, `cobaltite-java/src/sharing.rs:516` | Also with a `_` or `if let` for the other addresses. Right as they are: the form reads the item with the name, as `TO ENTRY`, and takes no address of it |
| `cobaltite-ir/src/programs.rs:206` `is_shared_by_as`, `cobaltite-java/src/calls.rs:432` `names_shared`, which `as_called` (1280) asks | Look for several programs from the place of the statement: a contained S hides two separate ones |
| `cobaltite-runtime/src/programs.rs:107` `find_program` | Looks in the program itself and those around it first. No function looks for outermost programs alone |
| `cobaltite-interp/src/pointers.rs:278`, `cobaltite-native/src/pointers.rs:265` | The search of `TO ENTRY` in the run |
| `cobaltite-java/src/calls.rs:1375` `program_address` | The same in Java. For a name in an item it writes a `switch` in lines before the statement |
| `cobaltite-semantics/src/calls.rs:1396` `addressed` | Finds the node `entry` of a `setStatement` alone, so `CAL003` tells nothing of the form |
| `cobaltite-semantics/src/uses.rs:1181` | A name below `addressOf` is `Any`: read or given a value |
| `cobaltite-description/src/services.rs:33` `is_routine` | Knows the routines of the run-time system. It is private, and nothing asks it for an address |

No place warns of a program which is only not given: `missing_routines` (`cobaltite-ir/src/programs.rs:134`) tells of routines of the library alone.

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `Cobol.kg`, `addressOf` | `%only(MF)` of the form becomes `%only(MF>=12)`. A mark does not change what is parsed: only `--strict` warns by it | check with `--strict` |
| `cobaltite-rules`: field `address_of_program` of `OfDialect`, `address-of-program` in `dialects/*.toml` | Whether the dialect has the form: false where `omitted-and-instance-conditions` is false (MF up to level 11), else true | lowering |
| `cobaltite-semantics`, `syntax.rs`: `is_program_address(node)` | Whether a node is `addressOf` with a token `PROGRAM` of its own. The only place which tells the form from `ADDRESS OF item` | lowering, uses, calls |
| `cobaltite-ir`: `Address::Outermost(Operand)` | The value, beside `Address::Program(Operand)`, which stays that of `TO ENTRY`. The operand is a text or an item | run, compiled, Java |
| `cobaltite-runtime`, `programs.rs`: `outermost_programs` | **The one search**: all outermost programs which have the name. It is the outer-only search of `look` | run, compiled, Java, warnings |
| `cobaltite-ir`, `programs.rs`: `program_addresses` | **The one walk** over all `Program` and `Outermost` addresses of a program, in statements and in conditions | warnings, `shared_names`, Java |
| `cobaltite-ir`, `programs.rs`: `missing_programs` | The literals for which no program was given | run, compile, java, `check --for` |
| `cobaltite-rules`, `unspecified.rs`: `tell`, `take_told`; `Cobol.noted` in Java | The warning where a name in an item gives NULL, by the way which the points reached in a run take | run, compiled; Java |
| `cobaltite-description`, `services.rs`: `no_address(name)` | The refusal for a routine of the run-time system | run, compiled, Java |

Signatures:

- `outermost_programs<P: Named>(programs: &[P], name: &Pointed, reading: Reading) -> Vec<usize>`: of the programs with `parent()` none and `is_program()`, all which have that name by the reading: `name_in_capitals()` for an open program with `InCapitals`, else `name()`. The comparison follows `folds_program` of `Pointed { name, folds_program }`: if it is true, the stored name of a program of a file with `lower-case` is put in capitals first; if not, it is compared as it is stored. The `Pointed` is one that `pointed(name, true)` gave, which is how `SET … TO ENTRY` takes it, not `referenced`, that of a `CALL`. It has no `current`, as the place of the statement does not matter. `look` calls it for `By::Address`, once for each reading, and with `lower-case` for each of the two entries of `pointed`.
- `outermost_program` is short for `look` with `By::Address`, and in the run `judge` behind it: none, the one, or `several_programs(name)`. Before the run, `look` alone is asked, and what the halves say is in "Letters of the name".
- A wrapper in `cobaltite-ir` takes the program of the statement for its rules and gives nothing where `is_before_programs` says that the library is before the programs, as `programs_named` does.
- Who uses the list, and who the one:

| Function | Asks |
| --- | --- |
| the run (interpreter, `cobaltite-native`), a text in Java, `missing_routines`, `missing_programs` | `outermost_program` |
| `shared_names` for `Outermost` | `outermost_program` for its `Err`, and `is_outermost_shared_by_as` for `is_by_as` |
| `is_outermost_shared_by_as(programs, current, name, is_dynamic)` in `cobaltite-ir`: the rule of `is_shared_by_as` (more than one, not copies of one program, and fewer than two among `WithoutAs`), over the list. Both functions share one body, which gets the search. The name stays `&str`; the search for this form takes the first entry of `pointed`, as `shared_names` skips a name for which the two differ | `outermost_programs`, twice |
| `World::outermost_shared()` in Java: the names of outermost programs for which the list has more than one, each once, with `true` for "not in others" | `outermost_programs`, with each stored name as a `Pointed` whose `folds_program` is false |
| `as_called` in Java | gets the shared names as a parameter instead of asking `names_shared(self.id)`: the callers there are give `names_shared(self.id)`, this form `outermost_shared()` |

- `tell(id: &'static str, text: String)` beside `note`, and `take_told() -> Vec<(&'static str, String, u64)>` beside `take_reached`: what is told is counted by its id **and its text**. `note` counts by the code alone, so a second name would be lost there, and its notices have a class and a level, which this has not. `tell` sets `ANY_REACHED` too.
- `Notices<P>` gets a second list, `told`, with id, text, position and count. `place` and `begin` of `cobaltite-interp/src/unspecified.rs` take `take_told` where they take `take_reached`, so the first position is that of the statement.
- `program_addresses(p: &Program) -> Vec<(&Address, &Position)>`: from `Operation::Point { at }` with the position of the operation, and from the condition of `End::Branch`, through `Not`, `And`, `Or` and `Observed`, both sides of `Condition::Addresses`. The position of an address in a condition is that of the innermost `Observed` around it, or else `end_position` of the block.
- `no_address(name: &str) -> Option<String>`: `None` if `is_routine(name)` is false.

## Data and states

- An address is a number of `Addresses<Callable>`. A program which is found has `Callable::Program(id)`, the same number as with `TO ENTRY`. An answer of `[[calls]]` has `Callable::Described(name)`. NULL is 0. `Callable::Unavailable` and `Callable::Entry` never come from this form.
- `CANCEL` takes the address away as it does now (`cancelled`): a `CALL` of the pointer ends the run (HRLHLHPDF804), and a new `SET` gives a new address.

## Letters of the name

Which program a name stands for by its letters, and whether a statement may go on where the pages stand against each other (`UCA082`), is the subject of the page `mf-names-of-programs.md`, with the rows from CALLS-1280 on. This form is coded after it, takes its functions and has no rule of its own:

- **`By::Address`** is the value for this form: `pointed` gives the names to compare, and `look` asks `outermost_programs` alone, no contained program and no entry point.
- **`judge`** gets `goes_on` true, as for `By::Entry`. The form never settles a reading.
- **Letters count without `CASE` too**, where `FOLD-CALL-NAME` is `"LOWER"`: `pointed` gives two names there, and that page says what follows: a name which both ways find, `"sub"` of a program `sub`, gives its address (PGA-106); one which only one of them finds, `"SUB"`, stops the run with `UCA082`, without a warning about NULL (PGA-107); one which neither finds, `"NOWHERE"`, gives NULL with its warning, as without the directive.
- **`shared_names`, `missing_routines`, `missing_programs`** follow the section "What asks before the run" of that page: a name which either half finds is there, and where the halves differ `shared_names` says nothing.
- **`check --for`** warns with `run.program.letters` as of a `SET … TO ENTRY`. It takes the addresses of this form from `program_addresses`, so conditions are in it.
- **NULL by a settled reading.** A literal which only the other half finds had no warning before the run, as it is there by one reading. When the run gives NULL for it, it is told as a name in an item is (R7, PGA-102).

Where this page says "`outermost_program`" in the run, it is `look` and `judge` with `By::Address`.

## Steps

### Before the run

1. **Parse.** The form is parsed for MF at every level. With `--strict`, a level below 12 gets the warning of the mark.
2. **Lower a value.** `address_of` asks `is_program_address` right after `needs_pointers` and before `only(node)`. If it is the form:
   1. Rules other than those of Micro Focus: `unsupported(node)`, as today.
   2. A level of Micro Focus below 12: refused. `before_net_express_4` gets the field to ask and the page to name as parameters, so that its sentence stays one; it takes the level for the text from `mf_level()`.
   3. The name resolves to a program prototype of the REPOSITORY (`Definition::Other` of kind `program`): refused, not yet.
   4. `name_of_program`, which refuses an item that is not alphanumeric; a name which is not declared is told as everywhere.
   5. `is_no_cut_program(…, "ADDRESS OF PROGRAM", …)`, then `not_cut(…, "ADDRESS OF PROGRAM")`.
   6. `Address::Outermost(name)`.
3. **Lower a receiver.** `pointer_target` asks `is_program_address` first. For Micro Focus it refuses the form: below level 12 with the words of the level, else as a receiver. `run` with `--dialect MF:NE-3.1` or `MF:NE-4.0` needs `--rules MF`, as the storage rules of these releases are not known.
4. **Types.** `is_of_program` gives `Some(true)` for `Outermost`, so `point` and `compared_addresses` refuse a pointer to data with the words they have.
5. **Arguments.** `value_argument` gets a line of its own which refuses `Outermost` with `unsupported(node)`, before it asks for the kind of address. The other ways refuse it already.
6. **Uses.** `with_address` skips the form. `shared_names` takes the addresses from `program_addresses`; for `Outermost` it asks as the table above has it, with `is_of_entries` and `is_contained` false. If the programs share the name only because of AS, also behind a contained program of that name, `refused_calls` refuses the program, as it does for `TO ENTRY`.
7. **HOSTFD.** In `condition_files` an address `Program` or `Outermost` with an item gives the place of the item, so `UFI039` is asked before the condition. In `refuse_condition_addresses` both are skipped by name, without `_`, as the pointer keeps no address in the record.
8. **Warnings**, before the first statement, after all refusals, each place once:
   - `missing_routines` takes the addresses from `program_addresses`, with the words `ADDRESS OF PROGRAM` for `Outermost`. For `Outermost`, `is_there` is `outermost_program` alone, not `find_entry`.
   - `missing_programs(programs, is_answered)`: each `Outermost` of a text for which `outermost_program` is `Ok(None)`, `is_answered` is false, and which is no routine of the library (`libraries::warned` is `None`). The caller leaves out the names of `no_address`, as `cobaltite-ir` does not depend on `cobaltite-description`. Its id is new in `ids.rs`: `RUN_NOT_GIVEN`, `run.program.not-given`.
   - `run`, `compile` and `test` tell it in `warn_of_library`; `java` at the same place, where `is_elsewhere` must not count the names of `ENTRY` for this form; `check --for` beside `shared_names`.
   - A name in an item is not known before the run: it is told when it has given NULL (R7).

### In the run

Where the statement or the condition gets to the operand, and not before: `AND` and `OR` which are decided do not look the name up, and a loop looks it up in each round. The order:

- **R1.** Read the name with `name_of_program`, as `TO ENTRY`. A wrong subscript, a parameter without an argument and a record of a closed file (`UFI039`) end the run here.
- **R2.** `outermost_program` (`look` and `judge`). Several, or a point: the run ends with that text. One: `called_as`, then `of_program(Callable::Program(id))`. Done.
- **R3.** None, and the name is in an item: `number_for_letter(…, "ADDRESS OF PROGRAM")`.
- **R4.** The description of the input answers the name (`is_described`): `Callable::Described`. Done.
- **R5.** `lacks_routine(…, "ADDRESS OF PROGRAM")`: the run ends with its text.
- **R6.** `no_address(name)`: the run ends with its text.
- **R7.** 0, which is NULL. `tell(RUN_NOT_GIVEN, text)` if the name is in an item, or if it is a literal which one half of `look` finds. Any other literal was told before the run and is not told again.

The interpreter does this in a function `address_of_outermost` beside `address_of_program`. Compiled programs call a new function of the run-time library, `cbl_outermost_address`, with the parameters of `cbl_program_address` and the same steps; `emit.rs` declares it, and passes for `Outermost` what it passes for `Program`.

### Where the warning of the run is told

At the end of the run, once for each text, that is each operand and name, with the count, after what the program wrote. The points reached in a run are told in the same way, also after a run which failed.

| | Without `--json` | With `--json` |
| --- | --- | --- |
| `run` | standard error: `warning: <text> (reached <n> times)`, after the lines of the points | in `diagnostics`: severity `warning`, kind `uncertain`, ID `run.program.not-given`, `text` without the count, `position` of the statement which gave NULL first; not in `unspecified`, which is for points |
| `test` | the same, after the test case | the same, in `diagnostics` of the document |
| compiled program | the same, in `exit` of `cobaltite-native/src/described.rs` beside `take_reached` | there is none |
| Java | the same, by `Cobol.noted(text)`, which counts by the text | there is none |

The warning of a literal has the same kind and ID, with its position, and comes before the first statement. In `run` and `test` both go through `Sink::warning`.

### In Java

`pointer_value` calls a new `outermost_address(name, in_condition)`. All programs translated together are the programs of the run.

- **A text.** R2, R5, R6 and R7 are decided in the translation: `Cobol.Addresses.ofProgram(class)`, or `0L`. Where the run ends (several programs, a routine), a `SET` uses `may_end_here` and `0L`. Where the halves of `look` differ, the statement gets the code which that page has for `SET … TO ENTRY` (`Cobol.Letters`), and `Cobol.noted(text)` with `0L` where the settled reading finds nothing.
- **An item, in `SET`.** A `switch` as in `program_address`, with `as_called` over the outermost programs whose names are not shared, instead of `seen_from`, and with `outermost_shared()`: one `case` for each, `case_of_several` for the shared names, so that no name has two, and in `default` `refuses_routine`, then the routines of the run-time system, then `Cobol.noted(text)` with the text of R7, and `0L`. The names of the latter are written into `CobolLibrary.java` from the Rust list when the source is made, as `library()` does with the routines of the libraries, so that there is one list. No `case` for entry points and contained programs.
- **In a condition** the lines of a `switch` or `throw` would be executed once before the statement, also where the condition is not reached. So an item, and a text at which the run would end or whose halves of `look` differ, are refused by the translation, not yet. `addresses_test` tells `outermost_address` that it is in a condition.
- **A contained program hides the name.** `CALL P` in Java finds the program among those which the caller sees by name (`seen_from`), and an outermost program behind a contained one of that name is not there. So the address of such a program is refused: a text by the translation, an item where it is executed (a `throw` in its `case`). The test: `seen_from(self.id)` does not have the program which `outermost_program` found. A name which several outermost programs have ends the run as such, before this is asked.
- `has_program_addresses` asks `program_addresses`, so that `CANCEL` forgets the addresses. `has_address`, which is about entry points, and `program_names` do not take `Outermost`.

### Check, lint and graph

- `Addressed` gets a field `statement: &'static str`, `SET ... TO ENTRY` or `ADDRESS OF PROGRAM`, which `findings` gives to `lacking`. `addressed` also looks for `is_program_address` everywhere in the statement of a step, but not in the statements within it, which are steps themselves. So `CAL003` tells of a routine in `SET` and in conditions, once for each place.
- In `decided` of `uses.rs`, a name below an `addressOf` which `is_program_address` is `Read`, asked directly after `within` is defined. So `DAT003` finds a name which never gets a value, and `uses` has it as used, not as set.
- The graph promises no edge: a `CALL` of the pointer has `unknown: call-target`, as after `TO ENTRY`.

## Decisions

- **A variant of its own in the IR**, not a mark at `Address::Program`: each exhaustive match has to say what it does, and the `_` arms are in the list above. Ruled out: the search of `TO ENTRY` with another end, as it finds contained programs and entry points.
- **NULL for a program which is not given, with a warning.** The page asks for NULL "if the runtime system cannot locate the program". That a file was not given is not seen in a run which goes on by the other branch. So a literal is told before the first statement, and a name in an item when the run has given NULL for it. It is told at the end with its count, as everything reached in a run is, so a loop which looks for one program many times has one line, and `--json` has its position. Ruled out: writing it at the statement, which would be a second way beside that one, and would stand between the lines of the program.
- **`CALL` takes a pointer which has this address.** HRLHLHPDF804 is against it: the address of a COBOL program "must originally have been derived from a SET statement with an ENTRY phrase". HRLHLHPDF40Q decides: an item of USAGE PROGRAM-POINTER is "also called a program-pointer and a procedure-pointer", and has the address of a program which is not nested and is identified by the program-name of its PROGRAM-ID, which is what this form gives. It is the same address as that of `TO ENTRY`, so nothing could tell the two at the `CALL`. The sentence of HRLHLHPDF804 is in the books which do not have this form yet, as Net Express 3.0 and 3.1, and was not changed when the form came. Its other half counts: no `CANCEL` since, and not NULL.
- **A routine which Cobaltite does not have is not NULL.** The run-time system of the page would locate it, so NULL would be a wrong value. The run ends there, as for `TO ENTRY`. It is a choice of ours, and so is the end at a routine of the run-time system, such as `MQCONN`: a pointer cannot call it.
- **From level 12.** The page is in Net Express 4.0, Server Express 4.0 and Mainframe Express 3.0, and not in Object COBOL 4.1, Net Express 3.0 and 3.1, and Server Express 1.0 to 2.2.

## Refusals

The lines with "in the run" end it where the operand is reached. All others are before the run, and nothing is executed. `<S>` is the operand as written.

| What | Words | Place |
| --- | --- | --- |
| Receiver | `ADDRESS OF PROGRAM <S> gets no value: it can only be read (HRLHLHCLANU045F012)` | `pointer_target` |
| Below level 12, value and receiver | `not supported: ADDRESS OF PROGRAM <S> at level 11 of Micro Focus, as it came with Net Express 4.0 and Server Express 4.0 (level 12): the Language Reference of Net Express 3.1 and Server Express 2.2 SP1 does not have it (lrclan)` | `address_of`, `pointer_target` |
| Prototype | `not supported: ADDRESS OF PROGRAM <S>, a program prototype of the REPOSITORY (HRLHLHCLANU045F012)` | `address_of` |
| `MAPNAME`, `TRUNCCALLNAME` | those of `is_no_cut_program` and `not_cut`, with `ADDRESS OF PROGRAM` for the statement | `address_of` |
| Item which is not alphanumeric | `<S> cannot have the name of a program` | `name_of_program` |
| A numeric literal, SPACES, a function | `not supported: <S>` | `name_of_program` |
| A receiver beside or instead of a pointer which is none | `ADDRESS OF PROGRAM <S> is not a number` | the `SET` of that receiver |
| Compared with what is no pointer | `an address can only be compared with another one, or with NULL` | `compared_addresses` |
| Pointer to data | `… can only have the address of a data item`; `the address of a program cannot be compared with that of data` | `point`, `compared_addresses` |
| `<`, `>` | `addresses can only be equal or not` | `compared_addresses` |
| Argument, `GIVING`, IBM, GnuCOBOL | `not supported: ADDRESS OF PROGRAM <S>` | `unsupported` |
| Java, item in a condition | `not supported in Java: ADDRESS OF PROGRAM with a name in an item, in a condition` | `outermost_address` |
| Java, routine or several programs in a condition | `not supported in Java: ADDRESS OF PROGRAM <S> in a condition, as the run would end there` | `outermost_address` |
| Java, hidden name | `not supported in Java: ADDRESS OF PROGRAM <S>, as a contained program has that name too` | `outermost_address`; for an item in the run |
| Letters of the name | those of `mf-names-of-programs.md` | in the run |
| Name in the record of a closed file | those of `UFI039` | in the run |
| Several programs | `there are several programs <S>` | in the run |
| Routine of the library | that of `libraries::refused`, with `ADDRESS OF PROGRAM` for the statement | in the run |
| Routine of the run-time system | `not supported: ADDRESS OF PROGRAM <S>, a routine of the run-time system, which Cobaltite executes only for a CALL of its name. So there is no address to give` | in the run |
| `CALL` of the pointer | `the program in P is called, but it is NULL` | in the run |
| `CALL` after `CANCEL` | `P is called, but it does not have the address of a program, or of one which was cancelled` | in the run |

The warnings for a program which was not given:

- a literal: `ADDRESS OF PROGRAM <S>: no separate program of that name was given, so its value is NULL (HRLHLHCLANU045F012)`;
- an item: `ADDRESS OF PROGRAM <S>: no separate program "<name>" was given, so its value is NULL (HRLHLHCLANU045F012)`, with the name without the spaces at its end.

## Effect on programs

No program which runs changes or stops, as each form is refused before the run without this design. What changes for sources which do not run: below level 12 and for a receiver the refusal has other words, and `check --strict` warns below level 12. `check` without `--strict` and `analyze` say the same as before there.

## Tests and docs to come with the code

- The rows get their programs in a third table of `apps/cobaltite-cli/tests/data_cases.rs`, `program_address_cases`, in the format of the other two. Rows which need a warning, `[[calls]]`, `uses` or `CAL003` are functions in the style of `apps/cobaltite-cli/tests/library_routines.rs` and `apps/cobaltite-cli/tests/library_routines_java.rs`.
- STR-165 and STR-166 become `ok`. The rows name the forms of HRLHLHCLAN36IMG, and the lists of open forms are written anew.
- The parser: `crates/cobaltite-parser/tests/dialects.rs` gets the warning of `--strict` at level 11 and none at level 12. `crates/cobaltite-rules/tests/dialect_rules.rs` gets the new field. The golden test runs in full, as the grammar changes.
- `docs/dialects/compatibility/README.md` (the line "Not yet"), `docs/using/program-names.md` with an example that is tested, `docs/using/library-routines.md`, the list of ids in `docs/using/json.md`, `docs/translation/native.md`, `docs/translation/java.md`, each in three languages, and the known limits of [program-structure.md](program-structure.md).

## Known limits

Not yet, and refused before the run:

- the form as an argument of `CALL`, BY VALUE and BY CONTENT: a step of its own, as each way of passing has its own place; as an argument of `INVOKE` it is parsed without a phrase and BY REFERENCE, and refused with `not supported: INVOKE …`, and not parsed BY VALUE and BY CONTENT;
- after `GIVING` of `GOBACK`, `EXIT PROGRAM` and `STOP RUN`;
- `EVALUATE P WHEN ADDRESS OF PROGRAM "S"`, which the grammar does not parse, though HRLHLHPDF60E allows the comparison there;
- a program prototype, whose externalized name can be another one after AS;
- the name as a function, as `FUNCTION TRIM(N)`, and an item of category national, which HRLHLHCLANU045F012 allows, and `CALL` and `TO ENTRY` do not take either;
- what the table of refusals has for Java.
