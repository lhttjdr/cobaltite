# CALL, parameters and the end of the run

## Purpose and limits

A CALL and the program it calls: how arguments are passed, what comes back, the state of a program between two calls, ENTRY, EXTERNAL, scope and recursion, and the exit status of the run. For Micro Focus, with rows for IBM and GnuCOBOL where they are measured or on a page. The operand of `GIVING` after GOBACK, EXIT PROGRAM and STOP RUN is in [giving.md](giving.md), the item after RETURNING in the data flow in [returning-item-flow.md](returning-item-flow.md).

Cases: [cases/calls.tsv](cases/calls.tsv). The programs are in `apps/cobaltite-cli/tests/call_cases.txt`: the case `calls-012` there is the row CALLS-012. A case which is a known defect in one of the three ways has `wrong` for it.

## Parts

| File | What it has | Used by |
| --- | --- | --- |
| `crates/cobaltite-ir/src/calls.rs` | How each argument is passed (`passed`), which calls are refused, the system area | run, compiled, Java |
| `crates/cobaltite-ir/src/conventions.rs` | The call convention 1024 | run, compiled, Java |
| `crates/cobaltite-interp/src/lib.rs` | `call`, `leave`, `cancel` | run |
| `crates/cobaltite-llvm/src/emit.rs` | `call_program`, `call_found_to` | compiled |
| `crates/cobaltite-java/src/calls.rs` | `call_one`: what is given, the call, what comes back; `moves_of_given`: the MOVE to RETURN-CODE | Java |
| `crates/cobaltite-java/src/sharing.rs` | Which arguments something else can see during the call (`find_held`), and which of these have to be a `Cobol.Area` | Java |
| `crates/cobaltite-java/src/procedures.rs`, `Cobol.java` | `main` of a translated program, `StopRun`, `Cobol.ends` | Java |

## Data and states

- The name in a literal of a CALL is without the spaces and nulls around it, so `z"SUB"` is SUB and `c"SUB\n"` is not. `name_in` of `crates/cobaltite-semantics/src/calls.rs` tells the graph and `check` the same name as the run takes (`called_name` of `cobaltite-rules`), or that it is not known.
- RETURN-CODE is an item of each outermost program. It is zero when the program is first entered (HRLHLHCLANU020). A contained program uses that of its container; the page does not tell the two apart (CALLS-012).
- The system area takes what a program gives back; it is described in [giving.md](giving.md).
- In Java a program is an object with fields. An argument is copied into a field and back, unless both are known to be one storage: then they share a `Cobol.Area`. They are when two names of the storage can be used during the call and one of them changes it. `sharing.rs` follows the storage of each argument through all `CALL` and `INVOKE` of the run until nothing is added: the same item twice, records in SAME RECORD AREA, GLOBAL and EXTERNAL items, data of an object, and WORKING-STORAGE of a program which is called again. READ of an EXTERNAL file fills the record which the programs share, also in a program which does not name it (CALLS-438).

## Steps

1. The arguments are passed, then the program runs from its start or its ENTRY.
2. When it comes back, the item after GIVING gets the system area. Without GIVING, RETURN-CODE of the caller gets it as a MOVE. In Java the parameters which are copies are stored back before that, so that an argument which also is after GIVING, or RETURN-CODE as an argument, has what was given back. A parameter which only EXEC SQL sets comes back too (`changed_in`, `Sql::each_changed`).
3. In Java an argument with a subscript which the call can change (`can_move`) is found before the call, and its subscript kept in a local variable (`held_place`), as the parameter is the occurrence of the time of the CALL.
   What can be executed during a CALL is found in one place, `executed.rs`: what is called and invoked, and the GLOBAL declaratives of the programs around, each a piece of its own with what it performs and calls (CALLS-448 to 451). `can_move`, `tells_register`, what decides on sharing, the rules of a run and `Running` all use it.
   `Running` has what can be called or cancelled while it is running. By CALL alone that is refused before the run (`World::reached`); through a declarative, a method or the class library it is only known then, so Java counts these programs (`Cobol.enters`) and ends the run with the words of the interpreter (CALLS-464, 465, 470 to 472, 499 to 501). All which starts a program counts it: a CALL, `enter` for an entryCallback, `main` (CALLS-503) and the test runner (CALLS-504). A RECURSIVE one gets a frame of its own (CALLS-467, 502).
4. The end of the first program or STOP RUN in any program ends the run: files are closed, and the system gets the exit status.

## Pointers in Java

What a pointer has is not followed. A record which is where a pointer says can be each storage whose address some program takes, and each other such record (`by_pointer` in `sharing.rs`). An argument which can be so is shared where the called program, or one which that calls, uses such a record and one of the two is changed (CALLS-475 to 481, 485 to 496, 498); the subscript of an argument is kept from before the CALL (CALLS-479, CALLS-488). An argument with an address which no pointer reaches there is shared without need, which changes no result (CALLS-493).

The names are not taken as names of one storage inside the called program, as that would refuse programs whose pointers never say so. DIVIDE only takes another order (CALLS-497). MOVE and STRING do this (`can_touch`):

1. MOVE takes the sender once, before the first item, where an item before the last can change it (`sent.rs`; CALLS-560 to 567, 580 to 585, 610 to 612). For GnuCOBOL a plain item is read again for each target, in all three ways, and its length found again where an OCCURS DEPENDING ON tells it (`Operand::is_read_again` of cobaltite-ir; CALLS-603 to 605, 616, 617). One with a subscript or reference modification is taken once (CALLS-606, 618).
2. MOVE of Micro Focus asks when the program runs whether the item starts within the sender (HRCDRHCDIR8G; CALLS-568 to 579, 613, 614). An item before that one can have changed what is moved then (CALLS-608).
3. STRING puts one item after the other into the target, and sets the pointer at the end (`string_by_items`; CALLS-586 to 594). Its subscripts and functions are those of the beginning.
4. A MOVE which clears the target of a STRING, or the counter of INSPECT, stays (CALLS-595, 596).
5. A zoned number which a pointer can reach keeps its characters (CALLS-597).
6. Whether a zoned number of GnuCOBOL shares bytes with the item is asked when the program runs (`Cobol.shareBytes`, CALLS-609).

