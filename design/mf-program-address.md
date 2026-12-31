# ADDRESS OF PROGRAM of Micro Focus

Cases: [cases/mf-program-address.tsv](cases/mf-program-address.tsv). `SET … TO ENTRY`, which is another statement with another result, and `CALL` are in [calls.md](calls.md); only what it does with a routine of the run-time system is here, as the list of these routines serves both.

## Purpose and limits

`ADDRESS [OF] PROGRAM name` is a value of class pointer, category program-pointer: the address of the outermost program with that externalized name, or NULL if there is none (HRLHLHCLANU045F012 of Enterprise Developer 2.1). It is executed for Micro Focus, from level 12 of the dialect on, in four places:

- as the sending operand of `SET`;
- as a selection subject or object of `EVALUATE`, also after `NOT` and with `ALSO` (HRLHLHPDF903, HRLHLHPDF60E);
- after `BY` of `INITIALIZE … REPLACING PROGRAM-POINTER`, which takes what a `SET` can send (HRLHLHPDF90B);
- as an operand of a relation condition with `=` or `NOT =`: `IF`, `PERFORM … UNTIL`, `SEARCH … WHEN`, `EVALUATE TRUE WHEN`, abbreviated conditions.

It differs from `SET … TO ENTRY "S"` in three points:

| | `TO ENTRY` (HRLHLHPDFC03) | `ADDRESS OF PROGRAM` (HRLHLHCLANU045F012) |
| --- | --- | --- |
| No program has the name | the address of an error procedure, not NULL | NULL |
| The name of an `ENTRY` statement | the entry point | not looked for: NULL |
| The name of a contained program | refused where it is executed | no externalized name (HRLHLHCLANU005): not looked for |

If both find the same separate program, the two addresses are equal (PGA-009).

Everything else stays refused before the run: see "Known limits".

## Parts

| Part | What | Used by |
| --- | --- | --- |
| `Cobol.kg`, `addressOf` | `%only(MF)` of the form becomes `%only(MF>=12)`. A mark does not change what is parsed: only `--strict` warns by it | check with `--strict` |
| `cobaltite-rules`: field `address_of_program` of `OfDialect`, `address-of-program` in `dialects/*.toml` | Whether the dialect has the form: false where `omitted-and-instance-conditions` is false (MF up to level 11), else true | lowering |
| `cobaltite-semantics`, `syntax.rs`: `is_program_address(node)` | Whether a node is `addressOf` with a token `PROGRAM` of its own. The only place which tells the form from `ADDRESS OF item` | lowering, uses, calls |
| `cobaltite-ir`: `Address::Outermost(Operand)` | The value, beside `Address::Program(Operand)`, which stays that of `TO ENTRY`. The operand is a text or an item | run, compiled, Java |
| `cobaltite-runtime`, `programs.rs`: `outermost_programs` | **The one search**: all outermost programs which have the name. It is the outer-only search of `look` | run, compiled, Java, warnings |
| `cobaltite-ir`, `programs.rs`: `program_addresses` | **The one walk** over all `Program` and `Outermost` addresses of a program, in statements and in conditions | warnings, `shared_names`, Java |
| `cobaltite-ir`, `programs.rs`: `missing_programs` | The literals for which no program was given, over the programs of all files, as `missing_routines` | run, compile, java, `check --for` |
| `cobaltite-rules`, `unspecified.rs`: `tell`, `take_told`; `Cobol.noted` in Java | The warning where a name in an item gives NULL, by the way which the points reached in a run take | run, compiled; Java |
| `cobaltite-description`, `services.rs`: `no_address(name)` | The refusal for a routine of the run-time system | run, compiled, Java |

Signatures:

