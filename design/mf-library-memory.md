# Library routines of Micro Focus: memory

What `CBL_ALLOC_MEM` and `CBL_FREE_MEM` do. For users: [docs/using/library-routines.md](../docs/using/library-routines.md#memory). Cases: [cases/mf-library-memory.tsv](cases/mf-library-memory.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-alloc-mem). The CALL itself: [mf-library-text-logic.md](mf-library-text-logic.md#steps). A part behind the end of an item on such memory: [mf-linkage-parts.md](mf-linkage-parts.md).

## Purpose and limits

- Memory which a program asks for by its size, reaches by `SET ADDRESS OF` and gives back.
- The sister routines (`CBL_ALLOC_DYN_MEM`, `CBL_ALLOC_SHMEM`, `CBL_ALLOC_THREAD_MEM` and those which free) are not here; they stay on the [list of routines](library-routines.md).
- Named shared memory (`CBL_PUT_SHMEM_PTR`, `CBL_GET_SHMEM_PTR`), other run units and threads are not executed, so bits 0 and 3 only change when the memory ends.

## Parts

The two are registered as the routines for files are. What is new is in the last column. The accessor, which all routines get, is [below](#the-bytes-which-a-routine-uses).

| Part | What it has | New for these two |
| --- | --- | --- |
| `crates/cobaltite-rules/src/libraries.rs` | `EXECUTED`: name, page, parameters, with what is known without a run ([below](#the-bytes-which-a-routine-uses)); `Executed::fault` | two values of `Does` and `is_memory`; a parameter which is a pointer, BY REFERENCE or BY VALUE, and the fault "no pointer"; flags of 1 and 2 bytes |
| `crates/cobaltite-rules/libraries.tsv` | the routines which are not executed | the two leave it |
| `crates/cobaltite-ir/src/library.rs` | `refused_routines`: what is refused before the run | `Given` tells whether an argument is a pointer; `Argument::below_01` its level (`UCA074`); `can_allocate` whether the run follows unknown bytes |
| `crates/cobaltite-runtime/src/library.rs` | what a routine does | `memory.rs` beside it, as `byte_files.rs`: flags and size give the status, the points, and who owns the block. It changes no storage |
| `crates/cobaltite-runtime/src/pointer.rs` | `Addresses`: blocks of `ALLOCATE`, their addresses | each block has its origin and its owner; freed addresses are kept to be given again; the bytes asked for count |
| `crates/cobaltite-interp/src/library.rs`, `crates/cobaltite-native/src/library.rs` | the arguments, the store of the result, the status | `new_storage` and `give_back` (in compiled programs `allocate` and `give_back`), as for `ALLOCATE` and `malloc` |
| `crates/cobaltite-java/src/library.rs`, `crates/cobaltite-java/src/CobolLibrary.java` | the same in Java | `Cobol.Addresses.allocate` and `free`, with origin and owner |
| `misused` and `of_routine` in `crates/cobaltite-semantics/src/calls.rs`, `library_direction` in `crates/cobaltite-graph/src/data.rs` | findings; what a CALL reads and writes | from the table of parameters, as for the others |

The routines for files get their bytes through a trait (`Caller`), as they read names and buffers. These two read three numbers and write one pointer, so they need none.

## Data and states

| Parameter | Type | Values |
| --- | --- | --- |
| mem-pointer | `POINTER`, level 01; BY REFERENCE to allocate, BY VALUE to free | the address |
| mem-size | `X(4) COMP-5`, with addresses of 8 bytes also `X(8) COMP-5`, BY VALUE | from 1 |
| flags | as mem-size; also one or two bytes, as a program of the vendor passes them | bit 0 shared, bit 2 independent of the program, bit 3 of the thread; others 0 |

| Status | When |
| --- | --- |
| 0 | done |
| 157 | there is not so much memory |
| 181 | bit 1 with bit 2 or 3 |

A block has an **origin** (`ALLOCATE`, GETMAIN, these routines) and an **owner**:

| Flags | Owner | It ends |
| --- | --- | --- |
| bits 0 and 2 unset | the program which called the routine | `CBL_FREE_MEM`, CANCEL of the program or of one around it, end of the run |
| bit 0 or bit 2 set | the run unit | `CBL_FREE_MEM`, end of the run |

- **The contents are not known** until something is put there: the whole block is a range of `Unknown` ([unknown-contents.md](unknown-contents.md)), whose reason is the point `UCA072`. It moves with a MOVE of characters and ends at the use. Because of these routines compiled programs and Java have the checks only if a program of the run can call `CBL_ALLOC_MEM` (`can_allocate`, which `can_arise` and `tracks_unknown` ask beside their other reasons). In Java each character of the block is `Cobol.unknownChar`.
- Where the name of the routine is in an item and no program of the run has its text, neither in its storage at first nor in a literal which a statement puts somewhere (a MOVE to that item), `UCA072` and `UCA073` are decided at the CALL, as the points of the byte streams.
- **A freed address is given again only when no unused one is left**, the one freed longest ago first, until free parts had to be put together (below); those are in the order of the addresses, and what is freed later comes after them. So one which is kept after the end of its block is found at its use, also where the storage is used again. With pointers of 4 bytes the unused ones end after 4 GiB in total; with 8 bytes no run gets there.
  - It holds for all storage which has an address: that of `ALLOCATE`, GETMAIN and records which are gone.
  - Where no free part is long enough, those which are side by side are put together. If that does not help there is no room: NULL for `ALLOCATE`, 157 here.
  - The size of the smallest pointer in the programs of the run tells how many addresses there are. Run and compiled programs know it before the first statement. In Java each class sets it when it is loaded (a static initializer, where it is 4 bytes), so before any address is given: that of an item, a program, an entry point, `ALLOCATE`, `malloc` or these routines. `startAgain` keeps it, as a class is loaded once.

## The bytes which a routine uses

**A routine reads its arguments through one accessor, which refuses bytes that are not known, exactly those it is asked for.** What a routine does not ask for in this call is not looked at: bytes behind the count, a field which a flag makes unused, what is only written. No list tells beside the routine what it reads.

| Accessor | Run and compiled | Java |
| --- | --- | --- |
| Bytes `from`, `count` of argument `which` | `Caller::read(which, from, count)` in `crates/cobaltite-runtime/src/byte_files.rs`; the closure `read` of `library::execute` has the same form | `Arguments.read(which, from, count)` in `CobolLibrary.java`, over `area`, these bytes of the argument: `Cobol.unknownWhy(area)`, which ends the run with `Cobol.unknownText(name, why)`; then `Cobol.used(area, name)`; then `area.text()`. The same three steps as `m.bytes` of `CobolSql` |
| A text up to its end | `Caller::read_text(which, from, most, end)` | `Arguments.text(which, from, most, end)`: looks for the end in `rawText()`, up to the first byte which is not known or undefined, and gives what it found through `read` |
| `CALL 'CBLTDLI'` and `CALL 'AIBTDLI'` ([dli.md](dli.md#the-accessor)) | the same accessor, through `Executes::argument_bytes` of `crates/cobaltite-description/src/dli/exec.rs` | not yet: Java refuses these CALLs |
| The routines of Pro*COBOL and of the unit tests | the same accessor, over the places of their arguments (`call_oracle`, `call_unit_test`; `cbl_oracle_call`, `cbl_unit_fail`, `cbl_unit_fail_z`) | `m.bytes` of `CobolSql`, which checks already; `CobolUnit` gets the area and the name of the item in place of its text (`crates/cobaltite-java/src/unit.rs`) |

- **What it refuses:** unknown bytes (`UCA072` and the others of `Unknown`) and undefined ones (`Marks`, as `UCA059`), with the reason of the first such byte.
- **A text up to its end** is looked at from the left, byte by byte in what is known. If the end is there, what follows is not looked at. If a byte which is not known comes first, it is refused. The byte of the end is given too, as split and locate need it. `end` is one of:
  - a name: a space outside quotation marks, or `x"00"` anywhere, as `name_of` has it. The byte behind a closing quotation mark is needed, as a second one would go on;
  - `x"00"` alone: split and locate with the flag for it, `MFU_ASSERT_FAIL_Z`;
  - a space alone, or `x"00"` alone: the parts of join.
- **`x"00"` in a name of split and locate** (without the flag for it) is `UCA061` if the first `x"00"` comes before the first space, wherever that space is, also inside quotation marks. So `"ab"` and `x"00"` is refused, and `"a b"` and `x"00"` is the name `a b` (MLM-151). The bytes up to the end, with it, are enough to decide it.
- **`Area.text()` alone is no check.** It knows the ranges which the description of the input and EXEC SQL left. The characters of new memory (`Cobol.unknownChar`) it returns as they are, and undefined bytes it does not ask for. `rawText()` asks for nothing.
- **In Java the bytes of an argument** are `part(from, count)`, which counts from 1, within the item, and `reaching(from - 1 + count)` with that part of it for the strings which may go behind their item. With count 0 nothing is read and no area is made.
- **Java needs the name of each item** for the message: the translated CALL gives the names beside the areas, as run and compiled programs have them.
- **The order of every routine** is [below](#the-order-before-a-routine). In Rust the changes come back as a list (`Done`, `Changed`); Java puts them itself, after its last read.
- **`Changed` has a start**, so that split and join write only the fields of "On Exit" and the others stay as they are, also not known.
- **The check of whole arguments before the CALL** (`check_known` in the `call` of the interpreter, `check_known_given` of compiled programs, `check_given` of Java, and `call_uses` for undefined bytes) leaves out the arguments BY REFERENCE and BY CONTENT of the routines which have the accessor. Subscripts and `OCCURS DEPENDING ON` of the arguments are checked as for every CALL.
- **It is left out only where such a routine is executed**, and not where a program of the user, an entry point or an answer of `[[calls]]` has the name. For DL/I the description has to have `ims`, and the program is not one for CICS ([dli.md](dli.md#which-call-it-holds-for)).

| Way | CALL by a literal | CALL by a name in an item |
| --- | --- | --- |
| run, compiled | asked at the CALL, as an answer of `[[calls]]` is known only in the run (`is_described`) | asked at the CALL |
| Java | known when the program is translated: a routine is executed only if no program has the name, and `[[calls]]` is refused | always checked: the `switch` of `call_by_item` calls programs and entry points of the user, and a name of a routine ends the run in `default` |

- **For undefined bytes** `call_uses` gives the arguments, and the records of files and the keys which it adds to them, as a kind of their own: a third value of `Check` in `crates/cobaltite-ir/src/checks.rs`. `end_uses` still returns them with the others, so who does not know the new kind checks too much and not too little. A second function tells which they are, for the three that leave them out: the interpreter, compiled programs, and Java for a routine by a literal.

### The order before a routine

This is the one description of it, for run, compiled programs and Java, and for the routines of the library, of the unit tests and of Pro*COBOL (SQLLIB).

1. **The places of the items which are copied**, BY CONTENT and BY VALUE, from the left: a parameter which was not given (run does not ask for a whole one, see Known limits), a record without storage, subscripts and number of occurrences, which also have to be known, and whether the place is within the bytes given. The copies are MOVEs before the CALL, so they come first.
2. **The bytes of the numbers BY VALUE**, whole, from the left.
3. **The places of the arguments BY REFERENCE**, from the left, with the same questions, a whole parameter included. Only whether the bytes of their subscripts and numbers of occurrences are known is asked before 2, for all of them (`check_known_at_end`).
4. **The place of the item after RETURNING**, with the questions of 1 but whether its subscripts are known, whose subscripts, start and length are held from here on.
5. **The reads of the routine**, through the accessor.
6. Files, blocks and arguments change; the status goes to the place found in 4.

A CALL which ends at 1 to 5 has changed nothing. Rows: 1 before 2 and 3 (MLM-157, 158), 2 before 3 (MLM-154), 4 before 5 (MLM-160), 3 before 5 (MLM-161).

- **Within the bytes given** means: the first program was called with fewer bytes of a parameter than it has (`Cobol.reach`), or a place in a table with `OCCURS UNBOUNDED` is behind the storage of the argument or of the address (`Cobol.reachUnbounded`). It is asked for the place, not for what the routine reads: `CBL_TOUPPER USING T BY VALUE 2` ends the run for a T of 4 bytes of which 2 were given (MLM-164, 165).

- **`ADDRESS OF T`, with T a record of LINKAGE,** passes the pointer of T and not T. The pointer is always there, so nothing is asked about T, neither whether it was given nor its storage: `CBL_ALLOC_MEM USING ADDRESS OF T` is the way to give T an address (MLM-026, 159). `ADDRESS OF` another item is a copy, and step 1 asks what `SET` of a pointer to that address asks.
- **The routines of the unit tests and of Pro*COBOL** have no step 4, as they give nothing back. An item after RETURNING (`UCA040`), and for those of the unit tests a wrong number or passing of the arguments, ends the run between 2 and 3. Java knows this at translation: it writes the line which ends the run and does not call the function below.

| Way | What has to change for the order |
| --- | --- |
| run | `call` has 1 and 2 before `call_library`, `call_unit_test` and `call_oracle`. Step 4 comes before the work, and `call_oracle` finds all places before it reads (`oracle_put` gets the place) |
| compiled | nothing: the MOVEs, `check_known_given`, then the places, in `library_call`, `unit_call` and `oracle_call` |
| Java | one function, below |

**Java: `looks_of_routine(&mut self, call: &Call) -> Result<Option<Place>>`** in `crates/cobaltite-java/src/library.rs` writes steps 1 to 4 before the line of the call. It gives back the item after RETURNING as `held_returning` holds it, which the caller uses for the status, or `None`.

- `call_library`, `byte_file_call`, `memory_call`, `call_unit_routine` and `sqllib` call it, and write no other look. The subscripts which `sqllib` keeps in variables stay, and are taken after it.
- In steps 3 and 4 `Cobol.there` asks whether a parameter of the first program was given, also of a place without a subscript: `Cobol.reach` asks only for the number of its bytes. Else a file could be emptied before the run ends (MLM-153).
- It takes the place of `check_given` for a routine. `check_copied`, which stands before the name is looked up, goes behind that for a name in a literal, and is written only where no routine is called: it asks for the subscripts of all copies before the storage of the first.
- **The looks before every statement** (`looks_before` in `crates/cobaltite-java/src/looks.rs`, which leaves the CALL out with `without_routine`) stand ahead of the CALL, so they would come before step 1. For the CALL of a routine by a literal, that is its `End::Call` and the operations of its copies (MOVE, and `Point` for `ADDRESS OF`):

  | Function | For such a CALL | Who asks instead |
  | --- | --- | --- |
  | `given_before` | leaves it out | `looks_of_routine`, steps 1, 3, 4 |
  | `reach_before` | leaves it out | the same |
  | `unbounded_before` | leaves it out | the same |
  | `unknown_before` | leaves it out | `looks_of_routine`: subscripts and numbers of occurrences in step 1, or before 2 for the arguments BY REFERENCE; the numbers in step 2 |
  | `undefined_before` | stays, for the copies, the subscripts and the numbers. It leaves out only the third kind of `Check`, the arguments which the accessor asks for | the accessor, step 5 |

  All of them ask one function whether the CALL is one of a routine, by the same lookup as `CALL` itself: a literal, no program, entry point or class extension has the name, and Java executes the routine. A CALL by a name in an item keeps all five.
- **Two refusals of the translation go for a routine and stay for a CALL of a program**, as a program can get a missing parameter as omitted and a routine cannot:
  - `passes_on_omittable` in `calls.rs`, "passing on T", which stands before the name is looked up, for a name in a literal;
  - "is used where Java does not find whether control gets to it" (`unchecked` in `crates/cobaltite-java/src/missing.rs`, for arguments and for the item after RETURNING). The CALL of a routine by a literal, with the MOVEs of its copies, does not count there, as `looks_of_routine` asks at the CALL itself.
- **A loop variable in an argument has the rule of `design/calls.md`, "How a subscript is read", and no second one here.** The look at the bytes of `BY VALUE LN(I)` finds its place in a lambda, which cannot read the local I of `for (int i = 1; …)`. So I of `PERFORM VARYING I` becomes a field (MLM-156, 163).
  - `find_loop_variables` decides it, by the list of the places whose bytes are looked at. The numbers BY VALUE of a routine have to be in that list, as the items which are copied. `looks_of_routine` takes its places from the same list and decides nothing about variables.
  - Steps 1, 3 and 4 are lines without a lambda, so a loop variable which only they read stays a local.

### Numbers BY VALUE

**They are always read whole, so the check before the CALL stays for them, in all three ways.** The accessor does not see them.

| Number | Routines |
| --- | --- |
| length | `CBL_TOUPPER`, `CBL_TOLOWER`, `CBL_NOT`, `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP` |
| flags, name-length | `CBL_GET_CURRENT_DIR` |
| mem-size, flags | `CBL_ALLOC_MEM` |
| the address | `CBL_FREE_MEM` |
| length of the message | `MFU_ASSERT_FAIL`, `MFUFMSG` |

| Way | Who checks |
| --- | --- |
| run | `check_known` in `call`, on the copy which the MOVE before the CALL made: unknown bytes move with it |
| compiled | `check_known_given`, on the same copy |
| Java | `looks_of_routine`, on the item which is copied, also for the unit test routines; `length_of_library`, `pointer_value` and `unit.rs` then read what is checked |

Undefined bytes of such an item end the run at that MOVE, in all three ways.

### The item after RETURNING

It is found, with its subscripts, before the routine reads or changes anything. Else `CBL_CREATE_FILE` with `RETURNING RC(I)` would empty the file and then end the run for `I`.

| Way | Where it is found |
| --- | --- |
| run | `place_of_status`, right after the places of the arguments; `call_library`, `call_memory` and `byte_file_done` use that range |
| compiled | `library_call`, before `cbl_library_call` |
| Java | `held_returning(to)` of `calls.rs`, which `looks_of_routine` calls and gives back; all three functions of `crates/cobaltite-java/src/library.rs` use the held item |

- **Records without storage.** Java's checks of sizes (`at[i].size()`) do not touch the storage, so an output in a record of LINKAGE without an address is found only when the routine puts it, after the file has changed. So `looks_of_routine` writes `Cobol.hasStorage(record, name)` for each argument but `ADDRESS OF` a record, and for the item after RETURNING, also in a record which is a parameter of the program. `check_have_storage`, for a CALL of a program, leaves those out, as they can be passed on.
- **An item in the block which `CBL_FREE_MEM` frees** cannot get the status: the run ends at the CALL with the message for memory which was freed, and the block is not freed. The place is compared with the block before `give_back`.
- The routines of Pro*COBOL and of the unit tests give nothing back (`UCA040`), so they find no such place.

### Copies BY CONTENT

- The copy is made by a MOVE before the CALL. Unknown bytes go with it, and the accessor looks at the copy: only the bytes which the routine reads have to be known.
- In Java `area_for_library` makes the copy as `new Cobol.Area(size, text)`. The characters of new memory go along, but `text()` ends the run at a range which EXEC SQL left. It needs `Cobol.takeNotKnown(from)` before the read, `to(copy)` and `back()` after it. They are written for every item which is a `Cobol.Area` (`is_viewed`). `take_not_known` in `crates/cobaltite-java/src/unknown.rs` does not fit: it writes them only for records which can have characters of an SQLCA (`has_sqlca`).
- An item which is no `Cobol.Area` but has one inside stays refused when EXEC SQL is in the program, as `check_given` has it.
- Undefined bytes do not go with a MOVE in a program which has a CALL: the MOVE uses the whole item, in all three ways.

### Routine by routine

| Routine | What it asks the accessor for |
| --- | --- |
| `CBL_READ_FILE` | [the order below](#read-and-write); with flags 128 neither of the two is read, as offset is only where the size goes (HRCLRHCALL3K) |
| `CBL_WRITE_FILE` | [the order below](#read-and-write); no buffer with byte-count 0 |
| `CBL_JOIN_FILENAME` | param-length, flag1, join-buf-len and the three lengths; an offset only where its length is not 0; flag2 only without bit 1 of flag1, as it "is ignored" with it (HRCLRHCALL2S); a part from its offset |
| `CBL_SPLIT_FILENAME` | param-length, flag1, split-buf-len; the name up to its end, in split-buf-len bytes |
| `CBL_LOCATE_FILE` | path-flag only with user-mode 2 |
| all with a name | the name up to its end |
| `CBL_ALLOC_MEM` | nothing: after a failure it asks whether the pointer is known and NULL, which is a question and no read, so nothing is refused |
| `SQLNUL`, `SQLPRC`, `SQLPR2`, `SQLGLM`, `SQLGLS` | what they read; the places of all arguments are found first, so a subscript has the value from before the CALL (MLM-130) |
| unit test routines | the message, in the length given or up to `x"00"`; nothing else looks at it before the CALL |

No routine has to write before it has read all.

### Read and write

One order for `CBL_READ_FILE` and `CBL_WRITE_FILE`, in Rust and in Java. Each field is read once.

1. file-handle, then flags.
2. file-offset, then byte-count; not for `CBL_READ_FILE` with flags 128.
3. `UCA055`: other flags; byte-count over the buffer; file-offset over 4 GiB, if the handle is open without 64.
4. `CBL_WRITE_FILE` with byte-count over 0: that many bytes of buffer.
5. The handle: not open, or open for something else, gives the status of the failure.
6. The file: its end, `UCA054`, the work.

- So a buffer which is not known ends the run also where the handle is not open or the offset is behind the end. No page tells an order; this one looks at the file last.
- Steps 1 to 3 are `numbers` in both `byte_files.rs` and `CobolByteFiles.java`: one object with the numbers, each read once, goes to the read and the write.

### What is known without a run

It stays in the table of parameters (`Executed::parameters` in `crates/cobaltite-rules/src/libraries.rs`), for check, lint and graph, and for the checks of a wrong CALL:

```
Parameter { name, usage, bytes, is_pointer, count, address }
usage     Read | Changed | Written | Length
bytes     the least size of the item, if it is fixed
count     None | Count { argument, from, size, reach }     where the number of its bytes is: BY VALUE, or bytes of an argument
reach     Item | Storage                       whether that may go behind the item
address   No | GivenOut | Given | Ended
```

| Argument | Its number of bytes | Behind the item |
| --- | --- | --- |
| the strings of `CBL_TOUPPER`, `CBL_TOLOWER`, `CBL_NOT`; source and target of `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP` | length, the last argument | yes, to the end of the storage |
| buffer of `CBL_READ_FILE`, `CBL_WRITE_FILE` | byte-count, argument 3 | no, refused (`UCA055`) |
| path-name of `CBL_READ_DIR`; directory-name of `CBL_GET_CURRENT_DIR` | argument 2 | no, refused |
| split-buffer; join-buffer; the parts of join | bytes 19 to 20; 21 to 22; the lengths in the group, argument 1 | no, refused (`UCA061`) |
| actual-file-spec of `CBL_LOCATE_FILE` | its own first 2 bytes | no, refused (`UCA061`) |
| MSG-TEXT of `SQLGLM`; SQLSTM of `SQLGLS` | argument 2 | no, the item is the limit |
| message of `MFU_ASSERT_FAIL`, `MFUFMSG` | argument 2 | no, refused |

- `address`:
  - `GivenOut`: the routine gives out the address of the argument (1 of `SQLADR`);
  - `Given`: the argument gets an address (1 of `CBL_ALLOC_MEM`);
  - `Ended`: its address ends (1 of `CBL_FREE_MEM`).
- `gives_address` is true for `GivenOut` only.
- `reaches_behind` gives the argument with the number, also where its value is not known before the run.
- The routines of Pro*COBOL and of the unit tests are a second list in the same form (`answered`), as they are not of the library whose names `executed` finds.
- A routine which is in neither list is "not known", never "no".
- With a literal whose first byte is `X"80"` for flags (`X"80"`, `X'80'`, `X"8000"`), the graph, check and lint have the buffer of `CBL_READ_FILE` as neither read nor written, file-offset as only written and byte-count as not read; `calls::passed` gives the buffer `(false, false)`, and a buffer without a value used after the CALL is `DAT003` at the use (MLB-020, MLB-042, MLM-136; [mf-library-byte-streams.md](mf-library-byte-streams.md)). A quoted literal whose first byte is above 127, as UTF-8 `"é"`, is not 128 and leaves file-offset `update`. The numeric literal 128 is passed in 4 bytes of COMP-X (HRLHLHPDF804), so 128, `H"80"` and `0` begin with `x"00"` and are ordinary reads. With flags in an item or a level-78 constant the buffer is written and file-offset is `update` (`Changed`; known limit for the constant, in `mf-library-byte-streams.md`).

### How the ways are held to the same

Four tests, as Java is a second implementation, and the routines of Pro*COBOL and of the unit tests are written twice in Rust too (interpreter; `sql.rs` and `unit.rs` of `cobaltite-native`):

1. The cases of the table run in all three ways with only the needed bytes filled, and again with one of them missing (MLM-108 to 114, 120 to 133, 137 to 139, 143 to 147, 149 to 152, 154 to 156, 158, 160, 161, 163), and the order by MLM-153 to 161, 164 and 165. For the routines of Pro*COBOL and of the unit tests these are the only tests which see the compiled way (MLM-127 to 132).
2. The accessors of the Rust and of the Java runtime can write down what they were asked for. One list of calls goes through both, and the two lists of reads have to be equal (MLM-134). It has for each routine of the library:
   - each flag which changes what it reads, and each length 0;
   - a handle which is not open, one open for something else, an offset behind the end.
3. These classes have no `text()`, `rawText()`, `characters` or `reaching(..).text()` of an argument outside the accessor (MLM-135): `CobolLibrary`, `CobolByteFiles`, `CobolWholeFiles`, `CobolUnit`, and in `CobolSql` the part for SQLLIB, whose accessor is `m.bytes`. `rawBytes` in `SQLGLM` and `SQLGLS` is allowed by name: it asks only for the size.
4. A CALL which ends for its item after RETURNING, or for an output without storage, leaves the file as it was, in all three ways (MLM-140, 141, 153).

## Steps

`CBL_ALLOC_MEM`:

1. Before the run, or at the CALL for a name in an item: the parameters (`Executed::fault`), then the level of mem-pointer (`UCA074`).
2. The flags: 181; then reserved bits (`UCA070`).
3. The size: 0 (`UCA069`); shared and over 64000 (`UCA071`); no room, 157.
4. The block, its owner, its contents not known.
5. The pointer, then the status. With 157 or 181 the pointer is left; if it was not NULL it gets the mark of `UCA073`, as the buffer of [the byte streams](mf-library-byte-streams.md#data-and-states).

`CBL_FREE_MEM`:

1. The parameters.
2. The address: NULL (`UCA075`); a block whose `INITIAL` program has ended (`UCA077`); not the start of a block of these routines or of `malloc` (`UCA076`).
3. The block ends, with its addresses. The pointer keeps its value.

CANCEL, for each program which it ends, contained ones first: the blocks which it owns end. At the end of an `INITIAL` program they stay, with the mark that `UCA077` is asked at their next use, `CBL_FREE_MEM` included. With `NODYNAM` the CANCEL is ignored (HRCDRHCDIR8O), and nothing ends.

## Decisions

- **Where the memory ends is checked, not what an item is**: a record longer than the block can stand there, and its items inside the block are used. Behind the block nothing is read or written.
- **Bit 0 keeps the memory over a CANCEL.** The page frees "all standard memory" (HRCLRHCALL1B), and the older manuals have shared memory owned by the run-unit (`prconc` of Object COBOL 4.1; System Reference, HP MPE/iX 5.0).
- **`Must be level 01` is a point and not an error**: the pages of Object COBOL 4.1, Server Express 5.1, HP and all later ones ask for it, and none tells what happens else. It is refused by default, and the message names the way out: allocate into a pointer at level 01, then `SET` the other one. A pointer at level 77, and `ADDRESS OF` a record of LINKAGE, count as level 01. `ADDRESS OF` any other item is passed as a copy (HRLHLHPDF804), so its address is lost.
- **The contents are not zeros.** `ALLOCATE` gives zeros here, which the docs say; "not initialized to any value" says that a program cannot count on them. The value is there with `unguaranteed`.
- **157 comes from our limit**, 1 GiB for all blocks together, that of `ALLOCATE`. The page names only the operating system. The bytes which were asked for count, not the power of two which is kept for them. In Java a heap without room gives 157 too; the marks of the unknown bytes are put into the same characters, without a copy.
- **Bit 1 is a point though older pages explain it**: it is for fixed memory, "no effect on UNIX, OS/2 or Windows" (HP) and "DOS only" (Object COBOL 4.1). Later pages have it reserved, "Must be set to zero", so a program which sets it is told. `unguaranteed` does what the older pages say.
- **The 64000 bytes are for all shared blocks together**: the page of `CBL_ALLOC_SHMEM` has "the maximum total size" for the same tunable (HRCLRHCALL1C).
- **A size below 0 is a large one**, as the parameter has no sign (HRLHLHPDF804).
- **A pointer which is NULL before a failed CALL is NULL after it**: a pointer which is left and one which is set to NULL give the same, and the class library of the vendor asks for it.
- **Only the bytes which a routine reads have to be known**: byte-count is "the number of bytes to write" (HRCLRHCALL57) and length "the number of bytes of string to change; positions beyond this are unchanged" (HRCLRHCALL53). So the start of a large buffer can be filled and written, the pointer after a failed CALL can be given again, and `CBL_READ_FILE` can fill new memory.
- **After a CALL which fails, the links from before stay in the graph** when mem-pointer is `ADDRESS OF` a record: no page tells the address then (`UCA073`), and the graph drops no link which is possible. `address` is told at the CALL as something which is not known.
- **`malloc` and `dealloc` of the class library share the blocks**, as they call these routines (base.cbl of Personal COBOL 1.1).
- **All places are found before a routine changes one**: the item after RETURNING is that of the time of the CALL (ANSI X3.23-1985 IV-18, CALLS-161), and so is each argument (HRLHLHPDFC0C, HRLHLHPDF804, CALLS-450). For the routines of Pro*COBOL no page of theirs tells it, so it is the rule of CALL.
- **A program of the user with the name is called instead**, as for the other routines.

## Refusals

| Point | Rows | With `unguaranteed` |
| --- | --- | --- |
| `UCA069`: size 0 | MLM-029 | one byte, status 0 |
| `UCA070`: a reserved bit | MLM-039, 040 | the bit does nothing |
| `UCA071`: shared memory over 64000 bytes, all blocks together | MLM-037, 101 | given |
| `UCA072`: the contents before something is put there | MLM-042, 043, 045, 048, 049, 099, 100, 106, 108 to 114, 121, 123, 125, 127, 129, 131, 132, 138, 143 to 145, 154 to 156 | `x"00"` |
| `UCA073`: the pointer after a failed CALL, not NULL before it | MLM-033 | as before |
| `UCA074`: mem-pointer below level 01 | MLM-025 | as at level 01 |
| `UCA075`: `CBL_FREE_MEM` of NULL | MLM-059 | nothing is done, status 0 |
| `UCA076`: `CBL_FREE_MEM` of an address which is not that of such a block, or not any more | MLM-060, 061, 104 | none |
| `UCA077`: memory of an `INITIAL` program after its end, a use or `CBL_FREE_MEM` | MLM-073 | it is there, and can be freed |

- Before the run, and by check: wrong parameters (MLM-007, 012, 014, 016, 018, 019, 021, 022).
- Before the run, and by check only with `--for run,compile,java`: a call convention (MLM-010). `AMODE` (MLM-080) is a warning of check, and refused with `--for`.
- At the use: memory which was freed (MLM-058, 066, 070), and what is behind the block (MLM-050).
- At the CALL, before anything changes: a subscript out of range or a record without an address, or a parameter which was not given, of the item after RETURNING or of an output (MLM-140, 141, 153); an item after RETURNING in the block which is freed (MLM-148).

## Programs which run and have to go on

- A program of the user, an entry point or an answer of `[[calls]]` with one of the names (MLM-082, 083).
- `ALLOCATE`, `FREE`, `malloc` and `dealloc` with their results and messages: the origin of a block changes no message of `FREE` (MLM-062, 064).
- For GnuCOBOL and IBM the names are missing programs (MLM-085, 086).
- A program which has the CALL in a branch that is not reached, also with parameters which are refused here: it is refused before the run. The guide names it ([results of earlier builds](../docs/using/library-routines.md#results-of-earlier-builds-and-now)).
- The forms of a CALL which look like a refused one: two parameters BY VALUE after one BY VALUE, a literal with and without SIZE, 4 bytes with P64, flags of one byte, LENGTH OF, a pointer in LINKAGE or at level 77, `ADDRESS OF` a record of LINKAGE (MLM-011 to 013, 015, 017, 024, 026).
- `ALLOCATE` and `FREE` in a loop which does not end, with pointers of 4 bytes (MLM-095).
- Programs which fill the memory before they look at it, by each kind of statement (MLM-044, 046, 047, 100, 103).
- Routines which get memory, or another item, of which only the start is known: a buffer with byte-count or length, a name with its end, the groups of split, join and locate, the routines of Pro*COBOL and of the unit tests (MLM-108 to 116, 120 to 133, 137, 145, 146, 152).
- A CALL by a name in an item which reaches a program of the user, and an answer of `[[calls]]` for the name of a routine: their arguments are checked whole, as before (MLM-149, 150).
- Programs which only take addresses of items, in a loop which does not end, with pointers of 4 bytes (MLM-117, 118).
- `SQLNUL` and the others of Pro*COBOL where an output is the subscript of a later argument: `run` puts the later one where it was at the time of the CALL (MLM-130). The same for the item after RETURNING of a routine which changes its subscript (MLM-142). These two give another result than earlier builds without a word, so the guide tells them.
- A CALL which gives the pointer of one that failed again, and a name which `MOVE` puts into an item (MLM-009, 105).
- `malloc` and `dealloc` in such a loop (MLM-107).

## Known limits

- Java refuses a called program with a record of LINKAGE which is no parameter and gets an address, without `STICKY-LINKAGE`, before anything runs, as each call of Micro Focus unlinks it and a class keeps it. So HRLHLHEXAM04 does not run in Java, nor does any row where a called program looks at the memory (MLM-002, 055, 079); a first program does, and a called one which only allocates or frees.
- The suite of a unit test is a called program for Java, so a record of LINKAGE on such memory needs `STICKY-LINKAGE` there (MLM-131, 132).
- In Java the name of the routine has to be a literal, as for the other routines.
- Java: not yet with `CHARSET"EBCDIC"`, as [Java has no EBCDIC data](mf-mainframe-dialects.md): such a program is refused before the run, also where it only calls these routines (MLM-081).
- In Java, with `ADDRESS OF` a record as mem-pointer, `UCA073` is decided at the CALL.
- The routines of IBM MQ and OpenTP1 do not have the accessor yet: their arguments have to be known whole, also a buffer of which `MQPUT` puts only the first BufferLength bytes, and one which `MQGET` fills. An answer of `[[calls]]` gets its arguments whole too.
- An argument BY CONTENT or BY VALUE with undefined bytes has to be defined whole, also where the routine reads only its start (MLM-147).
- A whole parameter which was not given, as an argument BY CONTENT or BY VALUE: run makes no copy and the routine gets an empty one, without a word, while Java ends the run at step 1. Which programs this makes wrong is not settled here.
- With an undefined byte in a copy, a subscript or a number and another fault of steps 1 to 4 in one CALL, Java can name the undefined byte where run names the other fault, as `undefined_before` stands ahead of step 1. The run ends in both.
- Whether the bytes of a subscript of the item after RETURNING are known is not asked in any way: `checks::of_end` does not list that item.
- A CALL of a routine of the unit tests or of Pro*COBOL which `UCA040` ends, or for the unit tests the number or passing of its arguments, and which has a fault of step 1 or 2 too: Java names the first, run and compiled the second. The run ends in all three.
- `MFU_GET_FILE` is refused, so no memory of it can be freed (MLM-063).
- The data flow does not know which block a pointer has: it tells `address` at the `SET ADDRESS OF`, and at a `CBL_ALLOC_MEM` with `ADDRESS OF` a record. After the latter the links of the record from before stay (MLM-093).
- `CHAIN` cancels all programs of the run unit, the chaining program and those it called (HRLHLHPDF806, HRLHLHPDF805): every block of every program ends, their files are closed and their CBL_ALLOC_MEM addresses are freed; a program for CICS and a test run of `cobaltite test` refuse CHAIN ([calls.md](calls.md), "CHAIN and the CHAINING header").
