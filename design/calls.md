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
- RETURN-CODE of Micro Focus is an item of each program, also of a contained one. It is zero when the program is first entered (HRLHLHCLANU020), which calls `JSON-CODE` and `JSON-STATUS` implicitly GLOBAL, but not RETURN-CODE. So what a contained program sets reaches its container only by the end of the CALL, and GIVING keeps it away (CALLS-012, CALLS-955 to CALLS-971). For IBM it is implicitly GLOBAL in the outermost program (Enterprise COBOL 6.4 Language Reference, p. 24), and GnuCOBOL shares it too (cobc 3.2, measured): CALLS-972 to CALLS-974.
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

## Parameters named twice, and parameters which redefine

HRLHLHDPF602 lets a name stand twice in `USING` of the header, and lets a parameter have `REDEFINES`. It does not tell which argument counts where a name, or one storage, has two. HRLHLHPDF307 lets only what is in `USING`, and what is below it, be referenced: the form in the header does not allow every use of the item.

| Form | Micro Focus | IBM | GnuCOBOL |
| --- | --- | --- | --- |
| A name twice, two different arguments | the point UCA066, by default refused at the CALL; `unguaranteed`: the last argument (CALLS-073, CALLS-900) | the last value passed, p. 261 (CALLS-923) | refused before the run (CALLS-930) |
| `USING A B`, B redefines A, two different arguments | the point UCA067, by default refused at the CALL; `unguaranteed`: each name has its own (CALLS-072, CALLS-934) | each name has its own, p. 261 (CALLS-952) | refused before the run (CALLS-953) |
| `USING R1 R2`, two records of one FD, or of files with SAME RECORD AREA | the point UCA067 (CALLS-1040, CALLS-1044); `unguaranteed`: they stay one storage, which has the last argument (CALLS-1046) | not looked at | not looked at |
| Only B is a parameter | a program which uses A is refused, HRLHLHPDF307 (CALLS-936); one which does not runs (CALLS-937) | the same, p. 264 (CALLS-938) | refused before the run (CALLS-953) |

- **The point is at the CALL, not at the header.** The program is valid, and only a CALL with two storages for the name leaves something open. One argument, the same argument twice, or two which begin at the same byte are no doubt. `check` does not warn at the header yet (CALLS-933).
- A copy (`BY CONTENT`, `BY VALUE`, a parameter in WORKING-STORAGE) is a storage of its own, so two of them are two storages, also with the same value (CALLS-908, CALLS-909, CALLS-912).
- The message is given before the called program starts, and after the arguments are compared with the header, so that a missing or wrong argument is told first.
- **Before the run where it is known.** For a CALL of a literal whose arguments are items of the program itself, literals or copies, `refused_calls` compares them. A subscript, reference modification, an item of the linkage section, a name in an item or a pointer is only known at the CALL, and is asked there (CALLS-907, CALLS-918). So is OMITTED beside a parameter of the caller, or a copy of one: that may be omitted itself (HRLHLHPDF60L), and then both are nowhere (CALLS-1047 to CALLS-1049). So a CALL known to be doubtful stops the program also where control never reaches it.
- `taken` (`crates/cobaltite-ir/src/taking.rs`) puts the arguments in the order of `Program::parameters`, where each item is once. All three ways take them from there. Java cannot compare addresses while it runs, and refuses what is not known before (`crates/cobaltite-java/src/repeated.rs`). Java refuses the level `unguaranteed` of both points. `compile` refuses it where the source shows the two storages; otherwise the compiled program ends at the CALL.
- An item which is no parameter has the storage of the item it redefines, if that is a parameter (CALLS-940). A parameter which redefines has its own. So `SET ADDRESS OF` the item beside such a parameter would part the two or move both; for Micro Focus no page tells which, and it is refused (CALLS-946). For IBM an operand of `SET ADDRESS OF` can be used, and what redefines it (Enterprise COBOL 6.4 Language Reference, p. 264): with one such parameter both are one storage, a based record with the number of the parameter, which has the argument until its address is set (`redefining_parameter`, CALLS-1059, CALLS-1060). Several such parameters are refused (CALLS-1061).
- Outside the LINKAGE SECTION items with the same place stay one storage: the arguments are moved into it, one after the other (CALLS-947, CALLS-1041 to CALLS-1043).

