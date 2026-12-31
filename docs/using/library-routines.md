# When a program calls a routine of the compiler's library

What to do when a program calls a routine which comes with the compiler, as `CBL_GET_OS_INFO`, `PC_PRINT_FILE`, `X"91"`, `C$SLEEP` or `CEEDAYS`, and Cobaltite does not have it.

Related: [the design](../../design/library-routines.md) · [when a CALL is refused](calls.md) · [answers for calls](input/README.md#calls) · [all docs](../README.md)

**Each such `CALL` is named in a warning before the first statement, and the run ends at the one which is reached, also with `ON EXCEPTION`.** Cobaltite does not know whether the system of the program has the routine, so it does not choose the branch for you. This holds for `cobaltite run`, compiled programs and Java, for Micro Focus, GnuCOBOL and IBM.

```cobol
identification division.
program-id. PRINTIT.
procedure division.
display "start"
call "PC_PRINT_FILE" on exception display "no printer" end-call
display "end"
stop run.
```

```
PRINTIT.cbl:5:1: warning: CALL "PC_PRINT_FILE": a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0), which Cobaltite does not have. The run ends there if it is reached, also with ON EXCEPTION
start
PRINTIT.cbl:5:1: not supported: CALL "PC_PRINT_FILE", a routine of the Micro Focus library (HRCLRHCALL5R, Enterprise Developer 11.0), which Cobaltite does not have. It is not known whether the system of the program has it, so ON EXCEPTION is not taken. A given program of that name takes its place, or [[calls]] with program = 'PC_PRINT_FILE' in the description of the input (--input) answers it, with missing = true so that ON EXCEPTION is taken
```

## What to do

| Way | `run`, compiled | Java |
| --- | --- | --- |
| [Give a program of that name](#a-program-in-place-of-the-routine) | yes; not for GnuCOBOL, not for a number | yes; not for GnuCOBOL, not for a number |
| [Answer the call](#an-answer-for-the-call) with `[[calls]]` | yes | no |
| [Take `ON EXCEPTION`](#take-on-exception) with `missing = true` | yes | no |

In Java nothing takes the place of a number, or of a routine of GnuCOBOL.

### A program in place of the routine

Write a small program with the name of the routine and give it with the others, as `cobaltite run --format FREE --dialect MF PRINTIT.cbl PC_PRINT_FILE.cbl`:

```cobol
identification division.
program-id. PC_PRINT_FILE.
procedure division.
display "printed"
goback.
```

- For GnuCOBOL this does not help: cobc 3.2 calls its own routine also when a program has its name, so the run ends there too.
- In place of `CBL_EXIT_PROC` or `CBL_ERROR_PROC` such a program registers nothing: the exit or error procedure never runs.

### An answer for the call

A description of the input tells what the `CALL` does, as `cobaltite run --format FREE --dialect MF --input in.toml PRINTIT.cbl`; a compiled program takes it from `COBALTITE_INPUT`:

```toml
format = 1

[[calls]]
program = 'PC_PRINT_FILE'
return-code = 0
repeat = true
```

A number is written as in the source, with capital digits:

```toml
format = 1

[[calls]]
program = 'X"91"'
return-code = 0
repeat = true
```

**With a description, everything the program needs from outside has to be in it:** the date, its files and other programs which are missing. A program which ran without one can stop at `ACCEPT ... FROM DATE` until the description has `now`.

### Take ON EXCEPTION

If the system of the program does not have the routine, as `PC_FIND_DRIVES` on UNIX, `ON EXCEPTION` is the right branch:

```toml
format = 1

[[calls]]
program = 'PC_PRINT_FILE'
missing = true
repeat = true
```

## Find them before a run

- `check` tells each one, a `CALL`, `SET ... TO ENTRY` or `ADDRESS OF PROGRAM`, as a remark, `lint` as a warning: the rule `CAL003`, `lint.call.library-routine` ([lint](lint.md)).
- `check --for run` gives it the severity of that rule, and the exit code 1 for a warning or an error. `rules = { CAL003 = "info" }` in `[lint]`, or a comment `cobaltite-lint: allow CAL003`, changes that.
- The graph of `analyze` has a `Routine` with the page of the routine.
- A name in an item is told only where its values are known. Else the run ends at the `CALL` without a warning before. With `CHARSET"EBCDIC"` the byte `X"91"` in an item is also the letter `j`: a program `j`, or an answer of `[[calls]]` for `j`, is taken first. If there is none, the run ends at the `CALL`, also with `ON EXCEPTION`. A literal or constant `X"91"` is always the number, and `"j"` always the name.

## Routines which Cobaltite has

These of Micro Focus are executed by `run`, compiled programs and Java, so `ON EXCEPTION` is not taken:

| Routine | Page | What it does |
| --- | --- | --- |
| `CBL_TOUPPER`, `CBL_TOLOWER` | HRCLRHCALL53, HRCLRHCALL52 | changes the case of the first bytes of an item, as many as the length says |
| `CBL_AND`, `CBL_OR`, `CBL_XOR`, `CBL_EQ`, `CBL_IMP`, `CBL_NOT` | HRCLRHCALL0E | combine the bits of two items, or invert those of one; `RETURN-CODE` stays as it was |
| `X"F4"`, `X"F5"` | HRCLRHCALL74, HRCLRHCALL75 | pack eight bytes into the bits of one, and back |
| `CBL_CREATE_FILE`, `CBL_OPEN_FILE`, `CBL_READ_FILE`, `CBL_WRITE_FILE`, `CBL_CLOSE_FILE`, `CBL_FLUSH_FILE` | HRCLRHCALL1O, HRCLRHCALL3G, HRCLRHCALL3K, HRCLRHCALL57, HRCLRHCALL1K, HRCLRHCALL25 | read and write a file by offset and count: [byte-stream files](#byte-stream-files) |
| `CBL_CHECK_FILE_EXIST`, `CBL_COPY_FILE`, `CBL_DELETE_FILE`, `CBL_RENAME_FILE` | HRCLRHCALL1I, HRCLRHCALL1M, HRCLRHCALL1S, HRCLRHCALL3R | tell size and date of a file, copy, delete and rename it: [files, folders and names](#files-folders-and-names) |
| `CBL_CREATE_DIR`, `CBL_DELETE_DIR`, `CBL_CHANGE_DIR`, `CBL_READ_DIR`, `CBL_GET_CURRENT_DIR` | HRCLRHCALL1N, HRCLRHCALL1R, HRCLRHCALL1H, fhdire (Server Express 4.0 SP2), HRCLRHCALL2C | make, remove and change folders, and tell the current one |
| `CBL_SPLIT_FILENAME`, `CBL_JOIN_FILENAME`, `CBL_LOCATE_FILE` | HRCLRHCALL4D, HRCLRHCALL2S, HRCLRHCALL2T | take the name of a file apart, put one together, and find a file by a variable of the environment |
| `CBL_ALLOC_MEM`, `CBL_FREE_MEM` | HRCLRHCALL1B, HRCLRHCALL27 | give memory of a size which the program tells, and take it back: [memory](#memory) |

```cobol
identification division.
program-id. TEXTS.
data division.
working-storage section.
01 s pic x(6) value "abcdef".
procedure division.
call "CBL_TOUPPER" using s by value 3 on exception display "no routine" end-call
display s
stop run.
```

```
ABCdef
```

- **A program of that name, or an answer of `[[calls]]`, still comes first.** With `missing = true` `ON EXCEPTION` is taken.
- **Refused before the run, also if the `CALL` is never reached**, and told by `check`: too few or too many arguments, `OMITTED`, the length `BY REFERENCE` or in an item which is no binary integer of 4 bytes (8 with `P64`), and the text routines with `CHARSET"EBCDIC"` (HRCLRHCALL13). Give them as the page has them, as `using s by value length of s`. A program with such a `CALL` is [below](#results-of-earlier-builds-and-now).
- **Refused at the `CALL`**: a length which goes over the end of the record, or a negative one.
- **The text routines change only the letters `a` to `z` and `A` to `Z`.** A byte above 127, as in "é", stays. The length is not checked against the item: a longer one also changes the bytes behind it, up to the end of the record (BKPPPPLIBRS092). Give `length of s` if only the item is meant.
- **No page settles** what the text routines do with a character of two bytes whose second byte is a letter, as "ア", X"8341" in Shift_JIS ([UCA042](../unspecified-behaviour.md#registered-points)), and what two arguments give which overlap (`UCA044`). These stop the run; `--unspecified UCA042=unguaranteed` leaves such characters as they are, with a warning. Give `--encoding Shift_JIS` if the data is in Shift_JIS, or that of the data, also for a source with only ASCII: without it, or with UTF-8, a letter which would change behind any byte above 127 stops the run unless the bytes are UTF-8.
- **With the call convention 1024** such a `CALL` is refused ([UCA021](../unspecified-behaviour.md#registered-points)). Write `CALL-CONVENTION 0 IS STD` in `SPECIAL-NAMES` and `CALL STD "CBL_TOUPPER"`. Java refuses the directive `DEFAULTCALLS"1024"` itself: leave it out there.
- **In Java** the name has to be a literal. With a name in an item the run ends at the `CALL`.

## Results of earlier builds and now

The same holds for compiled programs and for Java, unless the row says otherwise.

| Program | Earlier | Now |
| --- | --- | --- |
| `CALL` of one of the routines which Cobaltite [has](#routines-which-cobaltite-has), with `ON EXCEPTION` | took the branch without a word, exit code 0, the items unchanged | the routine is executed and the branch is not taken. To keep the branch, answer the call with `missing = true` |
| the same without `ON EXCEPTION` | `there is no program "CBL_TOUPPER"` | the routine is executed |
| `CALL "CBL_DELETE_FILE"`, `"CBL_RENAME_FILE"`, `"CBL_COPY_FILE"`, `"CBL_CREATE_FILE"`, `"CBL_WRITE_FILE"` or a routine for folders, with `ON EXCEPTION` | took the branch, and no file changed | the file or folder is really deleted, renamed, replaced, emptied, written or made (`CBL_CREATE_FILE` empties a file which exists): run such a program in a folder of its own, or with `--input`, which lets it have only the files it names |
| a `CALL` of one of them which its page does not allow, as without the length, with `ON EXCEPTION` | took the branch, or ran if the `CALL` was not reached | refused before anything runs: write the `CALL` as the page has it, or answer it with `missing = true`; in Java only the first |
| `CALL "CBL_ALLOC_MEM"` or `"CBL_FREE_MEM"` in a branch which is not reached, with a pointer below level 01, an item which is no pointer, a number `BY REFERENCE` or another number of parameters | ran, with the warning | refused before anything runs: write the `CALL` as [memory](#memory) has it; for the pointer below level 01 `--unspecified UCA074=unguaranteed` too |
| `ALLOCATE` and `FREE` in a loop, with addresses of 4 bytes | ended after 4 GiB in all with `there are no more addresses` | runs |
| `ALLOCATE` of several blocks whose sizes are no powers of two, as three of 300000000 bytes | gave `NULL` for the third, as each counted as the next power of two | gives them: the bytes which were asked for count, up to 1 GiB in all |
| `CALL "CBL_READ_FILE" ... RETURNING RC(I)`, or that of another of the routines, where the routine changes `I`: [example](#the-item-after-returning) | the status went to the occurrence of the new `I`; compiled programs had that of the old one | it goes to the occurrence which `I` had at the time of the `CALL`. For the other one, take an item without a subscript after `RETURNING` and `MOVE` it to `RC(I)` after the `CALL` |
| `CALL "SQLNUL" USING V T S(T)`, or `"SQLPRC"`, `"SQLPR2"`, `"SQLGLM"`, `"SQLGLS"`, with an output as the subscript of a later argument | `run` put the later one where the new `T` leads; compiled programs and Java where the old one does | all put it where `T` leads at the time of the `CALL`. For the other one, take an item without a subscript and `MOVE` it to `S(T)` after the `CALL` |
| `RETURNING RC(I)` of one of the routines with `I` out of range, or an argument in a record of `LINKAGE` which has no storage | `run` and Java ended the run after the file was already created, emptied or deleted | the run ends before the file is touched, with the same message |
| a `CALL` of one of them with a character such as "ア" in Shift_JIS, whose second byte is a letter, or with two arguments which overlap, with `ON EXCEPTION` | took the branch | the run ends at the `CALL`: `--unspecified UCA042=unguaranteed` (`UCA044`) accepts it, or `missing = true` takes the branch; in Java only the first |
| the same with a length over the end of the record | took the branch | the run ends at the `CALL`: give the length of the item, or `missing = true`, which Java does not take |
| `CALL` of a routine which Cobaltite does not have, with `ON EXCEPTION`, by a literal or an item | took the branch without a word, exit code 0 | the run ends at the `CALL` |
| the same without `ON EXCEPTION` | `there is no program "PC_PRINT_FILE"` | ends there too, and names the routine and its page |
| the `CALL` is in a branch or a paragraph which is not reached | ran | runs, with the warning |
| `SET ... TO ENTRY` of a routine | Micro Focus: `there is no program`, in Java refused by the translation; GnuCOBOL: a null address | the run ends there and names the routine |
| `CALL X"91"` and other numbers | a text on characters of UTF-8, or `ON EXCEPTION` with a source in Shift_JIS for `X"A7"` and `X"B0"` | the run ends there and names the number and its page |
| `CHARSET"EBCDIC"`: `CALL` of an item with `X"91"` or `"j"`, or of a literal or constant `X"91"`, with no program `j`; the same for the other numbers, as `X"E5"` and `V` | took `ON EXCEPTION` without a word, exit code 0, or `there is no program "j"` | the run ends at the `CALL` and names the number. For an item, give a program `j` or answer the call for `j`; for a literal or constant, answer it for `X"91"`. `missing = true` takes the branch |
| `CANCEL X"91"` | ended the run | does nothing, as for every program which was not called |
| GnuCOBOL: a given program with the name of a routine | was called | the run ends at the `CALL`: give the program another name, or answer the call |
| a test case of `cobaltite test` which reaches such a `CALL` of a routine which Cobaltite does not have | passed with `ON EXCEPTION`; without it only that test case was in error | the whole run of the tests ends there with exit code 42, and names the test case, as for all that is not supported: give a program of the name with the suite |
| `check --for`, `lint` for a program with such a `CALL` | nothing told | a warning, exit code 1 |

The message for a program with a wrong `CALL`, here without the length:

```cobol
identification division.
program-id. FAULTY.
data division.
working-storage section.
01 s pic x(6) value "abcdef".
procedure division.
display "start"
if s = spaces
    call "CBL_TOUPPER" using s on exception display "no routine" end-call
end-if
stop run.
```

```
FAULTY.cbl:9:5: not supported: CALL "CBL_TOUPPER" with 1 of the 2 parameters of its page: string, BY VALUE length (HRCLRHCALL53)
```

`X"41"` is the name `A`, not a number: a missing program, as before.

### The item after RETURNING

**The status goes to the occurrence which the subscript names when the `CALL` starts**, also where the routine changes the subscript. Here the file puts 2 into `i`:

```cobol
identification division.
program-id. HELD.
data division.
working-storage section.
01 file-name pic x(8) value "held.dat".
01 access-mode pic x comp-x value 3.
01 no-flags pic x comp-x value 0.
01 file-handle pic x(4) comp-5.
01 file-offset pic x(8) comp-x value 0.
01 byte-count pic x(4) comp-x value 1.
01 buffer.
    03 i pic 9 value 1.
01 status-codes.
    03 status-code pic x(4) comp-5 occurs 2 value 9.
procedure division.
call "CBL_CREATE_FILE" using file-name access-mode no-flags no-flags file-handle
call "CBL_WRITE_FILE" using file-handle file-offset byte-count no-flags "2"
call "CBL_READ_FILE" using file-handle file-offset byte-count no-flags buffer returning status-code(i)
if status-code(1) = 0 display "occurrence 1, and i is " i end-if
if status-code(2) = 0 display "occurrence 2, and i is " i end-if
stop run.
```

```
occurrence 1, and i is 2
```

## Byte-stream files

**The routines work on the files of the system, or on those of the [description of the input](input/README.md), as `OPEN` does.** The name ends at a space or `x"00"`, or is in quotation marks, and goes through the mapping of file names (`dd_NAME`). A file stays open until `CBL_CLOSE_FILE` or the end of the run.

The last block of this file is shorter than `byte-count`. The bytes are given, but no page tells the status:

```cobol
identification division.
program-id. BYTES.
data division.
working-storage section.
01 file-name pic x(20) value "bytes.dat".
01 access-mode pic x comp-x value 3.
01 deny-mode pic x comp-x value 0.
01 device pic x comp-x value 0.
01 file-handle pic x(4) comp-5.
01 file-offset pic x(8) comp-x value 0.
01 byte-count pic x(4) comp-x value 5.
01 flags pic x comp-x value 0.
01 buffer pic x(10) value "HELLO".
procedure division.
call "CBL_CREATE_FILE" using file-name access-mode deny-mode device file-handle
if return-code not = 0 display "no file" stop run end-if
call "CBL_WRITE_FILE" using file-handle file-offset byte-count flags buffer
move 128 to flags
move all "-" to buffer
call "CBL_READ_FILE" using file-handle file-offset byte-count flags buffer
if file-offset = 5 display "size 5" end-if
display buffer
move 0 to flags file-offset
move 10 to byte-count
move all "." to buffer
call "CBL_READ_FILE" using file-handle file-offset byte-count flags buffer
display buffer
display return-code
call "CBL_CLOSE_FILE" using file-handle
stop run.
```

```
size 5
----------
HELLO.....
```

- **The run stops at `display return-code`**, after `HELLO`: the status of a read over the end is the point [UCA051](../unspecified-behaviour.md#registered-points). Ask for the size with flags 128 first, and for no more bytes than are left. Or accept it with `--unspecified UCA051=unguaranteed`: it is 0, with a warning.
- **`STOP RUN` looks at it too**, as `RETURN-CODE` is the status of the run. `MOVE 0 TO RETURN-CODE`, or the next `CALL` of such a routine, gives it a new value.
- **The status** is 0 or two bytes, a file status: 12592 (1/0) at the end of the file, 14605 (9/013) for a missing file, 14657 (9/065) if another one has the file. For other failures no page has the number: `IF RETURN-CODE NOT = 0` runs, a look at the number is `UCA053`.
- **After flags 128** the buffer has what it had before the call. Remove a setting for `UCA052`, which is no longer a point: with it the command stops and says so.
- **`check`, `lint` and `analyze` know that after flags 128 the buffer is unchanged.** `check` reports `DAT003` when a program reads the buffer after a `CALL "CBL_READ_FILE" ... X"80"` without having given it a value before (`BUFFER is used, but never given a value` at the use, info, exit status 0), also when the buffer is read before the `CALL` (`DAT003` at the use instead of `DAT002`); `lint` reports it as the warning `DAT003` and exits 1. An item passed to a program which forwards its parameter to the buffer is `DAT003` at its use in the caller, and the graph has no `USES` edge from the `CALL` to the buffer or to that parameter. Give the buffer a value, as `VALUE SPACES`, to silence it. With flags in an item or in a level-78 constant the `CALL` still counts as writing the buffer. With flags `X"80"`, a buffer passed `BY CONTENT` has no `CAL002`; a `file-offset` passed `BY CONTENT` has `CAL002`, as the size which it receives is lost.

  ```cobol
  identification division.
  program-id. SIZE.
  data division.
  working-storage section.
  01 file-handle pic x(4) comp-5 value 0.
  01 file-offset pic x(8) comp-x value 0.
  01 byte-count pic x(4) comp-x value 0.
  01 buffer pic x(5).
  procedure division.
      call "CBL_READ_FILE" using file-handle file-offset byte-count x"80" buffer
      display buffer
      stop run.
  ```

  ```
  cobaltite check --format FREE --dialect MF SIZE.cbl
  ```

  ```
  SIZE.cbl:11:13: remark: BUFFER is used, but never given a value [DAT003]
  ```

  With `01 buffer pic x(5) value spaces.` the command prints nothing and exits 0.
- **With `--input`** a file which the description does not name ends the run, unless it has `other-files = "environment"`.
- **Not yet:** a file in a library (`.lbr`), and the locks on bytes (`CBL_GET_RECORD_LOCK` and the two others).
- **Two runs** have a file together only if both read it with deny-mode 1 or 3. Where the deny-modes would allow more, the second run is refused, and it says so.

## Files, folders and names

**The routines work on the files and folders of the system, and `CBL_COPY_FILE` replaces a target which exists.** With a [description of the input](input/README.md) only the files which it names are there. Names of files go through the mapping of file names, as those of `OPEN`; names of folders do not.

A file which is missing has a number; for other failures no page tells one:

```cobol
identification division.
program-id. FILES.
data division.
working-storage section.
01 old-name pic x(20) value "old.txt".
01 new-name pic x(20) value "new.txt".
procedure division.
call "CBL_DELETE_FILE" using old-name
if return-code = 14605 display "no such file" end-if
call "CBL_COPY_FILE" using old-name new-name
if return-code not = 0 display "not copied" end-if
call "CBL_CREATE_DIR" using "no/folder"
if return-code not = 0 display "no folder" end-if
display return-code
stop run.
```

```
no such file
not copied
no folder
```

- **The run stops at `display return-code`:** which number a missing folder gives is the point [UCA057](../unspecified-behaviour.md#registered-points). `IF RETURN-CODE NOT = 0` is enough for most programs. `--unspecified UCA057=unguaranteed` gives the number of the run-time error which fits, here 14601 (9/009), with a warning.
- **The status** is 0; 14605 (9/013) for a missing file; 14629 (9/037) for a copy onto a file which is read-only. `STOP RUN` looks at it too: `MOVE 0 TO RETURN-CODE` before it.
- **`CBL_CHANGE_DIR`** changes the folder for every name which the program uses after it, in `OPEN`, routines and commands which `OPEN` starts. Files which are open, and the paths in the description of the input, stay where they are. `CBL_GET_CURRENT_DIR` gives the folder as the system writes it, on Windows `D:\data\in`.
- **`CBL_CHECK_FILE_EXIST`** gives the time of the last change. After a missing file its details are not told (`UCA059`).
- **`CBL_JOIN_FILENAME`** puts in "/", on Windows "\". It puts no quotation marks around a name with spaces; `OPEN` needs them.
- **Refused at the `CALL`, before a file changes** (`UCA060`, `UCA061`), as no page tells what happens: names with `*` or `?`, also of folders, `CBL_CHECK_FILE_EXIST` of a folder, a rename to a name which exists or into another folder, also with a folder in only one of the names, a file which the run has open, a copy of a file onto itself, `CBL_DELETE_DIR` of the current folder, and values which the pages do not have.
- **With `--input`** a file which it does not name ends the run, also one which a routine makes. `CBL_CREATE_DIR`, `CBL_DELETE_DIR` and `CBL_CHANGE_DIR` run only with `other-files = "environment"`.
- **A file which another run has open** is not deleted, renamed or copied: the run ends and says so (`UCA060`). A file which others only read can be copied.
- **Changes which a run that was ended has left beside a file**, in `<name>.cobaltite-records`: each routine which gets that file ends the run with `nothing was changed`, before it does anything. Do not delete the file beside it. What to do depends on the message:
  - `has changes of Micro Focus programs which are not in the data file yet`: open the file `I-O` in a Micro Focus program with its `SELECT` and close it. Then the changes are in the file.
  - `is of a later version of Cobaltite and can have changes which are not in the file yet`: do the same with that version.
  - `cannot be read, and it can have changes which are not in the file yet`: give the user who runs the program the permission to read and write the file beside it.
  - `has changes which cannot be read` or `has changes for a data file of another length or checksum, so it is not known whether they are in it`: one of the two files was damaged or changed by something else, and no program can apply the changes. Restore both files from the same backup.
- **A copy which fails half way**, as on a full disk, leaves the target empty or with a part of the source; what it had is gone. Copy to a new name first if the old content matters.
- **A name which ends with "/"** is never that of a file: `CBL_DELETE_FILE` of `"a.dat/"` fails and leaves `a.dat`. `OPEN` of that name gives the status 30 in each mode. A program in Java from an earlier build opened `a.dat`, and `OPEN OUTPUT` emptied it. Take the "/" away if the file is meant.
- **Not yet:** a file in a library (`.lbr`), and a datastore URL (`sql://`).

## Memory

**`CBL_ALLOC_MEM` gives as many bytes as the program asks for, `SET ADDRESS OF` puts a record of `LINKAGE` there, and `CBL_FREE_MEM` takes them back.** A use of memory which is gone stops the run, as long as its address was not given again: with pointers of 4 bytes that can be after 4 GiB in all, with 8 bytes never.

```cobol
identification division.
program-id. MEMORY.
data division.
working-storage section.
01 mem-pointer pointer.
01 mem-size pic x(4) comp-5 value 64.
01 flags pic x(4) comp-5 value 0.
01 status-code pic x(4) comp-5.
linkage section.
01 work-area pic x(64).
procedure division.
call "CBL_ALLOC_MEM" using mem-pointer by value mem-size flags returning status-code
if status-code not = 0 display "no memory" stop run end-if
set address of work-area to mem-pointer
move "Hello!" to work-area
display work-area(1:6)
call "CBL_FREE_MEM" using by value mem-pointer
display work-area(1:6)
stop run.
```

```
Hello!
```

- **The run stops at the second `display`**, after `Hello!`: the record is on storage which is gone.
- **The status** is 0; 157 if there is not so much memory, at most 1 GiB with that of `ALLOCATE`; 181 for bit 1 of the flags together with bit 2 or 3. `ON EXCEPTION` is not taken for these.
- **Fill the memory before you look at it.** The page has it "not initialized to any value", so a look at bytes which nothing was put into ends the run ([UCA072](../unspecified-behaviour.md#registered-points)). `INITIALIZE` leaves `FILLER` out: `MOVE SPACES TO` the record fills all. `--unspecified UCA072=unguaranteed` gives `x"00"`, with a warning.
- **`ACCEPT` of a field of the screen looks at the item, as it shows what is there.** In new memory the run ends at the `ACCEPT` (`UCA072`): write `MOVE SPACES TO` the item first. With the directive `MS` and without `UPDATE` the field starts empty, and nothing is needed (HRLHLHDMSO01U909).
- **`CANCEL` frees the memory of the program which allocated it.** With flags 4 (bit 2) or 1 (shared memory) it stays to the end of the run. For an `INITIAL` program which has ended no page tells it: the next use ends the run (`UCA077`); flags 4 is the way out.
- **Not settled, so the run ends at the `CALL`:** a size of 0 (`UCA069`), a reserved bit in the flags (`UCA070`), more than 64000 bytes of shared memory (`UCA071`), `CBL_FREE_MEM` of `NULL` (`UCA075`) or of an address which is not that of such memory (`UCA076`). After a status which is not 0 a pointer which was not `NULL` before is not told (`UCA073`): set it to `NULL` before the `CALL`.
- **`FREE` does not take this memory**, and `CBL_FREE_MEM` not that of `ALLOCATE`. `malloc` and `dealloc` of the class library go with both routines.

**A called program can allocate the memory, and the caller takes its address with `RETURNING ADDRESS OF`:**

```cobol
identification division.
program-id. MEMCALL.
data division.
working-storage section.
01 mem-size pic x(4) comp-5 value 64.
linkage section.
01 work-area pic x(64).
procedure division.
call "MEMSUB" using mem-size returning address of work-area
display work-area(1:6)
stop run.
end program MEMCALL.
identification division.
program-id. MEMSUB.
data division.
working-storage section.
01 mem-pointer pointer.
01 flags pic x(4) comp-5 value 0.
01 status-code pic x(4) comp-5.
linkage section.
01 mem-size pic x(4) comp-5.
01 mem-area pic x(64).
procedure division using mem-size.
call "CBL_ALLOC_MEM" using mem-pointer by value mem-size flags returning status-code
if status-code = 0
    set address of mem-area to mem-pointer
    move "Hello!" to mem-area
end-if
goback returning mem-pointer.
end program MEMSUB.
```

```
Hello!
```

- **`mem-area` is a record of `LINKAGE` which is no parameter, so each `CALL` of `MEMSUB` starts without its address** (HRCDRHCDIR6S): set it in each call before you use it.

**The pointer has to be at level 01 or 77** ("Must be level 01", HRCLRHCALL1B). One below it is refused before the run, also in a branch which is never reached, and `check` tells it:

```cobol
identification division.
program-id. BELOW.
data division.
working-storage section.
01 list-head.
    03 first-node pointer.
01 status-code pic x(4) comp-5.
01 is-wanted pic x value "N".
procedure division.
display "start"
if is-wanted = "Y"
    call "CBL_ALLOC_MEM" using first-node by value 64 0 returning status-code
end-if
stop run.
```

```
BELOW.cbl:12:5: not supported: CALL "CBL_ALLOC_MEM" with FIRST-NODE, which is below level 01
```

The message goes on with the way out: allocate into a pointer at level 01, then `SET first-node TO` it. Or accept it with `--unspecified UCA074=unguaranteed`: it is taken as one at level 01, with a warning.
