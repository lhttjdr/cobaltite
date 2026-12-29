# CALL, parameters and the end of the run

Cases: [cases/calls.tsv](cases/calls.tsv). What a user sees: [docs/execution/semantic-rules.md](../docs/execution/semantic-rules.md).

## Purpose and limits

`CALL`, `CANCEL`, `ENTRY`, `GOBACK` and `EXIT PROGRAM`, the header of the procedure division, `RETURN-CODE`, the state of a program between calls, and which program a name stands for. The table is for Micro Focus; a few rows are for IBM and GnuCOBOL. `INVOKE` passes its arguments in the same way, but its cases are not in this table. Calls of CICS, IMS and MQ come in before the lookup of a program and have areas of their own. The operand of `GIVING` after `GOBACK`, `EXIT PROGRAM` and `STOP RUN` is in [giving.md](giving.md), the item after `RETURNING` in the data flow in [returning-item-flow.md](returning-item-flow.md).

The programs are in `apps/cobaltite-cli/tests/call_cases.txt`: the case `calls-012` there is the row CALLS-012. A case which is a known defect in one of the three ways has `wrong` for it.

## Parts

| Part | Where | Used by |
| --- | --- | --- |
| Which programs, parameters and arguments a source has, and what a program does with each parameter | `crates/cobaltite-semantics/src/calls.rs`, `uses.rs` | check, lint, graph |
| Call prototypes | `crates/cobaltite-semantics/src/prototypes.rs` | check, and the lowering |
| Lowering of the header and of `CALL` | `crates/cobaltite-ir/src/calls.rs`, `lower.rs`, `entries.rs`, `conventions.rs` | run, compiled programs, Java |
| What a parameter gets and what comes back (`passed`, `check_returning`, `not_of_type`) | `crates/cobaltite-ir/src/calls.rs` | run and compiled programs; Java for the texts |
| Which program or entry point a name finds | `crates/cobaltite-runtime/src/programs.rs` | run, compiled programs, Java |
| The call | `crates/cobaltite-interp/src/lib.rs`; `crates/cobaltite-llvm/src/emit.rs` with `crates/cobaltite-native/src/programs.rs`; `crates/cobaltite-java/src/calls.rs`, `sharing.rs`, `missing.rs`, `recursion.rs` | run (`call`, `leave`, `cancel`); compiled programs (`call_program`, `call_found_to`); Java (`call_one`: what is given, the call, what comes back; `moves_of_given`: the MOVE to RETURN-CODE) |
| Which arguments something else can see during the call (`find_held`), and which of these have to be a `Cobol.Area` | `crates/cobaltite-java/src/sharing.rs` | Java |
| The end of the run | `cobaltite-interp` and `cobaltite-native`; `crates/cobaltite-java/src/procedures.rs` (`main` of a translated program, `StopRun`), `Cobol.java` (`Cobol.ends`) | run; compiled programs; Java |

Java finds programs while it translates, with the same function (`programs_named`). The semantics has the scope of a name again for its summaries (`Linker::find`).

## Data and states

