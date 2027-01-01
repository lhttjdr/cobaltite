# Compiling programs: how it works

How `cobaltite compile` makes native programs with LLVM, for those who change it.

Related: [java](java.md) · [compatibility](../dialects/compatibility/README.md) · [all docs](../README.md)

`cobaltite compile` makes a native program of COBOL programs, with LLVM. What is supported is in
[compatibility.md](../dialects/compatibility/README.md#compiling-programs), the rest is refused. This is for those who change `crates/cobaltite-llvm` and
`crates/cobaltite-native`.

## Use

    cobaltite compile PROG.cbl SUB.cbl --dialect IBM -o prog
    ./prog < input

The program does what `cobaltite run` does with the same sources: the same output, files,
messages and exit code.

- It takes the options of `cobaltite run` for reading the sources (`--dialect`, `--preprocess`,
  `-I`, `--project` and so on), and `--switches`, which the program then has at first.
- The first program is the main one; programs which call each other have to be compiled
  together.
- What is not compiled yet is refused with the position of the statement,
  `not supported when compiling: …`, and nothing is written then.

### When the program runs

What `cobaltite run` gets when the program runs, the program gets when it is executed:

- Its arguments are those after its name (`ACCEPT … FROM ARGUMENT-VALUE` and the like).
- `COBALTITE_DEBUGGING=1` switches on `USE FOR DEBUGGING`, as `--debugging` does. `0`, or no
  such variable, leaves it off; any other value ends the program before it starts.
- `COBALTITE_INPUT=case.toml` gives a [description of the input](../using/input/README.md), as `--input` does
  (see below).
- `COBALTITE_MCS` gives the message control system as `--mcs` does: a file, or a host with a
  port.
- `COBALTITE_STARTED_BY` and `COBALTITE_STARTED_BY_TERMINAL` are `--started-by` and
  `--started-by-terminal`.

The description of the input is read with `cobaltite-description`, which the interpreter uses
too. It gives:

- the values for `ACCEPT`;
- the date and time with `tick`;
- the switches (instead of those which the program was compiled with);
- `debugging`;
- the arguments, the environment and the files;
- the messages of the communication module (`communication`);
- what the first program is called with (`parm` and `parameters`);
- what programs which are not there do (`calls`).
- With `opentp1` it implements the single-process base of OpenTP1 (see below).

As with `--input`, there cannot be arguments or `COBALTITE_DEBUGGING` then, and what was in the
description but not needed is reported at the end.

Parts of the description for particular statements, as for `cobaltite run`:

- With `sql` the description has the answers to `EXEC SQL`, as for `cobaltite run`. A program
  with `EXEC SQL` needs a description, or else it ends before it starts, as `cobaltite run`
  does.
- With `cics` it has what CICS gives, as for `cobaltite run`, for the commands which compiled
  programs have (see below).
- With `ims` it has what IMS gives for `EXEC DLI`.
- With `keys` it has what is typed on the screen, and the screens are written to the standard
  output, as for `cobaltite run` without a terminal.
- Without `keys` the screen is the terminal, when the standard input and output are one, as for
  `cobaltite run`; without either, a statement on the screen ends the run.

### clang, LLVM and the runtime

- `--clang <file>`: the clang to use, or else the one which `COBALTITE_CLANG` names, or else the
  one on the `PATH`. clang compiles the LLVM IR and links the program.
- `--native-lib <file>`: the runtime, `libcobaltite_native.a` (`cobaltite_native.lib` on
  Windows). By default it is the one next to the `cobaltite` executable, which is where
  `cargo build -p cobaltite-native` puts it.
- `--emit-llvm`: only write the LLVM IR, to `<program>.ll`, and do not call clang.
- `--optimize <level>`: the optimization level which clang gets, `0`, `1`, `2`, `3`, `s`, `z` or
  `fast`; `-O2` if not given.

LLVM is not linked into cobaltite, and does not have to be built with it: any clang of LLVM 17
or later will do, as the IR uses opaque pointers. The tests use the official build of LLVM 20.1.8
for Linux.

The program is linked with `-O2` (or `--optimize`), and stripped but on Windows, with the
libraries of the system which the runtime needs. It is tested on Linux and Windows;
[Windows](#windows) tells what is known there.

`--native-lib` may also be a shared library (`libcobaltite_native.so`): the program is linked
against it and finds it at run time by the rpath of its folder. The tests on Linux make it once
from `libcobaltite_native.a` (with clang `-shared -Wl,--whole-archive`), and link each program
against it with `--optimize 0`: linking against the archive takes 0.5 s per program, against the
library 0.1 s, and without optimization clang compiles a large program three times faster. The
programs do the same (tests/native/mod.rs).

## How it is made

```
sources ──cobaltite run's front end──▶ cobaltite_ir::Program ──cobaltite-llvm──▶ .ll ──clang──▶ program
                                                                                            ▲
                                                           libcobaltite_native.a ───────────┘
```

`cobaltite-llvm` gets the same programs as the interpreter, from `cobaltite_ir::lower()`, and
writes LLVM IR as text. What the generated code does itself:

- **Data.** Each program has its memory as a global array, `@m<n>`, with the initial values of
  the intermediate representation. An `INITIAL` program, and those in it, also have a constant
  copy, `@first<n>`, which they are made anew from after they came back.
- **What each call has of its own.** `LOCAL-STORAGE`, the item after `RETURNING` in the header,
  and the copies `BY CONTENT` and `BY VALUE` which a `RECURSIVE` program makes for the programs
  it calls are `Program::local`: as at first in every call, and of each call of its own. For Micro Focus the item after
  `RETURNING` is instead one more parameter, the item of the `CALL` or `INVOKE` (HRLHLHDPF602,
  `Program::returning_storage`); its own storage serves only a method which the class library calls.
  The index of a table in `LOCAL-STORAGE` or `LINKAGE` of a program with its own call is in
  `Program::local` (the index of each call below), and so are the places which a statement keeps
  while it runs (as the count of `PERFORM … TIMES`, the result of a section or the conditions of
  an `IF`) where the program can be called while it is running.
  - After `cbl_enter`, `cbl_activation` makes them as at first from `@first<n>`: in `@m<n>` for
    a call of a program which is not active, and in storage of the runtime for a call of a
    `RECURSIVE` one which comes before the program came back.
  - The function of the program asks the runtime where its call has them (`cbl_local`,
    `%local`), and places there go from that instead of `@m<n>`; `cbl_came_back` gives that
    storage up.
  - The interpreter does the same with `Frame::local` and `area_at`.
  - The frame of a `PERFORM` keeps the count of `TIMES` and the parameters of a section which
    performs itself with `cbl_save_frame` before it and gives them back with `cbl_restore_frame`
    after it; a range of `Program::frames` is taken from the storage of the call where it is in
    `Program::local`, else from the memory of the program.
- **Pointers.** An address is not one of the machine but one of
  `cobaltite_runtime::pointer::Addresses`, which the interpreter uses as well.
  - A record of a program (`ProgramMeta::records`, from `cbl_memories`), an `EXTERNAL` record,
    what the first program is called with, or what `ALLOCATE` gave gets one when it is first
    asked for (`cbl_address_of`). One of storage which is gone is given again only when no unused one is left.
  - A record which is where a pointer says is found with `cbl_based`, which also tells how many
    bytes there are, for the same check as of a parameter.
  - Storage which is gone loses its addresses: what a call has of its own, as `cbl_came_back`
    gives it up, `CANCEL` and `FREE`, and the copies `BY CONTENT` after the call
    (`cbl_forget_copy`). Parameters which were there get `@cbl_gone`, which the code checks for
    before it uses one. For that the runtime knows what each call has (`cbl_frame_enter`) when a
    program has pointers.
  - A program with pointers is not called again before it came back, as in the interpreter.
  - A pointer to a program has an address of the same `Addresses`: `cbl_program_address` finds
    the program for `SET … TO ENTRY` when the statement is executed, as `CALL` of a name in an
    item does, and decides with `cobaltite_runtime::pointer::entry`, as the interpreter, what it
    has the address of (one which a description of the input tells of as well).
  - [MF] `cbl_outermost_address` is that of `ADDRESS OF PROGRAM`: it finds separate programs alone, and gives 0 for an unknown name, with a warning when the program ends.
  - A `CALL` through it asks `cbl_called` which program that is, and switches over the programs
    as for a name in an item.
  - `CANCEL` takes the address of a program away (`Addresses::cancelled`) where the rules of the
    program which cancels say so.
- **Flow of control.** Each program is an LLVM function, `@p<n>`, whose basic blocks are those
  of the intermediate representation, `b<id>`.
  - `IF`, `EVALUATE`, `GO TO`, `GO TO … DEPENDING ON` and `ALTER` are branches and switches.
  - `PERFORM` keeps its stack in the runtime (`cbl_perform`, `cbl_return`), as the interpreter
    does, so that a `PERFORM` which overlaps another one ends where the interpreter would end
    it; the jump back is a switch over the blocks which a `PERFORM` can return to.
- **CALL and CANCEL.** A `CALL` of a literal is resolved when compiling, with the same function
  as the interpreter's (`cobaltite_runtime::programs::find_program`).
  - A `CALL` of a name in an alphanumeric item asks the runtime (`cbl_find_program`), which has
    the names, the programs around each and `COMMON` in the metadata, and the code switches over
    the programs to the call of the one found.
  - The arguments are an array of pointers and an array of lengths: how many bytes the program
    may use from there.
  - Whether the arguments go with the parameters, `BY VALUE` or not, and whether the bytes of a
    copy `BY VALUE` are to be in the other order (`cbl_reverse`), is found when compiling, with
    the interpreter's function (`cobaltite_ir::passed`), and so is whether `RETURNING` goes with
    the program (`cobaltite_ir::check_returning`); where they do not, the code ends the run with
    the interpreter's message.
  - With `RETURNING` what the program gives back is moved to its item, as with `MOVE`,
    but for Micro Focus, where both are the same storage; else the
    RETURN-CODE of the program which was called becomes that of the caller: its bytes, or as with
    `MOVE` where the two describe it otherwise (`cobaltite_ir::is_same_number`), as in two dialects.
  - Whether a program has come back, was called, and is to start anew is kept in the runtime:
    - `cbl_calls` ends the run for a program of IBM which is called both with a literal under
      `NODYNAM` and dynamically, and `cbl_called_again`, after the arguments, for one which is
      called before it came back unless it is `RECURSIVE`, as the interpreter does;
    - `cbl_enter` tells whether the program is to start anew, as it is `INITIAL`, in one, or was
      cancelled, and then the code copies its data as they were at first and undoes what `ALTER`
      did. Where a program which is called again while it is running has `ALTER`, `cbl_enter`
      keeps the values of the call around on `Ctx::altered[id]` (a stack for each program beside
      `activations`) and sets the `GO TO`s to -1; `cbl_came_back` takes them off. The table of
      `cbl_alters` tells where these globals are, also in a recursive program without links of
      CICS.
  - A program which is not there can be one which a description of the input tells about:
    `cbl_described` tells whether it is, and then the code finds the arguments `BY REFERENCE`
    and `cbl_described_call` sets what the description says, with the functions of
    `cobaltite_description::given`, which the interpreter uses too. For that the metadata has
    the items of the programs which call others that are not there, and of those around them.
  - `CANCEL` (`cbl_cancel`) closes the files of the program and of those in it, which start anew
    at the next call, and does nothing to a program of IBM which has only been called with a
    literal under `NODYNAM`.
- **Places.** An item is its program's array at an offset.
  - Subscripts go through `cbl_occurrence`, which checks them, and reference modification
    through `cbl_part`.
  - Where `OCCURS DEPENDING ON` moves a place or changes its length, the code computes what is
    left out count by count, as the interpreter's `within` does, and `cbl_occurrences` checks
    each count.
  - A parameter which the program was not called with, or which is too short, ends the run with
    the message of the interpreter.
  - A parameter of a program around this one (a `GLOBAL` item in its `LINKAGE SECTION`) is in
    the last call of that program which has not come back, as the interpreter's `parameter`
    finds it: the code asks the runtime for it (`cbl_frame`), which knows what each call has
    (`cbl_frame_enter`) when there are programs in others. A description of the input which
    names such an item finds it in the same way.
- **Numbers in the code.** Arithmetic goes through the runtime (`cbl_n_item`, `cbl_n_binary`,
  `cbl_store` and the like), with the numbers which the interpreter computes with. Where that
  can be found to be the same when compiling, the code does it itself, with integers of 128 bits
  (`cobaltite-llvm`'s `emit/inline.rs`).
  - In the code: `COMPUTE`, `ADD`, `SUBTRACT` and `MULTIPLY` with or without `ROUNDED` and
    `ON SIZE ERROR`, comparisons of numbers, and subscripts, when all items are binary
    (`BINARY`, `COMP`, `COMP-4`, `COMP-5`, `COMP-X`), zoned (`DISPLAY`) or packed (`COMP-3`)
    numbers, and the operators are `+`, `-` and `*`.
  - Division is in the code only by a constant which is not zero, and only where the rules limit
    the decimals of a quotient to its form, which is what IBM does: GnuCOBOL and Micro Focus
    compute quotients with 38 and 40 decimals, which 128 bits do not hold.
  - Each expression has the bounds of its values, from the bytes of its items as the runtime
    reads them; it is only done if no value can get past 38 digits, nor past the digits of the
    form where the rules compute with decimals of limited digits, so that nothing can fail or be
    cut off but where the item is stored.
  - A sum has the decimals of the operand which has more of them, a product those of both, a
    quotient those of its form; where an item has fewer decimals than the value, they are cut
    off, and where it has more they are filled with zeros.
  - `ROUNDED` shifts half of the last decimal to be cut off away from zero before cutting, as
    `Number::put` rounds.
  - `ON SIZE ERROR` asks of the value, before it is stored, whether the item holds it, by the
    same digits or bytes as below, a signed item of whole bytes having a range which is not the
    same either way of zero. A value which fits is stored in the code; one which does not goes
    back to the runtime as a literal (`cbl_n_literal`), and `cbl_store` then takes the path the
    size error always took, so that the code does not have the runtime's rules twice.
  - What is stored is done as `cobaltite_runtime::Number::put` does: without a sign the absolute
    value, the digits of the picture for `BINARY` under `TRUNC(STD)` and the like, and else what
    fits the bytes.
  - Zoned and packed items are read and written as `Number::get` and `Number::put` do it, with
    the sign in the first or the last digit, in a character of its own, or in the last half
    byte; bytes which are not a number end the run as `cbl_n_item` ends it (`cbl_not_a_number`).
  - A subscript is only in the code if it has no decimals. A subscript which is not within its
    table ends the run with the message of `cbl_occurrence` (`cbl_bad_occurrence`). Subscripts
    within an expression which the runtime computes are left to it, as after a fault it does not
    check them.
  - Not done at all:
    - where a program follows undefined bytes, as the runtime forgets them when it stores
      something;
    - with `USE FOR DEBUGGING`;
    - when `COBALTITE_NO_INLINE` is set when compiling, which the tests use.
- **Order.** The interpreter finds each place when a statement comes to it, which matters where
  a subscript depends on what the statement stored before, as in `UNSTRING … INTO I A(I)` of
  GnuCOBOL. Where the dialect evaluates it once at the beginning (`run.string-subscripts`), its
  value is kept in an item of the program's own before the statement. Statements whose operands are found as they go on
  (`STRING`, `UNSTRING`, `INSPECT` and intrinsic functions) are thus several calls: one to
  start, one for each operand right after the code found it, and one to end.
- **Independent segments.** Where the rules renew them, a way from one segment into an
  independent one goes through a block which resets what `ALTER` did there, as the interpreter's
  `renew_segment` does; going back from a `PERFORM` does not.
- **Declaratives.** After a statement on a file, `cbl_declared` tells which declarative the
  status asks for, as `connection::done` decides; it is performed like a paragraph, and the
  return from it is to the statement after the one which failed.
  - A declarative of a program around the one of the file (`USE GLOBAL`) is in the other
    function: the function of a program which has such declaratives takes their number as its
    last argument (-1 for a call), goes to the declarative, and returns at its end, when
    `cbl_return` gives `DECLARED`.
  - It gets what that program was called with, which the runtime keeps from the call
    (`cbl_frame_enter`, `cbl_frame`), as the interpreter's frame for it has it.
  - Whether a declarative is needed before it has come to its end is found over all calls which
    have not come back (`cbl_performing`), as each keeps its `PERFORM` statements with the
    runtime.
- **USE FOR DEBUGGING.** A section for debugging is performed with `cbl_debug`, which keeps the
  conditions about the last statement until it comes back; the condition whether to perform one
  (`cbl_debugs`) is the switch and that none is performed in the program already.
- **EXTERNAL data and files.**
  - Which EXTERNAL records of the programs are the same is found when compiling, with the
    interpreter's functions (`cobaltite_ir::externals`); each is a global, `@x<n>`, of the
    largest size.
  - The EXTERNAL files with the same name are one file of the runtime.
  - Whether the sizes and descriptions go together depends on which program is called first, so
    the runtime checks that when a program is called for the first time, with what the compiler
    found for each two descriptions, as the interpreter does.
- **EXEC SQL.** The runtime executes a statement (`cbl_sql`) with `cobaltite_description::sql`,
  which the interpreter uses too: the statement and its parts are `cobaltite_runtime::sql`,
  generic over the place of a host variable, and the shared code reaches storage through its
  `Memory` trait.
  - The metadata has each statement with its cursor and the SQLCA of its program, whose places
    are an index into a table of the statement, with the name and the description of each.
  - As the interpreter finds a place only when the statement uses it, which can be after it put
    something into storage, such as the count of `OCCURS DEPENDING ON` which a `FETCH` sets
    before the host variable after the table, the code gives with the statement a function of
    its own, `@sql<n>`, which the runtime calls when it uses a place. It finds it as any other
    statement of the program does, with what this call of the program has, and so with
    subscripts, reference modification, `OCCURS DEPENDING ON`, pointers and the parameters of
    the program and of those around it, and ends the run as the interpreter does, such as for a
    parameter which the program was not called with.
  - For a host variable of a table the runtime gives the occurrence, which is then the innermost
    subscript; for one of hexadecimal floating point the function gives its value as the
    arithmetic of the program computes it, as the interpreter does.
  - The places which an `SQLDA` points to are found as the interpreter finds them, with the
    addresses of `cobaltite_runtime::pointer`, and the value of one of hexadecimal floating
    point with the numbers which the metadata names for that arithmetic.
  - `WHENEVER` asks how the last statement ended (`cbl_sql_ended`).
- **OpenTP1.** A `CALL` of a program of OpenTP1 (`cbl_opentp1_call`) uses `cobaltite_description::opentp1::execute`, which the interpreter uses too, with `Around`, `Session` and `Files`. A description must be single-process (`OpenTp1::is_single_process`: no `requests`, service program of RPC or XATMI, MCF or DAM/TAM files); a description outside it ends before the program starts with `not supported: [opentp1] in the description of a compiled program` (`OPENTP1_NOT_YET`), before `texts_in_ebcdic`. The compiler stores literal `CALL`s of refused programs in `Meta::opentp1_refused` (`Meta::VERSION` 56); at the start the order is: mq refused; for a single-process description, opentp1 refused (EBCDIC, then literals) and `Files::new` (S1 has no file); the mq client open; then, for a description outside the single-process base only, the D2 refusal (before `texts_in_ebcdic`). A single-process description is never refused at D2 and reads no file. The hook is `emit/opentp1.rs` and `native/opentp1.rs`; arguments use the shared `Argument` and `Args` of `native/args.rs`. The end of the run calls `opentp1_ends` in `cbl_stop`.
- **EXEC CICS.** The runtime executes a command (`cbl_cics`) with
  `cobaltite_description::cics::exec`, which the interpreter uses too: the command is
  `cobaltite_runtime::cics::Command`, generic over what its options have, and the shared code
  reaches storage, the EIB and the description through its `Executes` trait.
  - As for `EXEC SQL`, the metadata has each command with its options as indexes into a table of
    places, and the code gives with it a function of its own, `@cics<n>`, which finds a place
    when the runtime uses it: where it is, how far its record goes on from there (as for
    `COMMAREA` with the length `EIBCALEN`), the number which the program computes for it, or its
    address.
  - Names which are literals or figurative constants are known when the program is compiled, and
    so are the fields of the record of `SEND MAP FROM`.
  - The EIB is the EXTERNAL record `DFHEIBLK`, and the first program starts as the program of a
    transaction, with the COMMAREA of `cics.commarea`. A program for CICS which `CALL` calls
    gets the EIB and DFHCOMMAREA first (`cbl_cics_called`).
  - `HANDLE CONDITION`, `HANDLE AID` and `HANDLE ABEND` go to labels: what the runtime gives
    after a command can be the number of the block of one, and the code goes there; an abend
    which nothing handles ends the run with its message.
- **LINK, XCTL and RETURN.** The runtime keeps the link levels, as the interpreter does.
  - For `LINK` it starts a level and gives the number of the program, which the code after the
    command calls, with what the runtime has for it (`cbl_cics_arguments`), as the main program
    of its run unit: `EXIT PROGRAM` goes on there.
  - `XCTL` and `RETURN` do not jump: the runtime notes how far the programs leave (`unwinding`
    in `cobaltite_native::cics`), and each function leaves when a command or a call gives that
    (`cbl_unwinding` after a `CALL` and after a declarative of an outer program), with what it
    does when it leaves otherwise: the end of its `PERFORM`s and of its frame.
  - The code after the `LINK` asks the runtime what then (`cbl_cics_linked`): on after it, on
    leaving, or the program which `XCTL` started in the level, which it calls in turn; `main`
    does the same at link level 0 (`cbl_cics_main`).
  - `RETURN` at link level 0 ends the run with the `RETURN-CODE` of the program there, whose
    place the metadata has, unless a task which `START` started comes after this one (see
    below).
  - An abend whose label of `HANDLE ABEND` is in a program which started the current one by
    `LINK` makes the programs leave in the same way, up to that one, which goes to the block of
    the label after the `LINK`.
  - In the interpreter each level has its programs and EXTERNAL records in new storage. A
    compiled program has one memory, `@m`, so a level which uses a program that a level before
    it uses (`Ctx::load`) keeps what that one has, and the program starts as at first, from
    `@first`; when the level ends it is put back. That is its bytes, where `ALTER` made its
    `GO TO`s go (the globals `@alt`, which `main` tells the runtime of with `cbl_alters`), its
    files, and what the runtime knows of its calls (`crate::levels`).
  - An EXTERNAL record starts with zeros, as in the interpreter. A program which only a level
    that is gone used starts anew the next time, and its files are closed at the end of the run,
    as the interpreter's stay open until then.
  - Two cases cannot be done so and end the run with "not supported":
    - the storage of the program has the COMMAREA of a link level, which the level before must
      see as it is;
    - or an address of it was given, which would then be that of the other storage.
- **START.** The tasks which `START` started come after the first one, one at a time, in the
  order of the interpreter's (`cobaltite_description::cics::exec::Tasks`).
  - When a task ends with a task to come, as its program at link level 0 comes back, by `RETURN`
    there, or by `STOP RUN` in any program (`cbl_stop_task` instead of `cbl_stop` when a program
    has `START`), the programs leave up to `main` as for `RETURN` in a level, and
    `cbl_cics_main` starts the next task and gives its program, which `main` calls at link level 0.
  - What the programs and EXTERNAL records of the task before had is gone, as at the end of a
    level, and so is the storage of `GETMAIN` and `ALLOCATE`: they start as at first.
  - The last task ends the run with the `RETURN-CODE` of its program.
- **EXEC DLI.** The runtime executes a command (`cbl_dli`) with
  `cobaltite_description::dli::exec`, which the interpreter uses too, through its `Executes`
  trait. The command is `cobaltite_runtime::dli::Command`, and its places are found as those of
  `EXEC CICS`, by a function `@dli<n>` of the code.
  - The masks of the PCBs are storage of the runtime: a batch program gets them as its
    parameters, in the order of the PSB.
  - When the run ends as it should (`cbl_stop`) what the program did is committed, and the
    messages go out; a sync point of CICS commits or rolls back too, as `EXEC DLI TERM` does.
  - `CALL 'CBLTDLI'` and `CALL 'AIBTDLI'` are calls of programs which are not there: before
    `cbl_described`, the code asks `cbl_is_dli` whether one is a call of DL/I, as the
    interpreter does, and if it is, `cbl_dli_call` does it with where all its arguments are and
    their names. A first one which is a binary number is the count of the rest. The call asks
    itself for the bytes which it uses, as the routines of the library do.
- **The screen.** `DISPLAY` and `ACCEPT` on the screen, the `SCREEN SECTION` and `CALL X"AF"` of
  Micro Focus are executed by the runtime (`cbl_screen`) with `cobaltite_description::screens`,
  which the interpreter uses too, through its `Executes` trait, for both the rules of Micro
  Focus and those of GnuCOBOL.
  - The statement is `cobaltite_runtime::screen::program`, as the interpreter has it, with the
    numbers of places, which are found as those of `EXEC CICS`, by a function `@scr<n>` of the
    code.
  - `DISPLAY`, `ACCEPT` and `STOP` with a literal for the console go to the screen while it is
    used, as in the interpreter, so `cbl_display_end` and `cbl_pause` take the program.
  - The terminal is `cobaltite_console::Console`, which `cobaltite run` uses too; it is as
    before again when the run ends, before what the run says at its end.
- **XML and JSON.** `JSON GENERATE`, `JSON PARSE` and `XML GENERATE` are executed by the runtime
  (`cbl_markup`) with `cobaltite_description::markup`, which the interpreter uses too, through
  its `Executes` trait.
  - The statement is `cobaltite_runtime::markup`, as the interpreter has it, and its places are
    found by a function `@mk<n>` of the code, as those of `EXEC CICS`, which also gets the
    numbers of occurrences: an item of a group is found by the numbers of the occurrences of the
    tables around it, which the runtime gives, and the first subscripts of its place are those
    numbers (`cbl_given_occurrence` checks each as a subscript). The runtime gets the other
    subscripts of the group from the code too.
  - Of `XML PARSE`, `cbl_xml_start` starts the document, and at the end of the block which looks
    for the next event `cbl_xml_event` tells whether there is one: then the code performs the
    processing procedure, which comes back to that block, as `PERFORM` does; else the statement
    ended.
  - The runtime keeps the documents as the interpreter does, by the depth of calls and the stack
    of `PERFORM` of the call.
- **Objects.** Native OO COBOL of Micro Focus is executed as `cobaltite run` does it. Not yet
  compiled: the object-oriented COBOL of IBM.
  - The runtime has the objects, the class object of each class, and the object of each method
    which has not come back (`objects.rs`, as the interpreter's `objects.rs`); an object
    reference has the number of its object, so that "hash" gives what it gives with
    `cobaltite run`.
  - The data of an `OBJECT` or `CLASS-OBJECT` paragraph is that of the current object, which
    `cbl_object_data` gives; `@m<n>` of such a paragraph stays as at first, and each object
    copies it, once for a class and the one it inherits from `WITH DATA`.
  - `INVOKE` asks `cbl_invoke`, which finds the method by its name, in the order of the
    interpreter, does what Base and Behavior of the class library do, and tells which method the
    code calls, as a program with the arguments of `CALL`; the code switches over the methods
    which can have the name. Before the first message to a class, `cbl_invoke` tells the code to
    call the program of the class, its `PROCEDURE DIVISION`, and then to execute the `INVOKE`
    again.
  - A method starts with `cbl_self`, which puts the object into `SELF` and its class object into
    `SELFCLASS`, and `cbl_method_back` ends it. `ProgramMeta::unit` tells the runtime the
    classes and methods.
  - What the other classes of the class library and the NilObject do is the class library in
    `cobaltite-runtime` (`objects.rs`), which the interpreter has too: `cbl_invoke` gives it the
    arguments with bits of `SHAPE_*`, which tell what each item is, and the item after
    `RETURNING`, so that it checks them as `run` does.
  - Callback, entryCallback and the ExceptionManager are in `objects/callbacks.rs`, as the
    interpreter has them: for `invoke` of a Callback or entryCallback, and for "raiseException"
    of Base, whose exception handler is a Callback, `cbl_invoke` gives `LEFT_CALL` times the
    number of programs plus the method or program to call, whose arguments are the addresses
    which `cbl_left_arguments` gives, the stored ones first, and the code calls it as a program,
    with the item after `RETURNING` of the `INVOKE`; an `INVOKE` whose method can be one of
    these has those cases too. Each argument tells the runtime how it is passed, as BY CONTENT
    and BY VALUE are refused where the interpreter refuses them, and SUPER gives `SELF`, which
    the exception handler gets.
  - SortedCollection is in `objects/sorted.rs`: to ask its sort method, or "lessThanOrEqual" of
    an element, `cbl_invoke` gives `SORT_CALL` times the number of programs plus the method,
    which the code calls with the two object references, gives what it gives back to
    `cbl_sort_answer` as a number, and executes the `INVOKE` again, which goes on with the sort,
    as in the interpreter.
  - A `CALL` of a program which is not there asks `cbl_extension` first whether it is a class
    extension, whose methods it registers.
- **The report writer.** It is lowered to ordinary statements and `PRINT`, as for the
  interpreter, and `cbl_print` and `cbl_print_page` print.
- **The end.** `main` calls `cbl_start`, tells the runtime where the memory of each program and
  each EXTERNAL record is (`cbl_memories`), calls the first program with the parameters which a
  description gives it (`cbl_parameters`, with the items of that program in the metadata), and
  then `cbl_stop` with its RETURN-CODE.

Everything else is a call of the runtime: numbers, `MOVE`, comparisons, `DISPLAY`, `ACCEPT` and
files. Nothing is done inline which could do something else than the interpreter.

## The runtime

`cobaltite-native` is a static library which exports `extern "C"` functions, `cbl_*`. They do
what the interpreter does by calling the same Rust functions:

- those of `cobaltite-runtime` (`statements.rs`, `strings.rs` and `calls.rs` have those which
  were moved out of the interpreter for this);
- and of `cobaltite-ir` for decisions which depend on the rules (`arithmetic.rs`: with which
  kind of numbers to compute).

A change of how a statement behaves is thus made once.

What the runtime has to know, and the program does not, is in the **metadata**:

- the descriptions of items (`Kind`);
- the rules and the collating sequence of each program;
- constants, texts, positions and files;
- the switches at first;
- what each call of an intrinsic function is.

`cobaltite-llvm` writes it with postcard into a global array, and `cbl_start` reads it; the code
refers to its parts by index. The format is `cobaltite_native::Meta`, with a version which the
runtime checks, as a program and its runtime have to be of the same version of cobaltite.

### The ABI

- All functions take the context which `cbl_start` gives back, `ctx`, unless they are about
  `PERFORM`.
- Booleans are `i1 zeroext`; `u32` is `i32`, `u64` is `i64`.
- Numbers are handles, `i32`, into an arena of the context, which `cbl_at` empties at each
  statement. The kind of number, `ty`, is 0 for 40 digits, 1 exact, 2 floating point and 3
  decimal, as `cobaltite_ir::arithmetic::Numbers` decides for each computation.
- A source is a tag, an index, a pointer and a length:
  - an item (tag 0, the index of its `Kind`);
  - a constant (1, the index in the metadata);
  - or what a function gave in this statement (2, which `cbl_at` forgets too).

| Function | What it does |
| --- | --- |
| `cbl_start(meta, len) -> ctx` | Reads the metadata, and opens the standard input and output. |
| `cbl_at(ctx, position)` | The statement which is executed now, for messages. |
| `cbl_fail(ctx, text)` | Ends the run with a message: exit code 255, on Windows 32, for [a run-time error of Micro Focus](../using/status.md#a-run-time-error-ends-with-255), else 3. |
| `cbl_run_time_error(ctx, text)` | The same for a run-time error whose text the compiler makes. |
| `cbl_stop(ctx, kind, ptr, len)` | Closes files and ends with the RETURN-CODE at `ptr`. |
| `cbl_n_literal`, `cbl_n_item`, `cbl_n_binary`, `cbl_n_negate`, `cbl_n_decimal`, `cbl_not_a_number` | Numbers. |
| `cbl_arithmetic`, `cbl_computed`, `cbl_store`, `cbl_compute_start`, `cbl_compute_end` | Arithmetic statements, with `ON SIZE ERROR`. |
| `cbl_limited_division`, `cbl_whole_quotient`, `cbl_remainder`, `cbl_puts_remainder` | `DIVIDE … REMAINDER`. |
| `cbl_area_kept` | Whether the last `WRITE` left the record area as it is, so that `FDCLEAR` of Micro Focus does not clear it. |
| `cbl_outcome`, `cbl_succeed` | Whether the last statement failed, for `ON SIZE ERROR`, `AT END` and the like. |
| `cbl_occurrence`, `cbl_bad_occurrence`, `cbl_occurrences`, `cbl_part`, `cbl_beyond_parameter`, `cbl_missing_parameter` | Places. |
| `cbl_order`, `cbl_order_floating`, `cbl_compare`, `cbl_class`, `cbl_characters`, `cbl_switch`, `cbl_target` | Conditions, and `GO TO … DEPENDING ON`. `cbl_compare` takes the program, for its collating sequence. |
| `cbl_set_switch` | `SET` of a switch. |
| `cbl_fill` | `INITIALIZE` of an item whose length changes. |
| `cbl_move_from`, `cbl_move_to` | `MOVE` of an item or a constant, to one or more items. |
| `cbl_display_item`, `cbl_display_constant`, `cbl_display_end` | `DISPLAY`. `cbl_display_end` takes the program, as the console is on the screen while it is used. |
| `cbl_accept`, `cbl_accept_clock` | `ACCEPT` of a line, or of records of 80 characters; of the date, the day or the time. |
| `cbl_string_start`, `cbl_string_item`, `cbl_string_pointer` | `STRING`. |
| `cbl_unstring_start`, `cbl_unstring_delimiter`, `cbl_unstring_more`, `cbl_unstring_field`, `cbl_unstring_end`, `cbl_unstring_count` | `UNSTRING`. |
| `cbl_inspect_start`, `cbl_inspect_start_text`, `cbl_inspect_operand`, `cbl_inspect_phrase`, `cbl_inspect_search`, `cbl_inspect_tallied`, `cbl_inspect_put` | `INSPECT`. |
| `cbl_call_begin`, `cbl_call_number`, `cbl_call_text`, `cbl_call_currency`, `cbl_call_integer`, `cbl_call_seconds` | The arguments of an intrinsic function, in the order of `cobaltite_ir::NumberCall::steps` and the like. |
| `cbl_every_begin`, `cbl_every_table`, `cbl_every_texts`, `cbl_every_numbers` | The arguments which the subscript `ALL` stands for. |
| `cbl_number_function`, `cbl_n_from`, `cbl_text_function`, `cbl_as_stored`, `cbl_result_part`, `cbl_display_result` | Intrinsic functions, and what is done with what they give. |
| `cbl_shown_begin`, `cbl_shown_again`, `cbl_call_shown`, `cbl_every_shown`, `cbl_shown_argument` | `DISPLAY` of the argument which `MAX`, `ORD-MAX`, `MEDIAN`, `ABS` and the like stand for, for GnuCOBOL: the number which picks it, then what `DISPLAY` shows of each argument, with the random numbers as they were before, as the interpreter computes them twice. |
| `cbl_open`, `cbl_page`, `cbl_open_page`, `cbl_close` | Opening and closing files. `cbl_open` gives true when the file has a LINAGE clause, whose values the program then evaluates and gives `cbl_page`, before `cbl_open_page` ends the `OPEN`. |
| `cbl_read`, `cbl_write_begin`, `cbl_write`, `cbl_rewrite`, `cbl_delete`, `cbl_start_key`, `cbl_unnamed_key`, `cbl_unlock` | The statements on records, of sequential, line sequential, relative and indexed files. `cbl_unnamed_key` comes before a `READ` or `START` without `KEY` of a file with `NOKEYCHECK`. `cbl_write_begin` takes the advancing, and with LINAGE `cbl_page` follows it, as the interpreter evaluates them before the record. |
| `cbl_sort_begin`, `cbl_sort_using`, `cbl_sort_records`, `cbl_sort_giving`, `cbl_sort_end`, `cbl_release`, `cbl_return_record`, `cbl_stop_sort`, `cbl_sort_table` | `SORT` and `MERGE`, with `cobaltite_runtime::sorting`, which the interpreter uses too. The keys are in the metadata; SORT-RETURN is given as an item, with a null pointer if the program does not have it. `cbl_stop_sort` gives the block after the `SORT` if the program put 16 in SORT-RETURN, and leaves what was performed for it. |
| `cbl_some_undefined`, `cbl_used`, `cbl_used_behind`, `cbl_answered`, `cbl_used_by_answer`, `cbl_defines`, `cbl_writing`, `cbl_read_marks`, `cbl_read_refused`, `cbl_carry_take`, `cbl_carry_put` | Bytes which `READ` left undefined, by the rules of `cobaltite_ir::undefined`, only for a program with a file which can have them: the check of a place which is used (places are looked for only while something is undefined), `INITIALIZE`, the record of the `WRITE` or `REWRITE` which follows, the marks after a `READ` (and the end of the run after a shorter record of an outer program's `GLOBAL` file or of an `EXTERNAL` file, which are not followed), and those which a `MOVE` of characters carries from its sending item to each receiving item. No statement takes all marks: they go where a value is stored, where storage is gone, and at a `CALL`, `INVOKE` or `EXEC CICS LINK` in its `BY REFERENCE` arguments (the `COMMAREA` of `LINK`), and those of the `RETURNING` item where it gets its value; what is after an argument in its record is checked when it is known what is called, for a program with a longer parameter (`cbl_used_behind`), and for `[[calls]]` to the end of the record (`cbl_used_by_answer`); DL/I and MQ ask themselves for the bytes they use (`cbl_dli_call`, `cbl_mq_call`); at other `EXEC CICS` commands and at `EXEC DLI` the names and numbers in items are checked first; they and `EXEC SQL` forget no marks in advance, as the runtime removes the marks of the bytes which CICS, DL/I and SQL put where it puts them, and checks exactly the bytes which they take from storage where it takes them. The functions which put something into storage remove the marks there themselves. |
| `cbl_declared`, `cbl_perform_declarative`, `cbl_performing` | Declaratives: which one the last statement asks for, and the `PERFORM` of it, which is the return to the statement after the one which failed. `cbl_performing` looks at all calls which have not come back. |
| `cbl_declaring`, `cbl_frame_enter`, `cbl_frame_leave`, `cbl_frame` | A declarative which a program in the one which has it performs: the call of the function of that program for it, and what that program was called with. |
| `cbl_performs`, `cbl_performs_end`, `cbl_perform`, `cbl_return` | The stack of `PERFORM` of a call of a program, which the runtime knows the program of. `cbl_return` gives `DECLARED` at the end of a declarative which the call is for. |
| `cbl_save_frame`, `cbl_restore_frame` | The frame of a `PERFORM`, which keeps the count of `TIMES` and the parameters of a section which performs itself: keeps the ranges of `Program::frames` before it and gives them back after it; a range in `Program::local` is taken from the storage of the call, else from the memory of the program. |
| `cbl_debug`, `cbl_debugs` | `USE FOR DEBUGGING`: the `PERFORM` of a section for it, which keeps the conditions about the last statement, and whether to perform one. |
| `cbl_outside_operand`, `cbl_outside`, `cbl_choose_argument` | The arguments, the command line and the environment, with `cobaltite_runtime::outside`, which the interpreter uses too. |
| `cbl_print`, `cbl_print_page` | The lines and pages of a report. |
| `cbl_invoke`, `cbl_self`, `cbl_method_back`, `cbl_object_data`, `cbl_set_object`, `cbl_set_class`, `cbl_same` | [MF] `INVOKE`, the start and the end of a method, the data of the current object, `SET` of object references, and whether two refer to the same object. |
| `cbl_pause` | `STOP` with a literal, after the `DISPLAY` of it; it waits for a line only if there is an operator, as the interpreter does, and on the screen while it is used. |
| `cbl_screen`, `cbl_accept_escape_key` | `DISPLAY` and `ACCEPT` on the screen and `CALL X"AF"`: statement `n` of the metadata, with the function which finds where its places are, as for `cbl_cics`. And `ACCEPT … FROM ESCAPE KEY` of GnuCOBOL. |
| `cbl_markup`, `cbl_xml_start`, `cbl_xml_event`, `cbl_given_occurrence` | `JSON GENERATE`, `JSON PARSE`, `XML GENERATE` and `XML PARSE`: statement `n` of the metadata, with the function which finds where its places are, as for `cbl_cics`, which also gets the numbers of occurrences (`cobaltite_native::markup::MarkupLocate`); `cbl_xml_event` gives whether the processing procedure is performed for another event. |
| `cbl_receive`, `cbl_message_count`, `cbl_send_advances`, `cbl_send_lines`, `cbl_send`, `cbl_purge`, `cbl_switch_paths` | The communication module, with `cobaltite_mcs::cd`, which the interpreter uses too. The program gives the area of the CD; its name and direction are in the metadata. The number of lines of `ADVANCING` is only evaluated when they count, as `cbl_send_advances` tells for an item at the end. |
| `cbl_is_new`, `cbl_initial_cd` | The area of a CD with `INITIAL` when its program is made anew; in the program which the run starts with it tells what the run was started for. |
| `cbl_find_program`, `cbl_no_program`, `cbl_calls`, `cbl_called_again`, `cbl_enter`, `cbl_came_back`, `cbl_leave`, `cbl_cancel` | `CALL` and `CANCEL`, with `cobaltite_runtime::programs`, which the interpreter uses too. `cbl_came_back` is after what the program gives back was taken, `cbl_leave` after it was put where it goes. |
| `cbl_with_1024` | Before a `CALL` of a name in an item, which no program has, with the call convention 1024 of Micro Focus: ends the run if it is a routine of the run-time system (`UCA021`), as `cobaltite_description::services` tells the interpreter too. |
| `cbl_returning_from` | Before a routine of the run-time system does anything, where its `CALL` has an item after `RETURNING`: ends the run (`UCA040`), as `cobaltite_description::services` tells the interpreter too. At the level which accepts it the program goes on, and the warning comes when the run ends. |
| `cbl_activation`, `cbl_local` | What each call of a program has of its own: making it as at first for a call, and where the last call which has not come back has it. |
| `cbl_reverse` | The bytes of a copy `BY VALUE` in the other order. |
| `cbl_get_address`, `cbl_outermost_address`, `cbl_put_address`, `cbl_address_of`, `cbl_based`, `cbl_based_address`, `cbl_moved_address`, `cbl_allocate`, `cbl_free`, `cbl_forget_copy`, `cbl_beyond_address`, `cbl_storage_gone`, `cbl_program_address`, `cbl_called` | Pointers, see above. |
| `cbl_caller`, `cbl_caller_back` | Around a `CALL` and a `GLOBAL` declarative of an outer program: the stack of callers, as the interpreter's, for `MODULE-CALLER-ID`. |
| `cbl_described`, `cbl_described_call` | A `CALL` of a program which is not there, which a description of the input tells about. `cbl_described` takes how the `CALL` takes what it gives back (`RETURNS_NONE` and the like), and `cbl_described_call` the item of `RETURNING`, a null pointer without one. |
| `cbl_opentp1_call_kind`, `cbl_opentp1_refused_call`, `cbl_opentp1_call` | `CALL` of a program of OpenTP1: whether it is one (`0` none, `1` execute, `2` refused at the call), the refused-program text at the CALL's position, and the call with its argument arrays (`cobaltite_native::opentp1`, shared `Arguments` in `native/args.rs`), as `cbl_mq_call`. |
| `cbl_sql`, `cbl_sql_ended` | `EXEC SQL`: statement `n` of the metadata, with the function which finds where its places are (`cobaltite_native::sql::SqlLocate`) and what that gets of the call; and for `WHENEVER` whether the last statement ended with `NOT FOUND` (0), `SQLERROR` (1) or `SQLWARNING` (2). |
| `cbl_cics`, `cbl_cics_called` | `EXEC CICS`: command `n` of the metadata, with the function which finds where its places are (`cobaltite_native::cics::CicsLocate`) and what that gets of the call; it gives whether the program goes on (`GOES_ON`), leaves (`LEAVES`) or calls the program which `LINK` starts (`CALLS` minus the number of that program, see `cobaltite_native::cics::CALLS`). And a `CALL` of a program for CICS: what it uses of the EIB has to be known, and the first program of a source gets the EIB and DFHCOMMAREA first. |
| `cbl_cics_linked`, `cbl_cics_main`, `cbl_cics_arguments`, `cbl_unwinding`, `cbl_alters`, `cbl_stop_task` | The link levels and the tasks, see above: after the program of a level came back, at the `LINK` and in `main`, where the next task starts; what that program is called with; whether a program leaves after a call, or goes to its label of `HANDLE ABEND`; where the `GO TO`s which `ALTER` changes go, also in a recursive program without links of CICS; `STOP RUN` when a task comes after this one. |
| `cbl_dli` | `EXEC DLI`: command `n` of the metadata, with the function which finds where its places are, as for `cbl_cics`; the program goes on after it, or the run ends with the abend which its status gives. |
| `cbl_is_dli`, `cbl_dli_call` | A `CALL` of a program which is not there: whether it is `CALL 'CBLTDLI'` or `CALL 'AIBTDLI'` of DL/I, and that call, with the pointers, lengths and names of its arguments, and the kind of the first one if that is the count, a binary number, else `u32::MAX`. |
| `cbl_memories`, `cbl_parameters`, `cbl_parameter_addresses`, `cbl_parameter_lengths` | Where the memory of the programs and the EXTERNAL records is, and what the first program is called with, as the description tells. |

The statements on files take `Areas`, a structure of what the file needs of the program's
memory:

- the name in `ASSIGN` when it is an item;
- the FILE STATUS;
- the record area and a `Reach` for it;
- four items as pointer, length, index of the `Kind` and position of the name (the RELATIVE KEY,
  the item of `RECORD VARYING DEPENDING ON`, the item which receives the length read, and
  LINAGE-COUNTER), with a null pointer for those which the file does not have.

After the name, the FILE STATUS and each of the four items comes a `Reach`, for one which is in
a parameter:

- whether the program was called with all of it;
- the name for the message;
- the end of the item;
- the length of the parameter.

The runtime ends the run when it uses such an item and cannot, as the interpreter finds where an
item is only when it uses it.

For the same reason an item which is not always at the same place, and a record area which is
not at a fixed place, is `LOCATED` in its `Reach`. Items which are not always at the same place
are:

- subscripted;
- reference-modified;
- moved by `OCCURS DEPENDING ON`;
- in the `LOCAL-STORAGE SECTION`;
- in a record which is where a pointer says;
- or a parameter of a program around this one.

The runtime finds such an item each time it uses it, after what the statement did before, with a
function of the program for the file, `@loc<program>.<file>`. It gets which item it is
(`ASSIGNED`, `STATUS` and so on) and what the call of the program has (its arguments), and finds
the place with the same code as a statement does.

Then come:

- the index of the declaratives for the statement in the metadata: the declarative of each mode
  of `OPEN`, which `connection::done` chooses from;
- and that function with what it gets, or null pointers.

What the runtime does with a file is in `cobaltite_runtime::connection`, which the interpreter
uses too:

- `Connection` is the file of a connector with its mode and lock;
- `Opened` the sequential, keyed or sort file;
- `Shape` what opening needs to know, which `cobaltite_ir::shape` makes;
- and `done` what a status does: go on, perform a declarative, or end the run.

The signatures are in `DECLARATIONS` of `crates/cobaltite-llvm/src/emit.rs` and in
`crates/cobaltite-native/src/lib.rs`. The ABI is that of this version of cobaltite only: there
is no promise that programs which an older one compiled work with a newer runtime.

## Windows

The tests of GitHub Actions run on Windows (`windows-latest`), whose clang is on the `PATH`, so
`tests/compile.rs` compiles, links and executes its programs there as well, and they do what
`cobaltite run` does. What is known:

- **The code.** The LLVM IR has no target triple, so clang compiles it for the machine it runs
  on, `x86_64-pc-windows-msvc`. The calls of the runtime pass only pointers and integers of up
  to 64 bits, which the two calling conventions pass alike.
- **The runtime.** `cargo build --release -p cobaltite-native` on Windows makes
  `target\release\cobaltite_native.lib`, which `--native-lib` finds next to `cobaltite.exe`.
  - It has to be built for the same target as the program: with the Rust of
    `x86_64-pc-windows-msvc`, clang links with the linker and the libraries of Visual Studio
    (the Build Tools and the Windows SDK, which the Rust of that target needs anyway).
  - The Rust of `x86_64-pc-windows-gnu` would need clang for MinGW instead.
- **The link.** `cobaltite compile` gives clang the libraries of
  `cobaltite_cli::link::LIBRARIES`, which differ by the system.
  - On Windows they are also those which winapi names for crossterm, the screen of the runtime,
    such as `user32`.
  - On macOS rustc tells `-framework CoreFoundation` as well, which
    `cobaltite_cli::link::FRAMEWORKS` has.
  - A test checks on each system that they are those which rustc tells that the runtime needs:

        cargo rustc -p cobaltite-native --lib -- --print native-static-libs

  - `compile` has to tell nothing when it compiles a program of `tests/compile` but the rules
    which are only assumed, so the tests fail if the linker warns.
  - The library of Rust is built against the C runtime in a DLL (`/MD`, which
    `/defaultlib:msvcrt` in that list stands for), while clang for MSVC links the static one
    (`libcmt`) unless it gets `-fms-runtime-lib=dll`; whether the linker warns of that is to be
    seen in the tests of GitHub Actions.
- **The program.** Whether clang adds `.exe` to `-o prog` is still to be seen: the tests name
  programs without `.exe`, and Windows finds either. `-s` is not given on Windows, as the MSVC
  linker does not strip. The program gets its arguments from the library of Rust
  (`GetCommandLineW`), and finds its files with the paths and variables which `cobaltite run`
  uses.
- **The COBOL 85 test suite** has not been compiled on Windows.

## Tests

- `apps/cobaltite-cli/tests/compile.rs` compiles the programs in `tests/compile`, executes them,
  and checks that their output, messages, exit code and files are those of `cobaltite run`. It
  also checks:
  - that what is not supported is reported;
  - that the programs in `tests/inline` do the same with `cobaltite run`, compiled, and compiled
    with `COBALTITE_NO_INLINE`, with each of the rules in `tests/inline/rules` which
    `<name>.rules` names: of IBM, Micro Focus and GnuCOBOL, with binaries by the picture or by
    the bytes, and arithmetic which is limited, exact or of 40 digits.
- `COBALTITE_NIST_COMPILE=1` makes `tests/nist.rs` compile the programs of the COBOL 85 test
  suite instead of executing them with `cobaltite run`:

      COBALTITE_CLANG=…/clang COBALTITE_NIST_COMPILE=1 COBALTITE_NIST=NC \
          cargo test --release -p cobaltite-cli --test nist -- --nocapture

  - Those which are compiled have to give the rows of the tables of `cobaltite run`;
    `target/tmp/nist-compiled/<dialect>/messages.tsv` tells what keeps the others from being
    compiled, by how many programs it keeps.
  - A compiled program is taken away once its row is that of the table; only those which differ
    stay there.
  - A program which is not compiled for another reason than that it is refused, such as a full
    disk or a linker which failed, fails the test with its name.

Both build the runtime first. `tests/compile.rs` is skipped when there is no clang;
`tests/nist.rs` fails then, and when the runtime cannot be built, as compiling was asked for.
Without `COBALTITE_GOLDEN=full` it only takes a few programs, as without
`COBALTITE_NIST_COMPILE`.