- `outermost_programs<P: Named>(programs: &[P], name: &Pointed, reading: Reading) -> Vec<usize>`: of the programs with `parent()` none and `is_program()`, all which have `name()`. The comparison follows `folds_program` of `Pointed { name, folds_program }`: if it is true, the stored name of a program of a file with `lower-case` is put in capitals first; if not, it is compared as it is stored. The `Pointed` is one that `pointed(name, true)` gave, which is how `SET … TO ENTRY` takes it, not `referenced`, that of a `CALL`. It has no `current`, as the place of the statement does not matter. `look` calls it for `By::Address`, once for each reading, and with `lower-case` for each of the two entries of `pointed`. No program has a second name, so both readings are the same.
- **`By::Address`** leads every search there: `programs_named` gives `outermost_programs` for it, and `entries_named` nothing. So `find_program`, `look`, `findings`, `is_shared_by_as` and what asks them (`shared_names`, `open_letters`, `refused_calls`, `missing_routines`) need no function of their own for this form. Where this page says `outermost_program`, it is `find_program` with `By::Address`.
- Java: `World::outermost_shared()` has the names which several outermost programs have, each once, by `outermost_programs` with each stored name as a `Pointed` whose `folds_program` is false. `as_called` gets the shared names as a parameter: the callers for other statements give `names_shared(self.id)`.
- `named_by(address)` gives what an address of a program names, its `By` and the words of the statement, so that who asks `program_addresses` has one loop for both.
- `tell(id: &'static str, text: String)` beside `note`, and `take_told() -> Vec<(&'static str, String, u64)>` beside `take_reached`: what is told is counted by its id **and its text**. `note` counts by the code alone, so a second name would be lost there, and its notices have a class and a level, which this has not. `tell` sets `ANY_REACHED` too.
- `Notices<P>` gets a second list, `told`, with id, text, position and count. `place` and `begin` of `cobaltite-interp/src/unspecified.rs` take `take_told` where they take `take_reached`, so the first position is that of the statement.
- `program_addresses(p: &Program) -> Vec<(&Address, &Position)>`: from `Operation::Point { at }` with the position of the operation, and from the condition of `End::Branch`, through `Not`, `And`, `Or` and `Observed`, both sides of `Condition::Addresses`. The position of an address in a condition is that of the innermost `Observed` around it, or else `end_position` of the block.
- `no_address(name: &str) -> Option<String>`: `None` if `is_routine(name)` is false.

## Data and states

- An address is a number of `Addresses<Callable>`. A program which is found has `Callable::Program(id)`, the same number as with `TO ENTRY`. An answer of `[[calls]]` has `Callable::Described(name)`. NULL is 0. `Callable::Unavailable` and `Callable::Entry` never come from this form.
- `CANCEL` takes the address away as it does now (`cancelled`): a `CALL` of the pointer ends the run (HRLHLHPDF804), and a new `SET` gives a new address.
- **What an old address is equal to after `CANCEL` no page tells** (PGA-117, unsettled): HRLHLHPDF804 has only that it becomes invalid and must not be used. A comparison goes on without a word, as it does for an address of `TO ENTRY` and for one of data which is gone: it looks at the number alone, and no number is given twice, so it is never equal to a new one.

## Letters of the name

Which program a name stands for by its letters, and whether a statement may go on where the pages stand against each other (`UCA082`), is the subject of the page `mf-names-of-programs.md`, with the rows from CALLS-1280 on. This form is coded after it, takes its functions and has no rule of its own:

- **`By::Address`** is the value for this form: `pointed` gives the name to compare, and `look` asks `outermost_programs` alone, no contained program and no entry point.
- **With `CASE` the name is as written** (see `mf-names-of-programs.md`): `SET P TO ADDRESS OF PROGRAM "sub"` of `PROGRAM-ID. sub.` gives its address (PGA-073, 076, 110); `"SUB"` finds no program and gives NULL with its warning `ADDRESS OF PROGRAM "SUB": no separate program of that name was given, so its value is NULL (HRLHLHCLANU045F012)`, in a literal before the first statement and in an item at the end of the run (PGA-074, 075). No level of UCA082 changes it. A literal after a CALL which found the program (`PGA-102`) warns before the first statement and not at the end, as no reading is settled. `judge` gets `goes_on` true as for `By::Entry`, and no reading is settled. The CASE cases (PGA-071, 073 to 077, 102, 110) update to these results.
- **Letters count without `CASE` too**, where `FOLD-CALL-NAME` is `"LOWER"`: `pointed` gives two names there, and that page says what follows: a name which both ways find, `"sub"` of a program `sub`, gives its address (PGA-106); one which only one of them finds, `"SUB"`, stops the run with `UCA082`, without a warning about NULL at the default (PGA-107); one which neither finds, `"NOWHERE"`, gives NULL with its warning, as without the directive. At `unguaranteed` for `"SUB"` the name is as written: the run ends well, shown `T`, and at the end of the run, each with `(reached 1 times)`, the warning of UCA082 then `ADDRESS OF PROGRAM "SUB": no separate program of that name was given, so its value is NULL (HRLHLHCLANU045F012)`; nothing before the first statement and nothing settled. `measured` stops at the SET as no source may be measured; Java refuses `unguaranteed` where the statement exists (PGA-107).
- **`shared_names`, `missing_routines`, `missing_programs`** follow the section "What asks before the run" of that page: a name which the one lookup finds is there.
- **`check --for`** warns with `run.program.letters` only for `Doubt::NameOfSet` of a `lower-case` `SET`/`ADDRESS`, never with `CASE`. It takes the addresses of this form from `program_addresses`, so conditions are in it.

