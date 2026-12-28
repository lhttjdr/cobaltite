# Library routines of Micro Focus: byte-stream files

What `CBL_CREATE_FILE`, `CBL_OPEN_FILE`, `CBL_READ_FILE`, `CBL_WRITE_FILE`, `CBL_CLOSE_FILE` and `CBL_FLUSH_FILE` do, and the record locks on such files. Not yet built: a CALL of them ends with "there is no program". Cases: [cases/mf-library-byte-streams.tsv](cases/mf-library-byte-streams.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-library-byte-streams).

## Purpose and limits

- Files read and written by offset and count, without records.
- The same file must not be used by byte-stream routines and COBOL statements (fhbyte).

## Data and states

| Parameter | Type | Values |
| --- | --- | --- |
| filename | `X(n)` | ends at a space or `x"00"` |
| access-mode | `X COMP-X` | open: 1 read, 2 write (deny-mode 0), 3 both; create: 0 |
| deny-mode | `X COMP-X` | 0 all, 1 writing, 2 reading, 3 nothing |
| device | `X COMP-X` | 0 |
| file-handle | `X(4)` | written by create and open |
| file-offset | `X(8) COMP-X` | from 0, to `x"00FFFFFFFF"`; written by a read with flags 128 |
| byte-count | `X(4) COMP-X` | to `x"00FFFF"` |
| flags | `X COMP-X` | 0; for reading also 128, which gives the size of the file |

- A handle is open from create or open until close, or the end of the run unit.

## Decisions

- **RETURN-CODE has the file status as two bytes**, the first one times 256: 9/013 is 14605. 0 is success, and `CBL_FLUSH_FILE` also has -1 (fhbyte).
- **Files outside `--input` and the folders of run are refused** as for OPEN.

## Refusals

- The rows `unsettled` of the table. The two which matter most: reading at or over the end of the file, and access-mode 2 of `CBL_CREATE_FILE`, which the example of the manual passes against its own text.

## Known limits

- None of the routines: not yet.
