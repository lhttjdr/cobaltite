# Library routines of Micro Focus: files, folders and file names

What `CBL_CHECK_FILE_EXIST`, `CBL_COPY_FILE`, `CBL_DELETE_FILE`, `CBL_RENAME_FILE`, `CBL_CREATE_DIR`, `CBL_DELETE_DIR`, `CBL_CHANGE_DIR`, `CBL_READ_DIR`, `CBL_GET_CURRENT_DIR`, `CBL_SPLIT_FILENAME`, `CBL_JOIN_FILENAME` and `CBL_LOCATE_FILE` do. Not yet built: a CALL of them is named before the first statement and ends the run where it is reached ([library-routines.md](library-routines.md)). Cases: [cases/mf-library-files.tsv](cases/mf-library-files.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-library-files). The CALL itself: [mf-library-text-logic.md](mf-library-text-logic.md#steps).

## Purpose and limits

- Whole files and folders, and names as text. Bytes in files are in [mf-library-byte-streams.md](mf-library-byte-streams.md).
- The searches of a folder (`CBL_DIR_SCAN_START`, `_READ`, `_END`), `CBL_FILENAME_CONVERT` and `CBL_FILENAME_MAX_LENGTH` are not here.

## Data and states

- **The current folder** belongs to the run unit; `CBL_CHANGE_DIR` changes it for every file and routine after it.
- **The group of split and join** has 24 bytes, all numbers COMP-X: length `X(2)`, flag1 `X`, flag2 `X`, then `X(2)` each: offset and length of path, basename and extension, total-length, length of the split buffer, length of the join buffer, length of the first component. Offsets count from 1.
- **flag1:** bit 0 capitals, bit 1 ended by `x"00"`. **flag2:** bit 0 wildcard in basename or extension, bit 1 in the path, bit 2 significant spaces.
- **The status** of the routines of files and folders is a file status as a number, with the three states of [the byte streams](mf-library-byte-streams.md#data-and-states). Split, join, locate and `CBL_GET_CURRENT_DIR` have small numbers of their own.

## Decisions

- **A missing file is 14605**, 9/013, in check, copy, delete and rename (HRCLRHCALL7J shows it for delete and has one rule for all).
- **The date of `CBL_CHECK_FILE_EXIST` is that of the last change.** The page says both (HRCLRHCALL1I).
- **Join puts in "/" on UNIX**, by the example (HRCLRHCALL0B), though the page of the routine says a backslash (HRCLRHCALL2S).
- **The length of a path is without its last "/"**, by the introduction (HRCLRHCALL0A); no page prints the number.
- **`CBL_COPY_FILE` replaces a target which exists.** The routine "emulates the equivalent operating system call" (fhdire of Object COBOL 4.1), and the one failure told is a read-only target, 9/37 (mgcblr of Server Express 4.0 SP2).
- **Join puts no quotation marks around its result:** no page says that it does (HRCLRHCALL2S).
- **A program of the user with the name of a routine is called instead of it**, as for the other routines.
- **Split and join work on text only** and need no file.
- **`--input` counts as for `OPEN`:** each file read, made or removed has to be named there, unless `other-files = "environment"`. It names no folders, so making, removing and changing them needs that key. Without `--input` files and folders are those of the system.

## Refusals

| Point | Rows | With `unguaranteed` |
| --- | --- | --- |
| the number of a failure | MLF-023 to 025, 027, 030, 035, 080, 085 | 9/nnn of the run-time error which fits, if the row has one |
| the target of a rename exists, or has another folder; a copy onto itself | MLF-015, 020, 021 | none |
| wildcards, a folder in `CBL_CHECK_FILE_EXIST`, a file which is open, the current folder in `CBL_DELETE_DIR` | MLF-006, 010, 018, 081 | none |
| the details of a missing file | MLF-005 | as before the call |
| split of "/file", "\\" and ":" on Linux, join with a path of one letter, a group of 23 bytes | MLF-039, 077 to 079 | in the row |
| values which the page does not allow: length of the group, user-mode, path-flag, illegal names | MLF-046, 054, 068, 071 | none |

## Known limits

- None of the routines: not yet.
- Files in a library (`.lbr`) and datastore URLs: not yet, refused with the name.
- Files striped by the file handler: each routine works on the first stripe only (HRCLRHCALL1I).