Where this page says "`outermost_program`" in the run, it is `look` and `judge` with `By::Address`.

## Steps

### Before the run

1. **Parse.** The form is parsed for MF at every level. With `--strict`, a level below 12 gets the warning of the mark.
2. **Lower a value.** `address_of` asks `is_program_address` right after `needs_pointers` and before `only(node)`. If it is the form:
   1. Rules other than those of Micro Focus: `unsupported(node)`, as today.
   2. A level of Micro Focus below 12: refused. `before_net_express_4` gets the field to ask and the page to name as parameters, so that its sentence stays one; it takes the level for the text from `mf_level()`.
   3. The name resolves to a program prototype of the REPOSITORY (`Definition::Other` of kind `program`), looked for in the program and those around it: refused, not yet.
   4. `name_of_program`, which refuses an item that is not alphanumeric; a name which is not declared is told as everywhere.
   5. `is_no_cut_program(…, "ADDRESS OF PROGRAM", …)`, then `not_cut(…, "ADDRESS OF PROGRAM")`.
   6. `Address::Outermost(name)`.
3. **Lower a receiver.** `pointer_target` asks `is_program_address` first. For Micro Focus it refuses the form: below level 12 with the words of the level, else as a receiver. `run` with `--dialect MF:NE-3.1` or `MF:NE-4.0` needs `--rules MF`, as the storage rules of these releases are not known.
4. **Types.** `is_of_program` gives `Some(true)` for `Outermost`, so `point` and `compared_addresses` refuse a pointer to data with the words they have.
5. **Arguments.** `value_argument` has a line of its own which refuses the form with `unsupported(node)`, before anything else asks for the value. The other ways refuse it already.
6. **Uses.** `with_address` skips the form. `shared_names` takes the addresses from `program_addresses`; for `Outermost` it asks with `By::Address`, so no entry point and no contained program is among them. If the programs share the name only because of AS, also behind a contained program of that name, `refused_calls` refuses the program, as it does for `TO ENTRY`.
7. **HOSTFD.** In `condition_files` an address `Program` or `Outermost` with an item gives the place of the item, so `UFI039` is asked before the condition. In `refuse_condition_addresses` both are skipped by name, without `_`, as the pointer keeps no address in the record.
8. **Warnings**, before the first statement, after all refusals, each place once:
   - `missing_routines` takes the addresses from `program_addresses`, with the words `ADDRESS OF PROGRAM` for `Outermost`. For `Outermost`, `is_there` is `outermost_program` alone, not `find_entry`.
   - `missing_programs(programs, is_answered)`: each `Outermost` of a text for which `outermost_program` is `Ok(None)`, `is_answered` is false, and which is no routine of the library (`libraries::warned` is `None`). The caller leaves out the names of `no_address`, as `cobaltite-ir` does not depend on `cobaltite-description`. Its id is new in `ids.rs`: `RUN_NOT_GIVEN`, `run.program.not-given`.
   - `run`, `compile` and `test` tell it in `warn_of_library`; `java` at the same place, over all files; `check --for` beside `shared_names`.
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

