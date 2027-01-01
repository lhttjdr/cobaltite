# Conditions and control flow

Cases: [cases/control-flow.tsv](cases/control-flow.tsv), each with its program in `apps/cobaltite-cli/tests/control_cases.txt`.

## Purpose and limits

Relation, class, sign, switch and condition-name conditions, combined and abbreviated ones, IF, EVALUATE, PERFORM, GO TO, ALTER, EXIT, NEXT SENTENCE and SET of condition-names, by the rules of Micro Focus.

- SEARCH is with the tables, exceptions of files with the files, CALL and GOBACK with the calls.
- Statements for debugging and parameterized sections use the same PERFORM, and have no rows here.

## Parts

| Where | What | Used by |
| --- | --- | --- |
| `cobaltite-grammars/kg/Cobol.kg` | the forms of the statements and conditions | all |
| `cobaltite-ir/src/conditions.rs` | conditions: abbreviations, the kinds of operands, class and sign, WHEN | run, compile |
| `cobaltite-ir/src/statements.rs` | the statements, as blocks which end with an `End` | run, compile |
| `cobaltite-interp/src/lib.rs` | the active PERFORMs and where they come back | run |
| `cobaltite-runtime/src/performs.rs` | the same with a PERFORM-TYPE other than "MF" | run, compile |
| `cobaltite-llvm` | the same as machine code | compile |
| `cobaltite-java/src/procedures.rs`, `statements.rs` | methods and loops instead of blocks | java |
| `cobaltite-semantics/src/flow.rs` | the steps and what can follow each | check, lint, graph |
| `cobaltite-ir/src/lower.rs` (`Lifetime`, `Program::local`), `cobaltite-native/src/programs.rs`, `cobaltite-java/src/recursion.rs` | what each call of a program has of its own | run, compile, java |

## Data and states

- A procedure is a list of blocks. `End::Perform` goes to the first block of its range and names the last procedure of it; `End::Return` at the end of each procedure goes back or on.
- The active PERFORMs are a stack for each call of a program: which PERFORM, the last procedure, where to go on.
- With a PERFORM-TYPE other than "MF" each end of a range is a bucket (`Buckets`), whatever is on top of the stack.
- A PERFORM left by GO TO keeps its entry, also when it is executed again (`performs_stay`, the rule `run.performs-left`). For GnuCOBOL the count of TIMES is one for all executions of a statement (`stay-active-with-one-count`), else each has its own. For `-std=ibm` and `-std=mvs` it is one count too, and the end of any entry counts (`any-end-comes-back`). For dialects with `end-when-repeated` it ends the entry of the same PERFORM and all after it. At 10,000,000 entries the run ends with the text of the error 154.
- What a PERFORM keeps for its round, the count of TIMES or the locals of a parameterized section, is saved with the number of entries below it, so that what a GO TO left behind is not taken for it (`Kept`, `SaveFrame`, `RestoreFrame`). A GLOBAL declarative for a contained program is as a call of its program: the counts of TIMES are kept for it as one frame, and given back at its end (`Program::declared_counts`; in Java the fields for counts in `apart`; CTL-248, CTL-249, CTL-280).
- `Program::settings_at` tells for each statement and WHEN phrase whether OLDNEXTSENTENCE holds there; the flow analysis, `run`, compiled programs and Java all ask it.
- With `any-end-comes-back` the end of a procedure takes the last entry which ends there, and all after it (`Ends`, which finds it without looking at each entry). The PERFORM of a SORT procedure, of XML PARSE and of a declarative is an entry like others. A GLOBAL declarative for a contained program has a stack of its own, and an entry which was active when that program was called does not come back in it (CTL-242 to CTL-245): the frame of the declarative in run and compiled programs, in Java `CobolFile.Declarative.apart`, which puts the entries of `Cobol.Performs` aside. EXIT SECTION before an empty last paragraph goes to that paragraph in Java, with the mark that its end is passed (`leaves_through`, CTL-246).
- In Java a PERFORM is a call of a method. With `any-end-comes-back`, in a program where the end of another range than the innermost can be reached (`meets_other_ends`: a GO TO, EXIT SECTION, or a range over the end of another), every range goes through `perform`, `Cobol.AnyEnd` has the entries, and `Cobol.CameBack` leaves the calls down to the one which comes back.
- A program which has one that can be active within itself, or calls others, runs in a thread with a stack of 512 MB (`Cobol.nesting`); a full stack ends the run with a text for the error 154.
- `End::Altered` reads the last ALTER of its paragraph in this call. Of a program which has come back it stays until the program is cancelled.

