# Library routines of Micro Focus: byte-stream files

What `CBL_CREATE_FILE`, `CBL_OPEN_FILE`, `CBL_READ_FILE`, `CBL_WRITE_FILE`, `CBL_CLOSE_FILE` and `CBL_FLUSH_FILE` do. The rules are in `crates/cobaltite-runtime/src/byte_files.rs` for the interpreter and compiled programs, and in `CobolByteFiles.java` for Java. Cases: [cases/mf-library-byte-streams.tsv](cases/mf-library-byte-streams.tsv). Sources: [search record](../docs/evidence/micro-focus.md#mf-library-byte-streams). The CALL itself: [mf-library-text-logic.md](mf-library-text-logic.md#steps).

## Purpose and limits

- Files read and written by offset and count, without records.
- The locks on bytes (`CBL_GET_RECORD_LOCK`, `CBL_TEST_RECORD_LOCK`, `CBL_FREE_RECORD_LOCK`) are not here.

## Data and states

| Parameter | Type | Values |
| --- | --- | --- |
| filename | `X(n)` | ends at a space or `x"00"`; with spaces inside in quotation marks |
| access-mode | `X COMP-X` | 1 read, 2 write (deny-mode 0), 3 both, plus 64 for more than 4 GB; `CBL_CREATE_FILE` also 0, as 2 |
| deny-mode | `X COMP-X` | 0 reading and writing, 1 writing, 2 reading, 3 nothing |
| device | `X COMP-X` | 0 |
| file-handle | `X(4) COMP-5` | written by create and open |
| file-offset | `X(8) COMP-X` | from 0, without 64 to 4,294,967,295; written by a read with flags 128 |
| byte-count | `X(4) COMP-X` | the whole range |
| flags | `X COMP-X` | 0; for reading also 128, which gives the size of the file |

- **A handle** is a number of the run unit: a called program can use it, and `CANCEL` does not close it. It is open until close or `STOP RUN`.
- **`RETURN-CODE` has three states** after a call: a number; "not 0, number not told"; "not told". In the second a comparison with 0 is known. Every other look at a number which is not told is the point of its row: `DISPLAY`, `MOVE`, passing it on, the exit status at `STOP RUN`. A new value ends the state: `MOVE`, a CALL of a program, a routine without `RETURNING`. A logic routine and a CALL with `RETURNING` leave it.

- **What is not told is a mark** on the bytes of the item, as for undefined bytes (`Marks::mark_point`), with the point and whether the status is a failure. A `RETURN-CODE` which goes from a called program to its caller takes the mark along (`Marks::pass`). In Java `RETURN-CODE` is a field: an area `codeMarks` beside it has the marks.
- **The lock of other runs** is that of COBOL files, `.cobaltite-lock`, taken together by those which only read and deny no reading, else alone. `.cobaltite-bytes` beside it tells that the deny-mode of one which has it would let others in.

Only the bytes which a routine reads in a call have to be known: [the accessor of all routines](mf-library-memory.md#the-bytes-which-a-routine-uses).

## Steps

1. The name: end, quotation marks, then the mapping of file names, as for `OPEN`.
2. With `--input`: is the file named there, or is there `other-files = "environment"`.
3. Modes, device and flags; the deny modes of the other handles of this run and of other runs.
4. The file. A failure leaves handle and buffer as they were.

## Decisions

- **`RETURN-CODE` has the file status as two bytes**, the first one times 256 (HRCLRHCALL7J, HRCLRHCALL04). It is always the ANSI'74 status, else 9/nnn: 12592 at the end of the file, 14605 for a missing file, 14657 for a denied one.
- **`CBL_CREATE_FILE` takes 1, 2 and 3** (HRCLRHCALL1O). The older chapters have only 0, which runs too.
- **A read over the end gives the bytes there**, as the example needs it (HRCLRHCALL7C); its `RETURN-CODE` is not told.
- **A read with flags 128 leaves the buffer as it was**, in run, compiled programs and Java, without a mark and without a point (MLB-020). The page has only the size in `file-offset` (HRCLRHCALL3K). A published result of the vendor's knowledge base has status 0 and "no data is received into his input buffer", until flags was 0 (community.rocketsoftware.com, article 18676, KB 7148, 2013); its program is told and not shown, and no release is named. Bytes which were not known before are not known after it: memory of `CBL_ALLOC_MEM` (`UCA072`) and the details of a missing file (`UCA059`, MLM-116).
- **`byte-count` 0 extends a file at every level** (HRCLRHCALL57). No page tells what the new bytes hold; they are `x"00"`, as the system makes them.
- **A program of the user with the name of a routine is called instead of it**, as for the other routines.
- **`--input` counts for these routines as for `OPEN`.** Without it the file is that of the system.

## Refusals

| Point | Rows | With `unguaranteed` |
| --- | --- | --- |
| `UCA051`: `RETURN-CODE` of a read over the end | MLB-021, 051, 052, 076 | 0 |
| `UCA053`: the number of a failure | MLB-035, 047, 048, 054, 058, 059, 061 | 9/nnn of the run-time error which fits, in the row |
| `UCA054`: a write behind the end of the file, which leaves a gap | MLB-030 | `x"00"` in the gap |
| `UCA055`: a value which the page does not allow: modes, device, flags, a count larger than the buffer | MLB-007, 010, 023, 027, 046 | none |
| `UCA056`: the file is open by a COBOL `OPEN` of the same run | MLB-012 | none |

## Known limits

- In Java the name of the routine has to be a literal, as for the other routines.
- Where the item of a status is not followed, as for a name in an item which the program makes from parts, or the item of `RETURNING` of such a `CALL`, the points `UCA051` and `UCA053` are asked at the `CALL`.
- **check, lint and the graph have a write of the buffer which does not happen:** `CBL_READ_FILE` with the literal `X"80"` for flags counts as writing it, as with `X"00"` (`of_routine` in `crates/cobaltite-semantics/src/calls.rs` leaves out only file-offset and byte-count). The value which the buffer had before still reaches what comes after (MLB-020). For flags in an item, whose value is not known, a write is right.
- Between two runs only files which are read with deny-mode 1 or 3 are open together. Where the deny-modes would allow more it is refused: the locks between runs know only alone and together.
- A file in a library (`.lbr`) and the locks on bytes: not yet, refused with the name.
- `CBL_FLUSH_FILE` gives -1 where the system cannot flush (HRCLRHCALL25). No system on which we run does that, so no case has it.