- **A text.** R2, R5, R6 and R7 are decided in the translation: `Cobol.Addresses.ofProgram(class)`, or `0L`. Where the run ends (several programs, a routine), a `SET` uses `may_end_here` and `0L`. Where a `lower-case` `SET`/`ADDRESS` compares in two ways (`Doubt::NameOfSet`) the statement gets the code which that page has for `SET … TO ENTRY` (`Cobol.Letters.ofSet`); no other name has two ways.
- **An item, in `SET`.** A `switch` as in `program_address`, with `as_called` over the outermost programs whose names are not shared, instead of `seen_from`, and with `outermost_shared()`: one `case` for each, `case_of_several` for the shared names, so that no name has two, and in `default` `refuses_routine`, then the routines of the run-time system, then `Cobol.noted(text)` with the text of R7, and `0L`. The names of the latter are written into `CobolLibrary.java` from the Rust list when the source is made, as `library()` does with the routines of the libraries, so that there is one list. No `case` for entry points and contained programs.
- **In a condition** the lines of a `switch` or `throw` would be executed once before the statement, also where the condition is not reached. So an item, a routine, several programs, or a name which the two ways of `lower-case` compare differently, are refused by the translation, not yet. A literal with one name which does not end the run, as `ADDRESS OF PROGRAM "sub"` or `"SUB"` with `CASE`, is translated and gives `0L` or the address (PGA-076, CALLS-1790: java yes). `addresses_test` tells `outermost_address` that it is in a condition.
- **A `CALL` of the pointer** looks among the programs whose address a statement of the run takes (`with_addresses`; where one has the name in an item, all which are not in others), and not among those which the caller sees by name: a pointer has no name, so a contained program of the same name hides nothing (PGA-021, 119).
- `has_program_addresses` asks `program_addresses`, so that `CANCEL` forgets the addresses, also of a program which was never called (PGA-025). `has_address`, which is about entry points, and `program_names` do not take `Outermost`.

### Check, lint and graph

- `Addressed` gets a field `statement: &'static str`, `SET ... TO ENTRY` or `ADDRESS OF PROGRAM`, which `findings` gives to `lacking`. `addressed` also looks for `is_program_address` everywhere in the statement of a step, but not in the statements within it, which are steps themselves. So `CAL003` tells of a routine in `SET` and in conditions, once for each place.
- In `decided` of `uses.rs`, a name below an `addressOf` which `is_program_address` is `Read`, asked directly after `within` is defined. So `DAT003` finds a name which never gets a value, and `uses` has it as used, not as set.
- The graph promises no edge: a `CALL` of the pointer has `unknown: call-target`, as after `TO ENTRY`.

## Decisions

- **A variant of its own in the IR**, not a mark at `Address::Program`: each exhaustive match has to say what it does. Those with a `_` arm, which the compiler does not name, are right for it: they read the item with the name, as for `TO ENTRY`, and take no address of it (`hostfd.rs`, `unknown.rs`; `missing.rs`, `sharing.rs` and `pointers.rs` of Java). Ruled out: the search of `TO ENTRY` with another end, as it finds contained programs and entry points.
- **NULL for a program which is not given, with a warning.** The page asks for NULL "if the runtime system cannot locate the program". That a file was not given is not seen in a run which goes on by the other branch. So a literal is told before the first statement, and a name in an item when the run has given NULL for it. It is told at the end with its count, as everything reached in a run is, so a loop which looks for one program many times has one line, and `--json` has its position. Ruled out: writing it at the statement, which would be a second way beside that one, and would stand between the lines of the program.
- **`CALL` takes a pointer which has this address.** HRLHLHPDF804 is against it: the address of a COBOL program "must originally have been derived from a SET statement with an ENTRY phrase". HRLHLHPDF40Q decides: an item of USAGE PROGRAM-POINTER is "also called a program-pointer and a procedure-pointer", and has the address of a program which is not nested and is identified by the program-name of its PROGRAM-ID, which is what this form gives. It is the same address as that of `TO ENTRY`, so nothing could tell the two at the `CALL`. The sentence of HRLHLHPDF804 is in the books which do not have this form yet, as Net Express 3.0 and 3.1, and was not changed when the form came. Its other half counts: no `CANCEL` since, and not NULL.
- **A routine which Cobaltite does not have is not NULL.** The run-time system of the page would locate it, so NULL would be a wrong value. The run ends there, as for `TO ENTRY`. It is a choice of ours, and so is the end at a routine of the run-time system, such as `MQCONN`: a pointer cannot call it.
- **From level 12 of the release.** `MF"n"` in a source chooses the reserved words of that level alone (HRCDRHCDIR4E), so it takes nothing away. The page is in Net Express 4.0, Server Express 4.0 and Mainframe Express 3.0, and not in Object COBOL 4.1, Net Express 3.0 and 3.1, and Server Express 1.0 to 2.2.

