# Library routines of Micro Focus: files, folders and file names

What `CBL_CHECK_FILE_EXIST`, `CBL_COPY_FILE`, `CBL_DELETE_FILE`, `CBL_RENAME_FILE`, `CBL_CREATE_DIR`, `CBL_DELETE_DIR`, `CBL_CHANGE_DIR`, `CBL_READ_DIR`, `CBL_GET_CURRENT_DIR`, `CBL_SPLIT_FILENAME`, `CBL_JOIN_FILENAME` and `CBL_LOCATE_FILE` do. The rules are in `crates/cobaltite-runtime/src/whole_files.rs` for the interpreter and compiled programs, which reach them through `byte_files.rs`, and in `CobolWholeFiles.java` for Java, which `CobolByteFiles.java` calls. Cases: [cases/mf-library-files.tsv](cases/mf-library-files.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-library-files). The CALL itself: [mf-library-text-logic.md](mf-library-text-logic.md#steps).

## Purpose and limits

- Whole files and folders, and names as text. Bytes in files are in [mf-library-byte-streams.md](mf-library-byte-streams.md).
- The searches of a folder (`CBL_DIR_SCAN_START`, `_READ`, `_END`), `CBL_FILENAME_CONVERT` and `CBL_FILENAME_MAX_LENGTH` are not here.

## Data and states

- **The current folder** belongs to the run unit; `CBL_CHANGE_DIR` changes it for every file and routine after it.
  - The folder of the process never changes, as Java cannot change it. A state of the run (`crates/cobaltite-runtime/src/current_folder.rs`, in Java `Cobol.folder`) is put before a relative path which the program names, after the mapping of file names.
  - Paths in the description of the input, locks and files which are open stay as they are. A command which `OPEN` starts begins in the changed folder.
- **The last path of `CBL_LOCATE_FILE`** with user-mode 1 or 2, its path-flag and name, is kept for user-mode 2 (MLF-071).
- **The group of split and join** has 24 bytes, all numbers COMP-X: length `X(2)`, flag1 `X`, flag2 `X`, then `X(2)` each: offset and length of path, basename and extension, total-length, length of the split buffer, length of the join buffer, length of the first component. Offsets count from 1.
- **flag1:** bit 0 capitals, bit 1 ended by `x"00"`. **flag2:** bit 0 wildcard in basename or extension, bit 1 in the path, bit 2 significant spaces.
- **The status** of the routines of files and folders is a file status as a number, with the three states of [the byte streams](mf-library-byte-streams.md#data-and-states). Split, join, locate and `CBL_GET_CURRENT_DIR` have small numbers of their own.

Only the bytes which a routine reads in a call have to be known: [the accessor of all routines](mf-library-memory.md#the-bytes-which-a-routine-uses).

## Decisions

- **A missing file is 14605**, 9/013, in check, copy, delete and rename (HRCLRHCALL7J shows it for delete and has one rule for all).
- **The date of `CBL_CHECK_FILE_EXIST` is that of the last change.** The page says both (HRCLRHCALL1I).
- **Join puts in "/" on UNIX**, by the example (HRCLRHCALL0B), though the page of the routine says a backslash (HRCLRHCALL2S).
- **The length of a path is without its last "/"**, by the introduction (HRCLRHCALL0A); no page prints the number.
- **`CBL_COPY_FILE` replaces a target which exists.** The routine "emulates the equivalent operating system call" (fhdire of Object COBOL 4.1), and the one failure told is a read-only target, 9/37 (mgcblr of Server Express 4.0 SP2).
- **Join puts no quotation marks around its result:** no page says that it does (HRCLRHCALL2S).
- **A program of the user with the name of a routine is called instead of it**, as for the other routines.
- **Split and join work on text only** and need no file.
- **`CBL_LOCATE_FILE` and `CBL_RENAME_FILE` find separators by the system the program runs on:** `/`, on Windows `\` and `:` too. Split takes all three, as its page has it, and asks `UCA063` for the two which are characters of a name elsewhere. Join takes all three as the end of a path (HRCLRHCALL2S).
- **An empty part of a split name has the offset where it would begin**: no page gives one (MLF-042).
- **A file which another run has open is not touched** (MLF-018): the lock of COBOL files is taken for the time of the routine. The run is refused (`UCA060`), as no page has a status for it. The source of a copy takes the lock and the mark of a reader (`Apart`), so other readers can have it.
- **Changes which a run that was ended has left beside a file** are neither lost nor passed over (MLF-103): `left_beside` looks at them once the lock is there, and the routine is refused. Deleting or renaming only the data would lose them. One which this run may not read is refused too (MLF-105), as at OPEN: it can have some.
- **A name with a separator at its end can only be that of a folder** (MLF-102). Java drops the separator from a `Path`, so it is looked at in the text (`namesFolder`).
- **A copy is not done whole or not at all** (MLF-101): the target is emptied and written, as with the call of the system.
- **An error of the system which fits no row ends the run with its text** (MLF-073).
- **`--input` counts as for `OPEN`:** each file read, made or removed has to be named there, unless `other-files = "environment"`. It names no folders, so making, removing and changing them needs that key. Without `--input` files and folders are those of the system.

## Refusals

| Point | Rows | With `unguaranteed` |
| --- | --- | --- |
| `UCA057`: the number of a failure which a run-time error fits | MLF-023, 027, 035, 080, 085, 102 | 9/nnn of that run-time error, in the row |
| `UCA058`: the number of a failure which none fits | MLF-024, 025, 030 | none |
| `UCA059`: the details of a missing file | MLF-005 | as before the call |
| `UCA060`: wildcards, a folder in `CBL_CHECK_FILE_EXIST`, a copy onto itself, a rename to a name which exists or into another folder, a file which this or another run has open, the current folder in `CBL_DELETE_DIR` | MLF-006, 010, 015, 018, 020, 021, 081 | none |
| `UCA061`: values which the page does not allow: lengths and offsets, user-mode, path-flag, illegal names | MLF-030, 046, 054, 068, 071 | none |
| `UCA062`: split of a file in the root | MLF-039 | the path is the separator |
| `UCA063`: split of a name with `\` or `:` on Linux and UNIX | MLF-077 | they are separators |
| `UCA064`: join with a path of one letter on Linux and UNIX | MLF-078 | a folder, no colon is added |
| `UCA065`: a group of 23 bytes | MLF-079 | the last item gets its one byte |

A point without a value is asked before a file changes. `UCA057` to `UCA059` are marks, as [those of the byte streams](mf-library-byte-streams.md#data-and-states).

## Known limits

- In Java the name of the routine has to be a literal, as for the other routines.
- A status or details which are not followed are asked at the `CALL`, as for [the byte streams](mf-library-byte-streams.md#known-limits).
- A relative path in a variable which names a configuration file, or a folder for `mfextmap.dat`, counts from the folder in which the run began (MLF-104).
- Files in a library (`.lbr`) and datastore URLs: not yet, refused with the name.
- Files striped by the file handler: each routine works on the first stripe only (HRCLRHCALL1I).