## Parameters of a program for CICS

The CALL gives DFHEIBLK, DFHCOMMAREA and then the names written after USING, whatever the header has. `Program::parameters` has DFHCOMMAREA first, also where the header does not name it or names it later (CALLS-1034 to CALLS-1037).

- A header which names an item that redefines DFHCOMMAREA, and not DFHCOMMAREA, has two parameters with one storage: refused by `no_repeated_names` (CALLS-1062). With DFHCOMMAREA, or without USING, the item is the COMMAREA (CALLS-1063).
- The EIB is dropped before `taken` puts the arguments in order: it is no parameter, and with it every number would be one too high.
- The names of the header are numbered in the order of `parameters`, so that the order of the CALL is kept.
- An ENTRY without USING takes no arguments, also not the EIB; the program uses that of its last CALL (CALLS-1038, CALLS-1039). An ENTRY with USING is refused.

## Entry points with USING

- `Program::parameters` has the names of the header, each once; the number after them is the item of RETURNING, and then come the parameters which only ENTRY statements name, `Program::entry_parameters`. So what counts `parameters` as those of the header stays right. The header and each `Entry` have a list of their own (`Takes`): the number of the parameter, and `BY REFERENCE` or `BY VALUE`.
- Java refuses a program which has an ENTRY with USING: its parameters are fields of one object, which the header fills. The name of a call convention may stand before or after the literal (CALLS-1006). Not yet: a name of C and digits after the literal, of which the grammar takes the C alone (CALLS-1054).
- A CALL compares its arguments with the list of the entry point it found, by the same `passed` as for the header. The numbers which that list does not have get no argument.
- STICKY-LINKAGE (HRCDRHCDIR6S): without it all links go at each CALL; with `"1"` only those of the items in the list of the entry called; with `"2"` none (CALLS-990 to CALLS-996).
- An omitted argument is asked for by the list of the entry which is active (CALLS-986).
- Copies to WORKING-STORAGE and the FILE SECTION are made in a block in front of the first statement after the ENTRY, those of the header only when the program is called by its name (CALLS-272).
- Control which runs into an ENTRY ends the run, with USING as without it (CALLS-1012).
- IBM and GnuCOBOL: `ENTRY` is not executed, with or without USING (CALLS-1018, CALLS-1019).

`CALL PROGRAM` is the statement CHAIN of ACUCOBOL-GT, RM/COBOL and, with the directive DG, of Micro Focus (HRLHLHDDGI01U914). It is refused in every dialect: where the form does not exist, and where CHAIN is not executed (CALLS-1020, CALLS-1023, CALLS-1050 to CALLS-1052).

## Valid programs which look like refused ones

These have to go on running, or have to run, whatever is refused beside them.

| Looks like | But | Rows |
| --- | --- | --- |
| A parameter named twice | the same argument twice; one argument; none, and not used; the name once in the header and once in an ENTRY; a program which is never called; the name twice in the CALL and not in the header | CALLS-901, CALLS-902, CALLS-903, CALLS-904, CALLS-914, CALLS-916, CALLS-917, CALLS-920, CALLS-932, CALLS-931 |
| A parameter for CICS out of the order of the CALL | the header names DFHCOMMAREA last, first or not at all; an ENTRY without USING | CALLS-1034 to CALLS-1039 |
| An item which redefines DFHCOMMAREA in a program for CICS | DFHCOMMAREA is after USING, or nothing is | CALLS-1063 |
| SET ADDRESS OF an item which a parameter redefines | IBM, with one such parameter | CALLS-1059, CALLS-1060 |
| Two records as parameters | the same argument for both; only one of them is a parameter; two files with an area each | CALLS-1041, CALLS-1042, CALLS-1043, CALLS-1045 |
| OMITTED beside an argument | the other one is a parameter which is omitted itself | CALLS-1047, CALLS-1049 |
| ENTRY with the name of a call convention and USING | the convention is that of the header | CALLS-1006 |
| A parameter which redefines another one | only one of the two is a parameter and the other is not used; the item which is redefined is the parameter; the same argument for both; one in the header and the other in an ENTRY; never called | CALLS-935, CALLS-937, CALLS-940, CALLS-954, CALLS-947, CALLS-948, CALLS-949 |
| A register of the container used in a contained program | the container reads it after a CALL without GIVING; IBM and GnuCOBOL share it | CALLS-965, CALLS-966, CALLS-972, CALLS-973, CALLS-974 |
| An argument missing after ENTRY | it is not used; more arguments than names; STICKY-LINKAGE keeps the link | CALLS-988, CALLS-989, CALLS-991, CALLS-993, CALLS-994 |
| A parameter passed in another way than the header has | the ENTRY has it that way | CALLS-980 |
| The word PROGRAM after CALL | a mnemonic name before the name of the program; an item with that name after REMOVE | CALLS-1021, CALLS-1022 |
| ENTRY with RETURNING | format 2 in a prototype | CALLS-1013 |
| SET TO FALSE without a FALSE phrase | the name without it is set to TRUE | CALLS-1028 |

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
| A parameter named twice, or beside the item it redefines, is refused where a CALL gives it two storages | The form is valid (HRLHLHDPF602); a message of the compiler (0345, `emsynt.htm` of Server Express 4.0 SP2) forbids the name twice, and neither page tells the argument |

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