- An `Argument` has a place, how it is passed (`Passing`: by reference, by value, omitted) and whether the place is a copy. `BY CONTENT` is a copy passed by reference.
- `ADDRESS OF` a record of the linkage section is passed as its pointer, which the called program can change; of any other item it is a copy.
- `OMITTED` after `BY VALUE` is `Passing::Omitted` with a place that has 0. Only the header of the called program tells which it is: `omitted_value` makes it a value for a parameter `BY VALUE`, and else it is a null address. The omitted-argument condition is true in both cases (`Frame::omitted_values`).
- An address of a program stands for a program, a name which a `CALL` looks up (an entry point, or a program that is only described) or a program which was missing at `SET` (`Callable`).
- A program has its parameters by number (`Program::parameters`). `Area::Parameter(n)` is the storage of the argument, so nothing is copied back in run and compiled programs. The item of `RETURNING` of the header is one more parameter after them.
- A parameter which is a level 01 or 77 of the WORKING-STORAGE or FILE SECTION (`CopiedParameter`) has two storages: `Area::Parameter(n)`, which has no name, and the item. The entry block of the program copies the bytes, so an entry point does not, and nothing goes back. Not in the WORKING-STORAGE of an INITIAL program, whose first values overwrite it (HRLHLHDPF602). In Java the `CALL` sets the field of the item; it is never shared, and a recursive call does not give it back.
- A program is not loaded, loaded, or active. `CANCEL` and the end of an INITIAL program make it not loaded; the next call starts from the first values. A recursive program which is active gets an activation with its own LOCAL-STORAGE.
- The name of a program or an entry point is that of its literal in the same way: PROGRAM-ID `z"SUB"` and ENTRY `z"E1"` are SUB and E1. `name_with_prefix` of `cobaltite-semantics` gives it to `Program::name`, the graph, the index and the prototypes, and that of `crates/cobaltite-ir/src/entries.rs` to the run. Where the analysis does not know the characters (digits beyond ASCII, or with CHARSET"EBCDIC"), its name stays the literal as it is written, and a CALL of it is unknown. A control character in the name, or no character, is refused (HRLHLHPDFX02, HRLHLHPDF902; Enterprise COBOL 6.4 Language Reference, p. 102; for GnuCOBOL measured with cobc 3.2).
- The name in a literal of a CALL is without the spaces and nulls around it, so `z"SUB"` is SUB and `c"SUB\n"` is not. `name_in` of `crates/cobaltite-semantics/src/calls.rs` tells the graph and `check` the same name as the run takes (`called_name` of `cobaltite-rules`), or that it is not known.
- RETURN-CODE is an item of each outermost program. It is zero when the program is first entered (HRLHLHCLANU020). A contained program uses that of its container; the page does not tell the two apart (CALLS-012).
- An EXTERNAL record is made by the program which is first loaded with it: `External::first` is the byte of its DEFAULTBYTE for Micro Focus, 0 for the other dialects, and `External::nulls` the places of its object references, which are null (CALLS-648, 649, 653 to 656). For Micro Focus it is as long as the longest record which redefines it, so each program needs one of that length (HRLHLHPDF409; CALLS-659, 660); the others allow none which is longer (CALLS-661 to 663). Where the programs of a run have another DEFAULTBYTE, that of the first one counts (CALLS-658).
- The system area has the size of an address (4 or 8 bytes). It takes what a program gives back: `GIVING` of `GOBACK` and `EXIT PROGRAM`, or else `RETURN-CODE`; it is described in [giving.md](giving.md).
- In Java a program is an object with fields. An argument is copied into a field and back, unless both are known to be one storage: then they share a `Cobol.Area`. They are when two names of the storage can be used during the call and one of them changes it. `sharing.rs` follows the storage of each argument through all `CALL` and `INVOKE` of the run until nothing is added: the same item twice, records in SAME RECORD AREA, GLOBAL and EXTERNAL items, data of an object, and WORKING-STORAGE of a program which is called again. READ of an EXTERNAL file fills the record which the programs share, also in a program which does not name it (CALLS-438).

## Steps

1. The arguments are passed, then the program runs from its start or its ENTRY.
2. When it comes back, the item after GIVING gets the system area. Without GIVING, RETURN-CODE of the caller gets it as a MOVE. In Java the parameters which are copies are stored back before that, so that an argument which also is after GIVING, or RETURN-CODE as an argument, has what was given back. A parameter which only EXEC SQL sets comes back too (`changed_in`, `Sql::each_changed`).
3. In Java an argument with a subscript which the call can change (`can_move`) is found before the call, and its subscript kept in a local variable (`held_place`), as the parameter is the occurrence of the time of the CALL.
   What can be executed during a CALL is found in one place, `executed.rs`: what is called and invoked, and the GLOBAL declaratives of the programs around, each a piece of its own with what it performs and calls (CALLS-448 to 451). `can_move`, `tells_register`, what decides on sharing, the rules of a run and `Running` all use it.
   `Running` has what can be called or cancelled while it is running. By CALL alone that is refused before the run (`World::reached`); through a declarative, a method or the class library it is only known then, so Java counts these programs (`Cobol.enters`) and ends the run with the words of the interpreter (CALLS-464, 465, 470 to 472, 499 to 501). All which starts a program counts it: a CALL, `enter` for an entryCallback, `main` (CALLS-503) and the test runner (CALLS-504). A RECURSIVE one gets a frame of its own (CALLS-467, 502).
4. The end of the first program or STOP RUN in any program ends the run: files are closed, and the system gets the exit status.

A name is looked for in the program which has the `CALL`, then in each program around it from the inside out, where only COMMON programs count, and only recursive ones of those which are that program or have it in them, then among the separate programs (HRLHLHPDF804, HRLHLHCLANU008). For GnuCOBOL a contained program is found inside itself in any case (`finding-programs`).

