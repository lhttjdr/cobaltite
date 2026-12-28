# Library routines of Micro Focus: files, folders and file names

What `CBL_CHECK_FILE_EXIST`, `CBL_COPY_FILE`, `CBL_DELETE_FILE`, `CBL_RENAME_FILE`, `CBL_CREATE_DIR`, `CBL_DELETE_DIR`, `CBL_CHANGE_DIR`, `CBL_READ_DIR`, `CBL_GET_CURRENT_DIR`, `CBL_SPLIT_FILENAME`, `CBL_JOIN_FILENAME` and `CBL_LOCATE_FILE` do. Not yet built: a CALL of them ends with "there is no program". Cases: [cases/mf-library-files.tsv](cases/mf-library-files.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-library-files).

## Purpose and limits

- Whole files and folders, and names as text. Bytes in files are in [mf-library-byte-streams.md](mf-library-byte-streams.md).
- The searches of a folder (`CBL_DIR_SCAN_BEGIN` or `_START`, `_READ`, `_END`) are not here.

## Data and states

- The current folder belongs to the run unit; `CBL_CHANGE_DIR` changes it.
- The group of split and join has 24 bytes, all numbers COMP-X: length `X(2)`, flag1 `X`, flag2 `X`, then `X(2)` each: offset and length of path, basename and extension, total-length, length of the split buffer, length of the join buffer, length of the first component. Offsets count from 1.
- flag1: bit 0 capitals, bit 1 ended by `x"00"`. flag2: bit 0 wildcard in basename or extension, bit 1 in the path, bit 2 significant spaces.

## Decisions

- **The date of `CBL_CHECK_FILE_EXIST` is that of the last change** (HRCLRHCALL0A of Enterprise Developer 11.0). The older chapters say creation.
- **Split and join work on text only** and need no file.
- **Files outside `--input` and the folders of run are refused** as for OPEN.

## Refusals

- The rows `unsettled` of the table. A program which only asks for zero or not zero does not need the number of a failure.

## Known limits

- None of the routines: not yet.
- Files striped by the file handler: each routine works on the first stripe only (fhdire).