- In the lowering, so that nothing is executed: AS in a program within another one (HRLHLHPDFX02) or with a name which `MAPNAME` would change, a parameter in LOCAL-STORAGE (HRLHLHPDF306) or below level 01, one outside the linkage section with `STICKY-LINKAGE"2"` or for CICS, more than 62 names after USING for Micro Focus (CALLS-1015), `CALL PROGRAM` (CALLS-1020), `ENTRY` with `RETURNING`, and `CHAIN`, which is not yet executed.
- Before the run, in `refused_calls` of `crates/cobaltite-ir/src/conventions.rs`: a `CALL`, `CANCEL` or `SET … TO ENTRY` with a literal which is the name of several programs only because of AS (HRLHLHPDFX02; `is_shared_by_as`). Two such programs which nothing calls by that name are not refused: HRLHLHCLANU008 forbids two programs with the same program-name, and the literal after AS is not one. Two copies of a program with the same AS are the same case as two without it, so the run decides (CALLS-771 to 773). The translation to Java refuses the same statements.
- In the run, where the statement is executed, in Java too (`lookup`, `case_of_several`): a name in an item which several programs have, a name which several separate programs (HRLHLHCLANU008), contained programs (HRLHLHPDFX02) or entry points have without AS, no such program, a program called again while it is active, a parameter passed in another way than the header has.
- `check --for run,compile` warns of each such statement without AS (`shared_names`, ID `run.program.shared-name`), as two files can each bring their own copy of a program and the statement may never be executed.
- A `CANCEL` of a program which is active ends the run (HRLHLHPDF805; CALLS-032, 033, 384, 388, 389, 400), in Java too: `Running::is_cancelled` tells which programs can be active there, and `Cobol.checkNotRunning` asks in the run. For IBM a program which nothing calls dynamically, as the main program, is left as it is (CALLS-760).
- Java refuses in the translation what its fields cannot show, such as arguments shorter than their parameters and null addresses. In the table such rows have `no` for Java.

Java alone refuses a CALL which gives an object reference that would have to be shared, as it is no `Cobol.Area` (CALLS-433). For INVOKE, and for a CALL of a name in an item, the run stops there, as the method or program is only known then (CALLS-434, CALLS-455, CALLS-463). It also refuses RETURN-CODE BY REFERENCE where the copy can be told (`tells_register`): where the programs share it, as for IBM and GnuCOBOL, a contained program changes one of the two and uses the other, by the name, by a CALL without RETURNING or GIVING, which sets it, or by STOP RUN or the end of a further contained program, which read it; or it is given twice (CALLS-442, CALLS-447). The other registers and index-names are refused by the same check (CALLS-457 to 459, 473, 474). Each file has a LINAGE-COUNTER of its own (CALLS-468), which Java cannot set by a parameter (CALLS-469). The order of the statements does not count, so that some programs which would be right are refused too. With a register of its own in each program of Micro Focus a contained program can use only the parameter, so of these only CALLS-451 (the declarative is of the container) and a register given twice stay refused; for IBM and GnuCOBOL, which share it, the check stays.

## Known limits

The rows with the state `defect` are wrong or not yet executed; the page of each tells what is expected. Rows with `unsettled` have no page which decides them; `no-test` are forms which are not looked at.