A program with AS has the literal as its only name (`outside_name`; HRLHLHPDFX02, CALLS-750 to 752, 795). A contained program has AS only for GnuCOBOL (CALLS-287). A name which AS gives to one program and which is that of another one is refused before the run where a literal has it (CALLS-289, 390, 391, 774); one which several programs or entry points have without AS ends the run at the statement (CALLS-761 to 767).

A CALL does this in order: the copies of `BY CONTENT` and `BY VALUE` are made, the name is looked up (the programs of the run, then entry points of programs called before, then what is no COBOL program; `ON EXCEPTION` is executed if there is none), each argument is compared with the header, and a program which is active and not recursive ends the run.

## Pointers in Java

What a pointer has is not followed. A record which is where a pointer says can be each storage whose address some program takes, and each other such record (`by_pointer` in `sharing.rs`). An argument which can be so is shared where the called program, or one which that calls, uses such a record and one of the two is changed (CALLS-475 to 481, 485 to 496, 498); the subscript of an argument is kept from before the CALL (CALLS-479, CALLS-488). An argument with an address which no pointer reaches there is shared without need, which changes no result (CALLS-493).

The names are not taken as names of one storage inside the called program, as that would refuse programs whose pointers never say so. DIVIDE only takes another order (CALLS-497). MOVE and STRING do this (`can_touch`):

1. MOVE takes the sender once, before the first item, where an item before the last can change it (`sent.rs`; CALLS-560 to 567, 580 to 585, 610 to 612). For GnuCOBOL a plain item is read again for each target, in all three ways, and its length found again where an OCCURS DEPENDING ON tells it (`Operand::is_read_again` of cobaltite-ir; CALLS-603 to 605, 616, 617). One with a subscript or reference modification is taken once (CALLS-606, 618).
2. MOVE of Micro Focus asks when the program runs whether the item starts within the sender (HRCDRHCDIR8G; CALLS-568 to 579, 613, 614). An item before that one can have changed what is moved then (CALLS-608).
3. STRING puts one item after the other into the target, and sets the pointer at the end (`string_by_items`; CALLS-586 to 594). Its subscripts and functions are those of the beginning.
4. A MOVE which clears the target of a STRING, or the counter of INSPECT, stays (CALLS-595, 596).
5. A zoned number which a pointer can reach keeps its characters (CALLS-597).
6. Whether a zoned number of GnuCOBOL shares bytes with the item is asked when the program runs (`Cobol.shareBytes`, CALLS-609).

IBM calls the result unpredictable where a sender and an item share storage, and Micro Focus undefined. That is the point URR061, asked when the program runs, also for storage at an address (CALLS-580 to 596), and for one item given twice after USING (CALLS-651) or after USING and RETURNING (CALLS-840).

A pointer can also be in a table, EXTERNAL, redefined, of ALLOCATE or from `SQLADR` (CALLS-511 to 514, 516). SET ADDRESS OF and ADDRESS OF a GLOBAL record in a contained program are refused (CALLS-483, CALLS-484), and so is passing it to a parameter whose address is used (CALLS-507).

## The exit status

| End of the run | Status |
| --- | --- |
| GOBACK, or the end of the text, of the first program | what it gives back, else its RETURN-CODE |
| STOP RUN | RETURN-CODE of the program which has the statement, whatever the first one has (HRLHLHPDFC06) |
| STOP RUN GIVING | the number given |
| A run-time error | 3, whatever RETURN-CODE has |

On UNIX the system keeps the low 8 bits. Windows takes the whole number: `run` gives it with `std::process::exit` at the very end (`run::ended`), as `ExitCode` has only 8 bits; compiled programs and Java give the number to the system on both. The page leaves the size of the number to the system (HRLHLHPDFC06: as by a `MOVE` of RETURN-CODE to a `COMP-5` item whose size the operating environment decides):

| System | What a caller gets | Rule |
| --- | --- | --- |
| Linux, macOS | the low 8 bits: 263 is 7, 300 is 44, -1 is 255 | POSIX `exit()`: only `status & 0377` is available from `wait()` |
| Windows | all 32 bits: 263, 300, -1 | Microsoft, `ExitProcess(UINT uExitCode)`, read with `GetExitCodeProcess` into a DWORD |