## ALTER, for each call

**Each call begins with the GO TOs as they are written, and when it ends the call around it has its own changes again.** Micro Focus: "Whenever an instance of a function, method or program is activated […] the GO TO statements referred to by ALTER statements are set to their initial states" (`lyz1742953030681`, VC 12.0 en; HRLHLHCPRO01U958, ED 2.1 en); after EXIT PROGRAM the state of the caller "is identical to that which existed at the time it executed the CALL" (HRLHLHPDF907, ED 7.0 en).

| A call begins | GO TO which ALTER can change | When it ends |
| --- | --- | --- |
| of a program which has not come back | as written | the call around it has what it had |
| of a method, by each INVOKE | as written | the same; what this one changed is gone |
| of a function of the user | as written (MUF-076) | gone |
| of a program after it came back | as the last call left it: "the state of the program […] remains unchanged from its state when last exited" (HRLHLHPDF804, ED 7.0 en) | stays for the next CALL |
| after CANCEL, and of an INITIAL program | as written | |

The page on the active state says of a program too that each activation begins anew. That and HRLHLHPDF804 contradict each other for the fourth line; Cobaltite keeps the change there (CTL-405). Inside of a recursion they agree. The fourth line holds also for a program which is recursive, when no activation of it is running (CTL-443).

**A paragraph in an independent segment** (50 and above, where `run.independent-segments` renews them) is renewed by control which comes into the segment from elsewhere. Neither the CALL nor the way back from it is that: the call begins with all as written, and the one around it goes on in its segment with its changes (CTL-406).

**A USE procedure** is of the call in which it is executed (CTL-408). A GLOBAL one for a contained program is of the last call of its program (CTL-441).

### Where the change is

The change is no place in the memory of the program, so `Program::local` does not have it. Each way has its own store:

- **Run.** `Loaded::altered` has those of the call which is active. `Frame::altered: Option<HashMap>` has those of the call around: at the entry of a call the map is taken out of `Loaded` and an empty one is left, where the program has not come back (`enter_program_at`) or is a method (`enter`, `enter_method` of `objects.rs`). `None` in all other frames, also in that of a GLOBAL declarative. `leave` puts it back, and so does `unwind` of `cics.rs`, which ends calls without `leave`, from the innermost frame outwards. Frames of a link level which `unwind` drops go with it: their map is never written into the level which stays, also where that one has the same program loaded (CTL-444). `activate` clears the map as before.
- **Run, segments.** `renew_segment` is asked after a step only if the number of active calls (`callers.len()`) is what it was before it. The number of the program does not tell it, as it is the same on both sides of such a call.
- **Compiled.** `@alt<program>.<paragraph>` has those of the active call. `cbl_enter` of a program with `alters` whose `active` is above 1 puts their values on `Ctx::altered[id]`, a stack for each program beside `activations`, and sets them to -1; `cbl_came_back` takes them off. The table of `cbl_alters` tells where they are; it is emitted where a program has ALTER and is recursive, not only with links of CICS. `Below` of `levels.rs` has the stacks, as it has `activations`, and `restart_level` empties them. The entry of a method stores -1 behind `cbl_enter`, as `activate` does. Segments need nothing: a jump into one has its own label, a CALL has none.
- **Java.** `saveFrame` has the fields of ALTER and the field of the segment, and sets them to null and 0 for the new call, but only while an activation of the program is running (`Cobol.isRunning`, which `Cobol.enters` and `Cobol.leaves` count at every call of a program which can be called while it is running). When none is running, `saveFrame` gives null and the call begins as the program was last left, and `restoreFrame` does nothing (CTL-405, CTL-443). `restoreFrame` gives the fields back after a call which was running; a method has an object for each INVOKE.

### IBM: refused in a recursive program

**ALTER in a program with RECURSIVE, or in a method, is refused before anything runs** (`Lowerer::alter`, so in `run`, `compile`, `java` and `check --json --for`): "Do not use the ALTER statement in programs that have the RECURSIVE attribute, in methods, or in programs compiled with the THREAD option" (Enterprise COBOL 6.4 Language Reference, p. 317; the same in each edition which has RECURSIVE: 3.1 to 6.5, OS/390 and VM 2.2, Linux on x86 1.2, ILE COBOL 6.1 and 7.3). The condition is `is_recursive` and `Recursion::Recursive`, the value which only the rules of IBM have. The statement is refused where it stands, also if it is never reached.

`not supported: ALTER in R, which is RECURSIVE, as Enterprise COBOL does not allow it (Enterprise COBOL 6.4 Language Reference, p. 317). Use GO TO ... DEPENDING ON with an item of LOCAL-STORAGE, or an IF`; in a method `ALTER in a method, as …`.

