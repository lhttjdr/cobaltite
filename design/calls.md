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
| `crates/cobaltite-java/src/procedures.rs`, `Cobol.java` | `main` of a translated program, `StopRun`, `Cobol.ends` | Java |

## Data and states

- RETURN-CODE is an item of each outermost program. It is zero when the program is first entered (HRLHLHCLANU020). A contained program uses that of its container; the page does not tell the two apart (CALLS-012).
- The system area takes what a program gives back; it is described in [giving.md](giving.md).
- In Java a program is an object with fields. An argument is copied into a field and back, unless both are known to be one storage: then they share a `Cobol.Area`.

## Steps

1. The arguments are passed, then the program runs from its start or its ENTRY.
2. When it comes back, the item after GIVING gets the system area. Without GIVING, RETURN-CODE of the caller gets it as a MOVE.
3. The end of the first program or STOP RUN in any program ends the run: files are closed, and the system gets the exit status.

## The exit status

| End of the run | Status |
| --- | --- |
| GOBACK, or the end of the text, of the first program | what it gives back, else its RETURN-CODE |
| STOP RUN | RETURN-CODE of the program which has the statement, whatever the first one has (HRLHLHPDFC06) |
| STOP RUN GIVING | the number given |
| A run-time error | 3, whatever RETURN-CODE has |

On UNIX the system keeps the low 8 bits.

In Java, `StopRun` carries the status through the programs which are still active to `main`. `main` takes it whenever any program of the run can give one, as the first program need not name RETURN-CODE itself. The class library does not know a RETURN-CODE, so the program or method which called it puts in its own (`StopRun.in`).

## Decisions

- **A CALL by a name in an item is not refused in Java for a program it may never reach.** What a program gives back is moved by its kind when it has come back; one which is no number ends the run there and not before it.
- **A compiled program looks whether the called one is active after the arguments** (`cbl_called_again`), as the interpreter does, so that a missing argument is told first. How the program is called is noted before them (`cbl_calls`).
- **What a run needs of the description is looked at before the first program starts**, in the order of the interpreter: EXEC CICS and EXEC DLI program by program, then EXEC SQL (`needs` of the metadata), then the EIB of the first program (`first_needs_cics`). Ruled out: to end at the first EXEC, which runs what is before it.
- **The storage of a call of a recursive program is forgotten where that call has it** (`forget_local`): in the program's memory for the first call, else in the last of its `activations`.
- **An INVOKE which goes on after a method has its own position.** After the initialization of a class, and after each method in COBOL which the class library calls, the run goes back to the block of the INVOKE (`Frame::again`, `Machine::repeats`) and executes only its end again; compiled programs tell the position anew at the label `again`. Ruled out: to go on within the end of the method, whose position the message then had.
- **Nothing is written in Java behind a CALL which cannot come back**, as `javac` refuses statements which are never reached.

## Refusals

What a CALL refuses before the run is in `check_parameter_count`, `check_returning` and `check_return_codes` of `crates/cobaltite-ir/src/calls.rs`.

## Known limits

Rows with the state `defect` are known wrong results or valid code which is refused; `no-test` are forms which are not looked at or not yet done.