The numbers on Windows are not measured with cobc (CALLS-326, CALLS-330): they follow from that rule. A case whose number is below 0 or above 255 has both, `--- status 7 windows 263`, and its row `status 7 (Windows: 263)`. `table_and_cases` compares the two on every system, so a row which tells a number of Windows cannot have a case without it.

In Java, `StopRun` carries the status through the programs which are still active to `main`. `main` takes it whenever any program of the run can give one, as the first program need not name RETURN-CODE itself. The class library does not know a RETURN-CODE, so the program or method which called it puts in its own (`StopRun.in`).

## Decisions

| Decision | Reason |
| --- | --- |
| A parameter without an argument stops the run when it is used, not when the program is called | "They must not be referenced within the called program" (HRLHLHPDF804) |
| An argument shorter than its parameter is accepted until a byte after it is used | The page wants the same number of character positions (HRLHLHPDF804); programs which pass less and use less are common |
| A parameter outside the linkage section without an argument stops the run before the first statement | The implied MOVE refers to it (HRLHLHDPF602) |
| More arguments than parameters are ignored | HRLHLHPDF804 |
| A `CALL` of the address of a missing program stops the run, also with `ON EXCEPTION` | The address is that of a procedure which is there, the system error procedure (HRLHLHPDFC03) |
| `RETURN-CODE` of a program is zero when it is first entered | HRLHLHCLANU020 |
| The item after `GIVING` must have the size, type and usage of what is given back; else the run stops | HRLHLHPDF804, HRLHLHPDF907 |
| Micro Focus has a value `BY VALUE` only for a parameter `BY VALUE`, and the reverse | HRLHLHPDF804 |

- **A CALL by a name in an item is not refused in Java for a program it may never reach.** What a program gives back is moved by its kind when it has come back; one which is no number ends the run there and not before it.
- **A compiled program looks whether the called one is active after the arguments** (`cbl_called_again`), as the interpreter does, so that a missing argument is told first. How the program is called is noted before them (`cbl_calls`).
- **What a run needs of the description is looked at before the first program starts**, in the order of the interpreter: EXEC CICS and EXEC DLI program by program, then EXEC SQL (`needs` of the metadata), then the EIB of the first program (`first_needs_cics`). Ruled out: to end at the first EXEC, which runs what is before it.
- **The nesting of CALLs has no number as its limit**: it is "limited by the stack space allocated by the operating system" (4.1.2 of prlimi, Server Express 2.0). Before a call of a RECURSIVE program or a method which has not come back, `run` counts what all open calls have taken, their frames and what `activation` gave each, up to 1 GiB (`MOST_FOR_CALLS`). What the called program has once, as its WORKING-STORAGE, is not charged to the open calls of others (CALLS-669). A compiled program counts the LOCAL-STORAGE of the open calls of the called program up to the same number and looks at what is left of its stack (`end_of_stack`, at most 1 GiB), and Java, with a stack of 512 MB (`Cobol.nesting`), finds the program in the trace. The run ends with the name of the program (CALLS-664 to 667, 669).
- **The storage of a call of a recursive program is forgotten where that call has it** (`forget_local`): in the program's memory for the first call, else in the last of its `activations`.
- **An INVOKE which goes on after a method has its own position.** After the initialization of a class, and after each method in COBOL which the class library calls, the run goes back to the block of the INVOKE (`Frame::again`, `Machine::repeats`) and executes only its end again; compiled programs tell the position anew at the label `again`. Ruled out: to go on within the end of the method, whose position the message then had.
- **Nothing is written in Java behind a CALL which cannot come back**, as `javac` refuses statements which are never reached. The same holds behind a loop whose condition has only numeric literals and never ends it (`go_on`, CALLS-425); one which `constant` does not compute goes through `Cobol.holds`, whose value `javac` does not know (CALLS-445).
- **An error of what comes back has the place where the program was left**, as `run` finds it there: that of the `GOBACK` or `EXIT PROGRAM`, or the last character of the statements where control comes to their end (`end_of_statements` of cobaltite-ir). In Java the CALL finds it, so the program called keeps the place (`leftAt`), but only one which can give back something that a CALL cannot take (`World::find_told`).
- **The first program has no arguments** unless a description of the input gives them. In Java `main` sets the field `argumentsGiven` to the number which is given, as a CALL does, and the checks of `missing.rs` do the rest before a statement which gets to the parameter in any case. A parameter which is not given is also a `Cobol.Area` with `calledWithout`, which ends the run where its bytes are read or written, in the contained programs too. So a statement which need not get to all of its operands is written such that it reads each in its turn (`area_which_can_miss`), and `Cobol.there` stands where `run` finds a place without reading it, as a target before a size error. What the statement evaluates before that place ends the run first (`Cobol.inOrder`, CALLS-897 to 899). A description can also give a parameter with fewer bytes than its record has. Then each place is looked at (`reach.rs`, `Cobol.reach`) before the statement if control gets there in any case, else where its operand is evaluated: in its comparison, at its turn in `STRING` and `UNSTRING`, after the test of a divisor, at the `MOVE` of `INTO`, at the turn of a receiver whose subscript the statement changes (CALLS-891 to 896, 1106 to 1113). The looks at bytes which are not known or undefined stay before the statement, and leave out a place which is not there (`knownIfFound`, CALLS-1100 to 1105). Ruled out: to look at all places of a statement before it, which ends the run at `K > 0 AND T(K)`. Only beside a class library which can call programs `main` refuses the run (CALLS-732).
- **A check put before a statement does not overtake an error which `run` finds earlier**: `missing.rs` lists what the interpreter does up to the use of the parameter (`Step`), and where the argument is missing Java does that first (`Cobol.missing`, `Cobol.failure`).
- **What only a CALL which is made refuses, Java refuses when it is made**: an argument which is not passed as the header has it (`passed` of cobaltite-ir) becomes a `throw` at the CALL, so that a program which never gets there runs.