A program with LOCAL-STORAGE and without RECURSIVE runs (CTL-412). The remedy which the message names runs: `GO TO ... DEPENDING ON` with an item of LOCAL-STORAGE (CTL-442). Programs with THREAD need RECURSIVE too (p. 103). Not yet: the other elements which the page names for a recursive program (p. 102), such as GO TO without a procedure-name.

## What each call of a program or method has of its own

**A call which begins before the one before it came back has its own index, its own count of `PERFORM … TIMES`, its own result of a section used as a function, and everything else a statement keeps for itself.** Micro Focus: an activated program is in its initial state, the PERFORM ranges are "contained in that instance" (`lyz1742953030681`, VC 12.0 en; HRLHLHCPRO01U958, ED 2.1 en), and the index of a table of LOCAL-STORAGE or LINKAGE is in local storage in a recursive program (HRLHLHPDF40F, ED 7.0 en, table 2, with each REENTRANT). IBM: "indexes are allocated on a per-invocation basis. Thus you must set the value of the index on every entry", for LOCAL-STORAGE, and for LINKAGE of methods and of programs with RECURSIVE or THREAD (Enterprise COBOL 6.4 Language Reference, p. 203). GnuCOBOL: the index of LOCAL-STORAGE is new at each CALL (measured with cobc 3.2).

### The place says whose it is

`Program::local` has the ranges of the memory which each call has of its own. Run and compiled programs read this one list. A place which is made without an item of the program (`counter`, `temporary` of `lower.rs`) takes a `Lifetime`, an argument without a default, so a new place does not compile without the answer:

| `Lifetime` | Meaning | In `Program::local` |
| --- | --- | --- |
| `Statement` | what a statement keeps while it is executed | if the program is recursive (`Lowerer::is_recursive`): else no second call can come between |
| `Call` | as at first at the start of each CALL | always, also where the program is not recursive |
| `Program` | one for all calls | never |

`counter` and `temporary` are the only functions which take new memory for such a place, and only they and the storage of records push into `local`: `for_the_call`, and the pushes of `any_length.rs` and `objects.rs`, go. `Lowerer::size` and `Lowerer::local` are private to `lower.rs`. `hidden` takes no memory; what uses it gives an address which is there.

| `Statement` | `Program`, and why |
| --- | --- |
| copies for CALL, held subscripts, arguments of prototypes, the short copy for BY VALUE (`calls.rs`, `held.rs`, `prototypes.rs`) | RETURN-CODE, SORT-RETURN and the registers of the screen (`register`): registers of the program |
| `(times)`, `(condition)`, `CUT`, the area after GIVING (`statements.rs`) | `RETURN_CODE_NUMBER`: read by the next operation, and compiled programs want it at a fixed place |
| `(function)`, `(argument)`, `(content)` of sections | `(value)` of sections: given to `(function)` before anything can CALL |
| `(occurrences)`, `(low)`, `(high)` of SEARCH | EXHIBIT: whether it was executed, and what it showed last (CTL-398) |
| copies and result of a function of the user (`activations.rs`) | LINAGE-COUNTER, the length of a record read, the record of a report or of an assigned file, the RDW: they go with the file, which is static (HRLHLHCPRO01U955, ED 7.0) |
| the class object and an argument of INVOKE | reports, DEBUG-ITEM, SQLCA, the DL/I interface block, registers of XML and JSON: one for the program |
| `(message)`, LENGTH OF, literals for EXEC CICS and EXEC DLI, what a screen takes, a pointer which a CALL passes | the pointer of a based record: a recursive program with one is refused when it is called again. NIL: nothing sets it |

`Call` are: the index of each call (below), the pointer of a BASED item in LOCAL-STORAGE, the length of an ANY LENGTH parameter, SELF and the registers of a method. They are in `local` today, but for the index.

Ranges which touch are joined when `Program` is made (`merged`), as `is_local` goes through the list at each access of the interpreter. The list has bytes, not items: what looks for items of LOCAL-STORAGE, as for data without a VALUE, asks the section of the item, and does not find these places.

### Whose an index is

One function of `cobaltite-semantics` answers it, `Program::index_is_of_each_call(index)`, with `is_recursive`, which moves there from the lowering and `is_seen_inside`. The lowering (the `Lifetime` of the index, `Call` or `Program`), Java (`data.rs`), `is_in_local_storage` (`reach.rs`) and the graph (`again.rs`, `is_kept`) all ask it. It is true where the table is