## EVALUATE and INITIALIZE

**The grammar takes `ADDRESS OF PROGRAM` as `programAddress` in the subject and objects of `EVALUATE` and after `BY` of `INITIALIZE`; the lowering and the readers use the same `Address::Outermost` arm as `SET`.** No other place changes: the value, its warnings, the level and the types are those of `SET` and `IF`.

- **`programAddress`** in `Cobol.kg`, private: `%at (ADDRESS [OF] 'PROGRAM' (literal | identifier)) addressOf`. The look keeps `ADDRESS OF item` where it is parsed today, as an identifier: a node which is `addressOf` there would change what each reader of a subject gets.
  - `subject`: before the alternative `identifier (%not moreArithmeticOp)`.
  - `object`: in `[NOT] ( identifier … | literal … | arithmeticExpression )`, first. Not in `rangeExpression`.
  - `replacing` of INITIALIZE: `BY (programAddress | identifier | literal)`.
  - A data item `PROGRAM1` after ADDRESS OF is no program ([where a quoted word ends](grammar-files.md#where-a-quoted-word-ends)).
- **EVALUATE** makes a relation condition of subject and object (`compared_as_is` of `conditions.rs`), so the address is looked up when the `WHEN` is reached, and a `WHEN` behind the one which is taken looks nothing up (PGA-190). A pointer to data is refused with the words of the comparison (PGA-187).
- **INITIALIZE** (`strings.rs`, the arm `"DATA-POINTER" | "PROGRAM-POINTER"`): `Address::Outermost(_)` beside `In` and `Of`. `is_of_program` gives true for it, so `DATA-POINTER BY` it is refused with the words which are there (PGA-194). Each pointer gets the operation of a `SET`, in the order of the items; so an item in the group which has the name counts with what it has then.
- **Readers** of `entry` and of subjects: `initialize` of `types.rs` takes `literal` or `identifier` below `entry` and passes over another node; `missing_programs`, `shared_names` and the uses go by `addressOf` and by the addresses of the IR. The graph has the item with the name as read.
- **IBM and GnuCOBOL** refuse the form as in `SET`, `not supported: ADDRESS OF PROGRAM "S"`, and no longer as an incomplete parse (PGA-191).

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
| Letters of the name | those of `mf-names-of-programs.md` | in the run |
| Name in the record of a closed file | those of `UFI039` | in the run |
| Several programs | `there are several programs <S>` | in the run |
| Routine of the library | that of `libraries::refused`, with `ADDRESS OF PROGRAM` for the statement | in the run |
| Routine of the run-time system | `not supported: ADDRESS OF PROGRAM <S>, a routine of the run-time system, which no pointer can call in Cobaltite. So there is no address to give` | in the run |
| `CALL` of the pointer | `the program in P is called, but it is NULL` | in the run |
| `CALL` after `CANCEL` | `P is called, but it does not have the address of a program, or of one which was cancelled` | in the run |

The warnings for a program which was not given:

- a literal: `ADDRESS OF PROGRAM <S>: no separate program of that name was given, so its value is NULL (HRLHLHCLANU045F012)`;
- an item: `ADDRESS OF PROGRAM <S>: no separate program "<name>" was given, so its value is NULL (HRLHLHCLANU045F012)`, with the name without the spaces at its end.

## SET … TO ENTRY of a routine of the run-time system

**The `SET` goes on, and the `CALL` of the pointer ends the run with the cause**: the routine is there, and no pointer can call it. Most are executed for a `CALL` of their name; 33 of the 80 are refused there too (18 of OpenTP1, 13 of the MQI, `MFU_GET_FILE` and `MFUGETF`), so the words do not send the user to that `CALL`. The value is not wrong until then: it is not `NULL`, as for each name which is not available (HRLHLHPDFC03). For Micro Focus alone (`Pointers::MicroFocus`): IBM ends at the `SET`, and GnuCOBOL gives `NULL`.

| Part | What | Used by |
| --- | --- | --- |
| `cobaltite-description`, `services.rs`: `no_call(name)`, `warned_of_entry(name)` | The end of the message of the `CALL`, and the warning; `None` for a name which is none of `routines`. The words after the name are `NO_POINTER`, also those of `no_address` | run, compiled, Java |
| `cobaltite-runtime`, `pointer.rs`: `Callable::Unavailable(why)`, with the text of `no_call` | What the address has. `entry` gives it last, after a program, an entry point and an answer of `[[calls]]`; a routine of the library ended the run before | run, compiled |
| `Cobol.Addresses.ofRoutine`, `CobolLibrary.addressOfEntry` | The same in Java, for a literal and for an item | Java |
| `cobaltite-ir`, `programs.rs`: `addresses_of_routines` | The literals of such routines which nothing in the run has, by the search of `missing_programs`: found by either reading of the letters is there | run, compile, test, java, `check --for` |

- **The message**: `P is called, but it has the address that SET ... TO ENTRY gave for "MQCONN", a routine of the run-time system, which no pointer can call in Cobaltite`. It does not begin with `not supported`: that ends all of a run of `cobaltite test`, and here only the test case which gets to the `CALL` is in error.
- **The warning** before the first statement, for a literal: `SET ... TO ENTRY "MQCONN", a routine of the run-time system, which no pointer can call in Cobaltite. A CALL of this address ends the run`. ID `run.program.routine-address`, kind `not-executable`, as `run.program.shared-name`. A name in an item is known only in the run, and there the `CALL` tells it.
- **Ruled out**: to end at the `SET`, as `ADDRESS OF PROGRAM` does. Programs which only set or compare the pointer run to their end.

`compile` and `java` tell the text; they have no document with the ID. `compile` does not know the description of the run, so it warns also where `[[calls]]` answers the name.

With an answer of `[[calls]]` the pointer has the name which is described, and its `CALL` goes the way of a `CALL` of that name: a Pro\*COBOL program executes a routine of SQLLIB itself, and a routine for unit tests is refused outside a test case (PGA-170).

Rows: PGA-138 to 170.

## Effect on programs

No program which runs changes or stops by `ADDRESS OF PROGRAM`, as each form is refused before the run without this design. What changes for sources which do not run: below level 12 and for a receiver the refusal has other words, and `check --strict` warns below level 12. `check` without `--strict` and `analyze` say the same as before there.

## Tests

The rows are programs of `program_address_cases.txt` in the third table of `apps/cobaltite-cli/tests/data_cases.rs`, which also compares the warnings of this form in each way: those of a case, and none where it has none. The document of `--json`, `[[calls]]`, `uses`, `CAL003`, `--strict` and the graph are in `apps/cobaltite-cli/tests/program_address.rs`.

## Known limits

Not yet, and refused before the run:

- the form as an argument of `CALL`, BY VALUE and BY CONTENT: a step of its own, as each way of passing has its own place; as an argument of `INVOKE` it is parsed without a phrase and BY REFERENCE, and refused with `not supported: INVOKE …`, and not parsed BY VALUE and BY CONTENT;
- after `GIVING` of `GOBACK`, `EXIT PROGRAM` and `STOP RUN`;
- with `THRU` in `EVALUATE`: not parsed, as an address has no order (PGA-188);
- a program prototype, whose externalized name can be another one after AS;
- the name as a function, as `FUNCTION TRIM(N)`, and an item or a literal of category national (`N"S"` with `NSYMBOL"NATIONAL"`, `NX"0053"`), which HRLHLHCLANU045F012 allows, and `CALL` and `TO ENTRY` do not take either: Cobaltite has national items and literals for IBM alone (PGA-042, 118, 121). A DBCS literal is taken, as wherever a nonnumeric one can stand (HRLHLHDBCS01S014; PGA-005);
- what the table of refusals has for Java.