## Refusals

- In the lowering, so that nothing is executed: AS in a program within another one (HRLHLHPDFX02) or with a name which `MAPNAME` would change, a parameter in LOCAL-STORAGE (HRLHLHPDF306) or below level 01, one outside the linkage section with `STICKY-LINKAGE"2"` or for CICS, forms of `ENTRY` with `USING` and `CHAIN`, which are not yet executed.
- Before the run, in `refused_calls` of `crates/cobaltite-ir/src/conventions.rs`: a `CALL`, `CANCEL` or `SET … TO ENTRY` with a literal which is the name of several programs only because of AS (HRLHLHPDFX02; `is_shared_by_as`). Two such programs which nothing calls by that name are not refused: HRLHLHCLANU008 forbids two programs with the same program-name, and the literal after AS is not one. Two copies of a program with the same AS are the same case as two without it, so the run decides (CALLS-771 to 773). The translation to Java refuses the same statements.
- In the run, where the statement is executed, in Java too (`lookup`, `case_of_several`): a name in an item which several programs have, a name which several separate programs (HRLHLHCLANU008), contained programs (HRLHLHPDFX02) or entry points have without AS, no such program, a program called again while it is active, a parameter passed in another way than the header has.
- `check --for run,compile` warns of each such statement without AS (`shared_names`, ID `run.program.shared-name`), as two files can each bring their own copy of a program and the statement may never be executed.
- A `CANCEL` of a program which is active ends the run (HRLHLHPDF805; CALLS-032, 033, 384, 388, 389, 400), in Java too: `Running::is_cancelled` tells which programs can be active there, and `Cobol.checkNotRunning` asks in the run. For IBM a program which nothing calls dynamically, as the main program, is left as it is (CALLS-760).
- Java refuses in the translation what its fields cannot show, such as arguments shorter than their parameters and null addresses. In the table such rows have `no` for Java.

Java alone refuses a CALL which gives an object reference that would have to be shared, as it is no `Cobol.Area` (CALLS-433). For INVOKE, and for a CALL of a name in an item, the run stops there, as the method or program is only known then (CALLS-434, CALLS-455, CALLS-463). It also refuses RETURN-CODE BY REFERENCE where the copy can be told (`tells_register`): a contained program changes one of the two and uses the other, by the name (CALLS-436), by a CALL without RETURNING or GIVING, which sets it (CALLS-440, CALLS-441), by STOP RUN, which reads it (CALLS-443), or by the end of a further contained program or of itself called again, which reads it (CALLS-452, CALLS-453); or it is given twice (CALLS-442, CALLS-447). The other registers and index-names are refused by the same check (CALLS-457 to 459, 473, 474). Each file has a LINAGE-COUNTER of its own (CALLS-468), which Java cannot set by a parameter (CALLS-469). The order of the statements does not count, so that some programs which would be right are refused too (CALLS-456).

## Known limits

The rows with the state `defect` are wrong or not yet executed; the page of each tells what is expected. Rows with `unsettled` have no page which decides them; `no-test` are forms which are not looked at.