- in LOCAL-STORAGE, in every program, recursive or not. It is as at first at each CALL;
- in the WORKING-STORAGE of a Micro Focus method with OOCTRL(+W), which means LOCAL-STORAGE;
- in LINKAGE of a recursive program or a method. Recursive is, as elsewhere: RECURSIVE, which programs with THREAD of IBM need too (Enterprise COBOL 6.4 Language Reference, p. 103); for Micro Focus also a LOCAL-STORAGE SECTION, with or without items, in the program or one around it.

It is false for WORKING-STORAGE and FILE, for LINKAGE of another program, and for an EXTERNAL index (EXTINDEX).

### An index which was not SET in this call

**An index of each call has no value until the call gives it one. A use before that goes on with the bytes of the first CALL and is told by a warning; two uses stop the run: a subscript outside of the table, and SEARCH.**

| Dialect | What the pages say |
| --- | --- |
| Micro Focus | items of LOCAL-STORAGE without VALUE "are undefined" (HRLHLHCPRO01U052, ED 7.0 en), and DEFAULTBYTE "does not apply to items declared within the Local-Storage Section" (HRLHLHPDF306, ED 7.0 en). An index of LINKAGE is in local storage too (HRLHLHPDF40F) |
| IBM | "The initial value of an index at run time is undefined, and the index must be initialized before it is used as a subscript", by SET, PERFORM with VARYING or SEARCH ALL (Enterprise COBOL 6.4 Language Reference, p. 74) |
| GnuCOBOL | it is 1 (measured with cobc 3.2). So it has a value, and nothing of this section holds for it |