IBM calls the result unpredictable where a sender and an item share storage, and Micro Focus undefined. Such rows are `unsettled`: the three ways only agree.

A pointer can also be in a table, EXTERNAL, redefined, of ALLOCATE or from `SQLADR` (CALLS-511 to 514, 516). SET ADDRESS OF and ADDRESS OF a GLOBAL record in a contained program are refused (CALLS-483, CALLS-484), and so is passing it to a parameter whose address is used (CALLS-507).

## The exit status

| End of the run | Status |
| --- | --- |
| GOBACK, or the end of the text, of the first program | what it gives back, else its RETURN-CODE |
| STOP RUN | RETURN-CODE of the program which has the statement, whatever the first one has (HRLHLHPDFC06) |
| STOP RUN GIVING | the number given |
| A run-time error | 3, whatever RETURN-CODE has |

On UNIX the system keeps the low 8 bits. Windows takes the whole number: `run` gives it with `std::process::exit` at the very end (`run::ended`), as `ExitCode` has only 8 bits; compiled programs and Java give the number to the system on both. The numbers on Windows are not measured with cobc (CALLS-326, CALLS-330): they follow from the exit status of 32 bits which Windows has.

In Java, `StopRun` carries the status through the programs which are still active to `main`. `main` takes it whenever any program of the run can give one, as the first program need not name RETURN-CODE itself. The class library does not know a RETURN-CODE, so the program or method which called it puts in its own (`StopRun.in`).

## Decisions

- **A CALL by a name in an item is not refused in Java for a program it may never reach.** What a program gives back is moved by its kind when it has come back; one which is no number ends the run there and not before it.
- **A compiled program looks whether the called one is active after the arguments** (`cbl_called_again`), as the interpreter does, so that a missing argument is told first. How the program is called is noted before them (`cbl_calls`).
- **What a run needs of the description is looked at before the first program starts**, in the order of the interpreter: EXEC CICS and EXEC DLI program by program, then EXEC SQL (`needs` of the metadata), then the EIB of the first program (`first_needs_cics`). Ruled out: to end at the first EXEC, which runs what is before it.
- **The storage of a call of a recursive program is forgotten where that call has it** (`forget_local`): in the program's memory for the first call, else in the last of its `activations`.
- **An INVOKE which goes on after a method has its own position.** After the initialization of a class, and after each method in COBOL which the class library calls, the run goes back to the block of the INVOKE (`Frame::again`, `Machine::repeats`) and executes only its end again; compiled programs tell the position anew at the label `again`. Ruled out: to go on within the end of the method, whose position the message then had.
- **Nothing is written in Java behind a CALL which cannot come back**, as `javac` refuses statements which are never reached. The same holds behind a loop whose condition has only numeric literals and never ends it (`go_on`, CALLS-425); one which `constant` does not compute goes through `Cobol.holds`, whose value `javac` does not know (CALLS-445).
- **An error of what comes back has the place where the program was left**, as `run` finds it there: that of the `GOBACK` or `EXIT PROGRAM`, or the last character of the statements where control comes to their end (`end_of_statements` of cobaltite-ir). In Java the CALL finds it, so the program called keeps the place (`leftAt`), but only one which can give back something that a CALL cannot take (`World::find_told`).
- **The first program has no arguments** unless a description of the input gives them. In Java `main` sets the field `argumentsGiven` to 0, which a CALL sets to the number of its arguments, and the checks of `missing.rs` do the rest. Where a check could come too early or not at all, `main` refuses the run instead of going on with an empty item.
- **A check put before a statement does not overtake an error which `run` finds earlier**: `missing.rs` lists what the interpreter does up to the use of the parameter (`Step`), and where the argument is missing Java does that first (`Cobol.missing`, `Cobol.failure`).
- **What only a CALL which is made refuses, Java refuses when it is made**: an argument which is not passed as the header has it (`passed` of cobaltite-ir) becomes a `throw` at the CALL, so that a program which never gets there runs.

## Refusals

What a CALL refuses before the run is in `check_parameter_count`, `check_returning` and `check_return_codes` of `crates/cobaltite-ir/src/calls.rs`.

Java alone refuses a CALL which gives an object reference that would have to be shared, as it is no `Cobol.Area` (CALLS-433). For INVOKE, and for a CALL of a name in an item, the run stops there, as the method or program is only known then (CALLS-434, CALLS-455, CALLS-463). It also refuses RETURN-CODE BY REFERENCE where the copy can be told (`tells_register`): a contained program changes one of the two and uses the other, by the name (CALLS-436), by a CALL without RETURNING or GIVING, which sets it (CALLS-440, CALLS-441), by STOP RUN, which reads it (CALLS-443), or by the end of a further contained program or of itself called again, which reads it (CALLS-452, CALLS-453); or it is given twice (CALLS-442, CALLS-447). The other registers and index-names are refused by the same check (CALLS-457 to 459, 473, 474). Each file has a LINAGE-COUNTER of its own (CALLS-468), which Java cannot set by a parameter (CALLS-469). The order of the statements does not count, so that some programs which would be right are refused too (CALLS-456).

## Known limits

Rows with the state `defect` are known wrong results or valid code which is refused; `no-test` are forms which are not looked at or not yet done.
