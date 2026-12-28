# Files of one run

How sequential, line sequential, relative and indexed files work in one program run: `OPEN`, `CLOSE`, `READ`, `WRITE`, `REWRITE`, `DELETE`, `START`, their status, declaratives, record lengths and names. The cases are in [files.tsv](cases/files.tsv), for Micro Focus on UNIX.

## Purpose and limits

- All dialects use the same code. What they do differently comes from the rule files (`files.*` of `MF-run.toml`, `IBM-run.toml`, `GC-run.toml` and others).
- Not here: files which several runs, or several descriptions in one run, have open at once; pipes; `SORT` and `MERGE`; reports.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-ir/src/files.rs` | Reads `SELECT`, `FD` and the statements. Refuses what cannot be executed, before anything runs |
| `crates/cobaltite-ir/src/declaratives.rs` | Which `USE` procedure belongs to a file |
| `crates/cobaltite-runtime/src/files.rs` | `SequentialFile`: record sequential, line sequential and printer files; `FileRules`; the path from an assigned name |
| `crates/cobaltite-runtime/src/keyed.rs` | `KeyedFile`: indexed and relative files |
| `crates/cobaltite-runtime/src/connection.rs` | One of both, and what `run` and compiled programs share |
| `crates/cobaltite-interp/src/files.rs` | The statements in `run`: record area, status item, `RELATIVE KEY`, `LINAGE-COUNTER`, declaratives |
| `crates/cobaltite-llvm`, `crates/cobaltite-native` | The same statements in compiled programs, with the files of the runtime |
| `crates/cobaltite-java/src/files.rs`, `keyed.rs` | The statements in Java; `CobolFile.java` and `KeyedFile.java` are a second implementation of the files |

## Data and states

- **Sequential files** are read and written as they go. Records of one length follow each other; records of different lengths have a header for the file and for each record.
- **Line sequential files** have lines without the spaces at their end. For Micro Focus a character below x"20" has x"00" before it, and the platform of the rules decides how a line ends.
- **Relative and indexed files** are in memory while open and written when closed. A relative file has, for each number, the length of the record and room for the longest one.
- **An indexed file does not hold the description of its keys.** Its records are in the file as in a sequential one. `OPEN` sees that the keys of the program are others only where the records show it: two with the same value of a key without duplicates.
- **A file** is closed, open in a mode, or closed with lock. An open one has a position: before a record, at a record which was read, or none after a failed `READ` or `START`.

## Steps

1. A statement gets its operands: the record area, the length from `DEPENDING ON`, the number from `RELATIVE KEY` where the access is not sequential.
2. The file does it and gives a status.
3. The status goes to the item of `FILE STATUS`; then the record area, the length, `RELATIVE KEY` and `LINAGE-COUNTER` are set, and `INTO` moves the record.
4. `AT END` or `INVALID KEY` of the statement is executed, else the `USE` procedure for the file. With neither and without a `FILE STATUS`, a failure ends the run with a message.
5. At the end of the run open files are closed, in the same way as by `CLOSE`.

## Decisions

- **Status codes** are those of the manual (HRLHLPDF613U903 to HRLHLPDF613U908), and 9/nnn where the run-time error has no other code (fhscod of Server Express 2.0).
- **`RELATIVE KEY` is not read in sequential access**: only `READ` and `WRITE` set it (HRLHLHPDFC0E, HRLHLHPDFB02).
- **`OPEN I-O` of a line sequential file is allowed**: `REWRITE-LS` is on by default (HRCDRHCDIR5Q, HRLHLHPDFA07).

## Refusals

- What the lowering does not know is refused with its place in the source before the program starts. The rows with `no` in the table are such refusals.
- A `USE` procedure for a mode asks for the point `URR014`.
- A line longer than the record, a control character without x"00" before it, and `REWRITE` of a line by a shorter one end the run at the statement, as not known.

## Known limits

Not yet, though the manual describes it; each is a row marked `defect`:

- `OPEN` of an indexed file with another place, length or number of keys gives 00: the file does not hold them.
- `ADVANCING` for a line sequential file; `USE` for a mode; split keys; `SUPPRESS`; `START WITH SIZE`; `DELETE FILE`; `REVERSED`; `ASSIGN TO DISK` and `TO LINE ADVANCING FILE`.
- Java differs from `run` in `READ INTO` of a numeric record, in the lengths of variable records of indexed and relative files, and in `SAME RECORD AREA`.