No page says what a use gives: the manuals of Micro Focus and IBM call the initial value undefined and say that the index must be initialized before it is used as a subscript, and their examples initialize it before use ([evidence](../docs/evidence/README.md#cobol-index-name-before-set)). The bytes are ours: 0 for IBM, the byte of DEFAULTBYTE for Micro Focus, as an index has them today at the first CALL. Another byte would change results without a gain, and no program can count on them.

**What gives the index a value**: SET … TO, VARYING and AFTER of PERFORM with FROM, SEARCH ALL. Not SET … UP BY or DOWN BY, nor SET X TO X: what comes out has no value either. SET Y TO X gives Y one: the use of X was told.

| Use of X without a value | Then |
| --- | --- |
| a subscript, alone or with `+` or `-` a number, outside of 1 to the size of the table | the run stops; it is a run-time error (status 255 for Micro Focus on UNIX, 32 on Windows, 3 for the other dialects), or a limit of ours where the program asks for no check (NOBOUND), with status 3 |
| SEARCH (format 1, serial; not SEARCH ALL, which gives the index a value and is in item 1 of How): it begins at X, the first index of the table, or at that after VARYING if it is one of the table | the run stops before anything is looked for, by a stop of ours with status 3 in every dialect and not a run-time error. "If, at the start of execution of the SEARCH statement, the index-name […] contains a value" (HRLHLHPDFC01, ED 2.1 en): AT END or a found element would go on into the program as a result |
| a subscript which lies in the table, as 8224 with OLDINDEX in a table of 9000 | told with the words for the table; the element of today |
| all others: SET N TO X, SET X UP BY, a condition, UNTIL, FROM of VARYING, a subscript with more than that in it | told; the number of today |

The words are one function, `index_not_set(index, table)` of `cobaltite_runtime::statements`:

- for a table (a subscript inside or outside the table, and SEARCH): `the index X is used for T, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before T is used, such as SET X TO 1 at the start`
- for the others: `the index X is used, but was not SET since this call began: each call has its own for a table of LOCAL-STORAGE or LINKAGE. SET X before it is used, such as SET X TO 1 at the start`

The warning is `run.data.undefined-bytes`, as for other bytes without a value ([checks-of-operations.md](checks-of-operations.md)): `cobaltite_rules::unspecified::tell("run.data.undefined-bytes", text)` records the text with how often it was reached, as the marks of undefined bytes of READ and ACCEPT do; nothing new in the way warnings are kept. The line is `warning: <text> (reached <count> times)`, run after the program and compiled programs and Java at the end (`told_line` of `run.rs`, `described.rs`, `Cobol.noted`); `run --json` gives one diagnostic for each distinct text, severity `warning`, kind `uncertain`, id `run.data.undefined-bytes`, `text` the words, with `position` the first place where it was reached, through the existing `place(program, position)` of the interpreter and `tell_of_run` of `run.rs` (its list gets `run.data.undefined-bytes`), as the other told warnings. So two uses with the same words (the same index, and the table or none) give one line with the total count; uses of different indexes, or of the same index for another table, another line. `tell` stays as it is for the others. A use is told where it is evaluated: `X > 5` behind an AND which is false is not told.

**Which indexes are looked at is known when the program is translated.** `indexes_without_set(program)` of `cobaltite-semantics` goes through the flow from each entry and stops at each step which gives X a value. X is looked at if a use can be reached so, with the statement of the use itself: `Program::index_uses` has the uses and their steps. A PERFORM which varies X does not count as a use of its own X, but for FROM. X is looked at too if a contained program uses it (GLOBAL), if the flow is not complete, or if it is asynchronous (declaratives, conditions of CICS). It is only asked for Micro Focus and IBM (the rules whose `run.recursion` is `micro-focus` or `local-storage`), and for an index of each call. The answer can be yes for a program which always has a value; it is never no for one which can be without. For all other indexes nothing is made: no byte, no operation, no code. So a program which SETs each index first is the same as without this section. **Rules without recursion** (`run.recursion` none or not-supported) have the same lifetime for the index of a table in LOCAL-STORAGE: `index_is_of_each_call` is true for LOCAL-STORAGE in every program, so it is new at each CALL and begins as at the first CALL today. The built-in rules which run a program and have such a recursion are GnuCOBOL and ISO 1985, where it begins at 1 (`initial_values()` with `FirstValue::Initialized` of rules/GC-run.toml; ISO 1985 extends GC), and RM/COBOL, where the four bytes of the index are spaces, 538976288 (`FirstValue::Spaces`; LRM p. 407, UG pp. 168, 205, 367). The bytes are ours: no page of these dialects was read on an index before SET. Nothing is warned and nothing stops (CTL-396 and CTL-422 for GnuCOBOL, CTL-425 for ISO 1985). RM/COBOL is not run with a CALL by its built-in rules: they have no value for `run.program-names`, so CALL is refused (URR042), and no case row observes an index there. Hitachi and Fujitsu have no complete run rules, and ACUCOBOL-GT, NonStop and ISO 2002 and later have no storage rules: programs of these dialects run only with `--rules`, and the rules given decide whether this section applies (`run.recursion` micro-focus or local-storage), what is told and what the index holds.

**How.** `Program::unset_indexes` has, for each index which is looked at, its address, its name and the place of one byte more, of `Lifetime::Call`: 0 at the start of each call, as `local` renews it, and `"1"` when X has a value.

1. `assign_as` (`statements.rs`), through which SET, VARYING and SEARCH ALL give an index its number, adds a Move of `"1"` to that byte behind the Compute. It does not if the value is X itself, or a sum or difference which begins with X.
2. SEARCH (format 1, serial, not SEARCH ALL): before its loop a branch on the byte of the index it begins at (the first, or the one after VARYING): when it is not `"1"`, X was not SET in this call, and the branch goes to a block with `Operation::Fail` and the words. SEARCH ALL has no such branch and gives X a value (CTL-431). The words name the table without its qualification: the IR resolves the identifier to its data name and Java takes that data name too (CTL-432).
3. Reading X: `Machine::number` for a place without an item, if `unset_indexes` of the program which has it is not empty; compiled in `Gen::item` and where `inline_value` loads the item. The compiled code loads the byte and calls `cbl_index_unset` only if it is 0.
4. A subscript: `Subscript::index` has the name of an index which is looked at. `within` and `held_subscripts` read the number without telling (quiet around the evaluation of an index-name), and then ask the byte with the number: outside, it stops with the words for the table, before `Within` is asked (a run-time error, or a limit of ours with NOBOUND); inside, it tells the words for the table and goes on. Compiled the same in `occurrence` and `inline_occurrence`. Markup reads the numbers of its FROM or INTO item through `numbers` of `cobaltite_description::markup`: the interpreter sets `quiet_index` around the subscript (`markup.rs`), reads the byte and calls `check_unset_subscript` with the name of the table; compiled builds `Entry::Subscript` in the `@mk` locator (`emit/markup.rs`, `emit/cics.rs`), which evaluates quietly, tests `flag_is_unset` and calls `cbl_index_subscript`, so outside the table it stops and inside it tells the words for the table (CTL-426). It is set in `place_in` (`nested.rs`), after the place is made, and where `markup.rs` (the place of a shape, as well as of an element), `sorting.rs` (SORT of a table) and `functions.rs` ask the owner of an item themselves: by the program of the statement, as the areas of a subscript are seen from there (CTL-426, CTL-433).
5. Java: a field `boolean xIsSet` for each index which is looked at, in `local` of the program (made false by `startLocalStorage`) and in `kept` of `frame_methods` (kept by `saveFrame` and `restoreFrame`); an INVOKE of a method has a new object of its own. The code which gives X a number sets `xIsSet = true` (SET … TO, PERFORM VARYING/FROM, SEARCH ALL), not when the value is X itself or begins with X. `Cobol.java` has a second `indexNotSet(index, table)` with the same words as `statements::index_not_set`, `int index(int x, boolean isSet, String index)` (a read of X: when not set, `noted(indexNotSet(index, null))`) and `int index(int x, boolean isSet, String index, String table, int max, boolean asked)` (a subscript: when not set, outside 1 to max it throws `Cobol.error(new IllegalStateException(text))` if asked and `new IllegalStateException(text)` with NOBOUND, inside it calls `noted(text)`); SEARCH begins with `if (!xIsSet) throw new IllegalStateException(Cobol.indexNotSet("X", "T"))`, with the table name without its qualification (serial SEARCH only; CTL-392, CTL-432). `Cobol.error` gives the run-time status (255 Micro Focus, 32 on Windows, 3 others) and a plain `IllegalStateException` status 3, as `Cobol.status` has it. The Move to the byte is left out by its place (`unset_indexes`), as `is_mark` leaves others out. `Cobol.noted(text)` prints at exit as run and compiled do. The three ways give the same line, text and status byte for byte: `control_cases` compares the standard error output of the three ways for the cases of this section.

With an operand which the run passes over (`absent`) nothing is told, and nothing stops, as for each other subscript.

### Frames of PERFORM

`SaveFrame` and `RestoreFrame` keep the count of TIMES and the parameters of a section which performs itself. Each range of `Program::frames` is taken from the storage of the call if `is_local` says so, else from the memory of the program: `save_frame` and `restore_frame` of the interpreter, `cbl_save_frame` and `cbl_restore_frame` of `cobaltite-native`, also for `declared_counts`. A range is wholly in one of the two. Without this an inner call keeps and gives back the values of the outermost one (CTL-383).

### The memory of a call

**A call gets the storage from the first to the last byte of `Program::local`, not the memory of the program.** `Program::own_span()` gives the range; for `ProgramMeta` the same function. The storage is entered in the frame as if it began at address 0: `local` is its start less `own_span().start`, so all who add an address to `local` stay as they are. In compiled programs the pointer is moved back the same way (`wrapping_sub`), in one function which `cbl_activation`, `cbl_local`, `args.rs`, `described.rs`, `pointers.rs` and the frames ask; the code of a program adds addresses without `inbounds`.

- `for_calls`, and `own` in `is_called_again` and `cbl_called_again`, count the length of that range (MOST_FOR_CALLS, 1 GiB). `unwind` of `cics.rs` takes off the same.
- The indexes, and what statements keep, are behind all data in the memory. LOCAL-STORAGE is behind WORKING-STORAGE. What lies between is small. So an IBM program with 4 MB of WORKING-STORAGE and no LOCAL-STORAGE can be 400 calls deep (CTL-395), and a Micro Focus one with LOCAL-STORAGE too, which stops without this.

### How a call ends

EXIT PROGRAM, GOBACK, EXIT METHOD, the end of the program, STOP RUN, a USE procedure and CANCEL of another program do nothing for these places of their own: the frame goes, and the one before it has its storage as it was (CTL-386). CANCEL of a program which has not come back is refused, as before.

### Java

- An index of each call is a field without a first value; `startLocalStorage` sets it, and `saveFrame` has it. An index which is looked at has beside it `boolean xIsSet` (false at the start of each call, true when the call gives it a number), in `local` and `kept` the same way; the index's tests are `Cobol.index` and `Cobol.indexNotSet` of item 5 above. `has_local_storage` is true for such an index alone, also without an item of LOCAL-STORAGE (CTL-378), and for a recursive program which starts the run (`is_called` or `is_recursive`). A first program which calls itself is still the one with `main`: only a call from another program keeps it from starting the run (`called_by_other`), and it still has a program object for its recursive call (CTL-384). A read of an index of each call inside `SET X UP BY 1` calls `Cobol.index` and is not folded into `x++` (CTL-418).
- The count of TIMES and the result of a section are locals of a method, or in `counters`, which `saveFrame` has.
- Each INVOKE of a method has an object of its own, with its index.

### Other ways

- Graph: what a SET gives an index of each call does not reach the next CALL (CTL-399). `is_kept` asks `index_is_of_each_call` for an index first, and not `keeps_link`, which is for records.
- A function of the user beside the index of LINKAGE of a recursive program: the function cannot change that of this call, so the statement runs (`is_in_local_storage`; CTL-401).
- `check` and `lint` tell nothing of an index without a value: DAT002 and DAT003 leave index-names out, not yet.

### Not yet

- REENTRANT `"1"` and `"2"` of Micro Focus also put the index of LINKAGE of a program which is **not** recursive into local storage (HRLHLHPDF40F, table 1). Cobaltite keeps it from one CALL to the next (CTL-400).
- The special registers of an IBM program with RECURSIVE are as at first on each entry (p. 17): RETURN-CODE and others keep their value.
- ALTER: the change of one call is seen by the others.

## Steps

1. The grammar reads a statement; NOT before a relational operator is in the node of the operator.
2. Each condition is lowered with the last subject and operator which were written. Whether the NOT goes with the operator to the next object is the rule `run.abbreviated-not`. What a combination of operands does not allow is refused here, before anything runs.
3. PERFORM pushes an entry. At the end of a procedure the entry on top is taken if it ends there; if not, control goes on to the next procedure.

## Decisions

- **NOT in an abbreviated condition**: part of the operator before GREATER, >, LESS, <, EQUAL and =; before all others, as >=, <=, <>, EXCEEDS and EQUALS, a logical NOT, which the next object does not take over (HRLHLHPDF60Q). Also right after the subject, `A NOT >= B OR C`: 60Q has the rule for the whole condition, and that "NOT and the next key word" are one operator (HRLHLHPDF60A) is said of one relation, whose truth is the same either way.
- **Only the end of the innermost active PERFORM is recognised** (HRLHLHPDFB01), also if an outer one ends at the place reached. PERFORM-TYPE changes that (HRCDRHCDIR53).
- **A GO TO out of a range takes nothing off the stack**: the PERFORMs are kept on a stack (HRLHLHDRMF01U919), and the error 154 "usually results if you have used GO TO to jump out of the range of a PERFORM" (emrunt of Server Express 2.0). So a later way to that end comes back behind the first PERFORM.
- **A PERFORM may perform the procedure it is in** (HRLHLHPDFB01), and each of them comes back.
- **EXIT SECTION goes behind the last paragraph** of the section, before what brings back a PERFORM which ends with that paragraph (HRLHLHPDF907).
- **VALUE of a level 88 and of a level 78**: an operator has a space after it (HRLHLPDF603S001), so `1 -1` is two literals. A level 88 has both; a level 78 of Micro Focus is refused (`refuse_signs_as_operators` of cobaltite-semantics), and GnuCOBOL takes the sign for the operator. VALUE of a data item with several literals is refused by the format of the dialect (HRLHLHPDF414IMG; `several_values`).
- **SET condition-name TO TRUE** places the first literal by the rules of VALUE (HRLHLHPDFC03, HRLHLHPDF40R; the rule `run.set-condition`): JUSTIFIED does not count, and an edited item takes a nonnumeric literal or a figurative constant as it is written, a numeric literal as if it were moved. The word ZERO is no numeric literal: it gives zeros, and the condition is true after it (NUM-400 to 411 of [the table of numbers](cases/move-arithmetic.tsv)).
- **SET condition-name TO FALSE** places the literal of the FALSE phrase by the same rules (HRLHLHPDFC03; format 4 of SET in the Language Reference of Enterprise COBOL 6.4, and in that of RM/COBOL 12, pp. 406 and 408). For GnuCOBOL it is a MOVE (cobc 3.2). The standard of 1985 has only TO TRUE; the phrase came with that of 2002 (FCD of 2001, list of changes, item 142), so ISO1985 runs it and `strict` reports it. `Lowerer::false_condition_value` gives it.
- **NUMERIC of a binary item** is true with each value which the PICTURE can have (HRLHLHPDF60H names COMP, COMP-X and COMP-5 for the test). The run compares the number with the limits of the PICTURE.
- **A class without its operand after WHEN** is tested for the selection subject, which has to be an item, or a function which gives characters (HRLHLHPDF903, HRLHLHPDF60H); the function is not yet executed. In every other dialect it is refused, as the grammar reads it in all. An item can be called DBCS, KANJI or JAPANESE where the dialect does not have that class. The grammar has `abbreviatedClassCondition`; a class-name alone is taken for an item by the grammar and is recognised when it is lowered.
- **EXIT SECTION in Java** goes to an empty unit at the end of the section, which is there only if the section has such a statement: the unnamed paragraph of HRLHLHPDF907. So it leaves the PERFORM of the last paragraph too, in every dialect (CTL-263, 283 to 285): Language Reference of Enterprise COBOL 6.4, p. 345; CD 1.2 of ISO/IEC 1989:20xx, p. 481, general rule 12; cobc 3.2.
- **FROM and BY of VARYING and AFTER** are evaluated each time the item is set or takes a step, never once for the loop (HRLHLHPDFB01; Enterprise COBOL Language Reference 6.4, p. 420; ANSI X3.23-1985, VI-113 to VI-118). The item of AFTER gets the value of FROM at the start and after each step of an item around it, and its step from its own BY. An expression in FROM or BY is ours: the pages have a literal, an identifier or an index-name there, and it follows the same steps.
- **In Java** the loop is written from the operations of the phrase: the first one is FROM, the last one the step. Between them FROM of an AFTER phrase stands once more for each phrase around it, also as a sum (CTL-365 to CTL-372).
- **PERFORM-TYPE in Java**: `Cobol.Performs` has the PERFORMs which have not come back. If an outer one comes back, an exception leaves the methods of those within it.
- **Conditions are evaluated from left to right, and only as far as the truth value needs it**: HRLHLHPDF60Q001 has the order and "if and when it is necessary", ANSI X3.23-1985 (VI-62) that the evaluation "terminates as soon as a truth value for it is determined".
- **Other dialects**: IBM has the rule for NOT and that for SET too (Language Reference of 6.4, pp. 198, 287, 288, 443); RM/COBOL that for SET; GnuCOBOL neither (measured). Only Micro Focus has a page for PERFORMs which stay active; in GnuCOBOL they do so too (measured with cobc 3.2). `GC+IBM` and `GC+MVS` have the value `any-end-comes-back`, see below. `ISO1985` takes over the value of `GC`, as the standard does not define it.
- **`-std=ibm` and `-std=mvs`: the end of any active range comes back**, the innermost of those which end there, and ends all executed after it. A PERFORM TIMES has one count. The end of a last paragraph and then that of its section are two places, and EXIT SECTION goes behind the first. The rule gives what cobc 3.2 gives for some 1,000 random programs with PERFORM, THRU, TIMES, GO TO, EXIT and SORT (CTL-231 to CTL-241 are such ones), and for declaratives (CTL-220, CTL-242). Three of them end abnormally with cobc, where a SORT is executed again which was left.

## Refusals

- With `any-end-comes-back`: a SORT executed again after it was left (CTL-229, CTL-239, CTL-240; with cobc 3.2 the programs of these rows go on). For GnuCOBOL with any rules: GO TO out of the DECLARATIVES (CTL-222, CTL-223, CTL-230), RECURSIVE (CTL-226, CTL-227) and XML PARSE (CTL-228); the rows have what cobc 3.2 shows.
- Operands which the pages do not let be compared or tested: a number with decimals against characters (HRLHLHPDF60C), a numeric item with ALPHABETIC or a class-name, an alphabetic one with NUMERIC (Micro Focus), floating point with a class condition (HRLHLHPDF60H).
- An abbreviation after a condition-name (HRLHLHPDF60Q); fewer selection objects than subjects (HRLHLHPDF903); EXIT PERFORM outside an in-line PERFORM (HRLHLHPDF907).
- A class condition of a group of length 0, where the program comes to it (UDT060): HRLHLHPDF60H and HRCDRHCDIR7G contradict each other.
- SET TO TRUE with the numeric literal 0 for an item with BLANK WHEN ZERO, before the program runs (UDT061): two sentences of HRLHLHPDF40R.
- NUMERIC of a binary item with a value which its PICTURE cannot have, where the program comes to it (UDT068): no page tells the result.
- SET TO FALSE without the FALSE phrase in the VALUE clause (HRLHLHPDFC03), before the program runs.
- In Java, PERFORM-TYPE other than "MF" with DECLARATIVES, ENTRY or parameterized sections, before the program runs; and a PERFORM which comes back after the one it was executed in, where the program comes to it: its method has been left.
- More PERFORMs with one end than PERFORM-TYPE lets come back (HRCDRHCDIR53): only where the program comes to it, as the number depends on the way.

## Known limits

- A class without its operand cannot be combined with another condition in one WHEN, as `WHEN NUMERIC OR = SPACES` (HRLHLHPDF903): refused in all three ways.
- For IBM and RM/COBOL a PERFORM executed again ends the one before; no page of them tells it.
- What the graph says of the order of statements is not compared with these programs. Lint names no paragraph or statement as never executed whose output a row expects.
