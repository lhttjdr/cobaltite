# Files of one run

How sequential, line sequential, relative and indexed files work in one program run: `OPEN`, `CLOSE`, `READ`, `WRITE`, `REWRITE`, `DELETE`, `START`, their status, declaratives, record lengths and names. The cases are in [files.tsv](cases/files.tsv), for Micro Focus on UNIX.

Page IDs are those of Enterprise Developer 2.1 in English, unless an edition is named; in other editions the same ID can be another page. Directives (HRCDR...) are cited from Enterprise Developer 11.0 in Japanese, file names (emrunt, fhscod, fhfsta, fhorgs, fhfile, fhcnfg, fhmisc) from Server Express 2.0.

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
- **`ORGANIZATION RECORD SEQUENTIAL`** is `SEQUENTIAL` in every release (fhform of Object COBOL 4.1, BKFHFHORGSS004), and the directive `SEQUENTIAL` does not change it: that counts "without the qualifier LINE or RECORD" (fhdfed of Net Express 3.0). GnuCOBOL has it, `BINARY SEQUENTIAL` and `RECORD BINARY SEQUENTIAL` as `SEQUENTIAL` (cobc 3.2).
- **`ORGANIZATION BINARY SEQUENTIAL` of Micro Focus** is `SEQUENTIAL`, and `LINE SEQUENTIAL` with `RM"ANSI"` (HRLHLHDRMF01U904). With `RM` and `SEQUENTIAL"LINE"` it stays record sequential (compatibility-guide-102 of COBOL for UNIX 5.0). With `SEQUENTIAL"ADVANCING"` it is the point `UFI054`. It came with language level 2.0, so the levels 1 to 3 refuse it.
- **`RECORD DELIMITER` of Micro Focus** does nothing up to 3.0. From 4.0 on `LINE-SEQUENTIAL` and `BINARY-SEQUENTIAL` are the point `UFI053` where `ORGANIZATION` does not tell the kind of the file and the name is of another kind (HRLHLHPDF209 against GUID-C343BC7C). The decision is made when the program is lowered, so nothing runs before it.
- **Line sequential files** have lines without the spaces at their end. For Micro Focus a character below x"20" has x"00" before it, and the platform of the rules decides how a line ends.
- **Relative and indexed files** are in memory while open and written when closed. A relative file has, for each number, the length of the record and room for the longest one.
- **The format of indexed files**, and the record of their keys, are in [indexed-file-format.md](indexed-file-format.md).
- **An indexed file which a program of Micro Focus made begins with the description of its keys.** One of another dialect or of an older version has only its records, as a sequential one. There `OPEN` sees that the keys of the program are others only where the records show it: two with the same value of a key without duplicates.
- **A file** is closed, open in a mode, or closed with lock. An open one has a position: before a record, at a record which was read, or none after a failed `READ` or `START`.

## Steps

1. A statement gets its operands: the record area, the length from `DEPENDING ON`, the number from `RELATIVE KEY` where the access is not sequential.
2. The file does it and gives a status.
3. The status goes to the item of `FILE STATUS`; then the record area, the length, `RELATIVE KEY` and `LINAGE-COUNTER` are set, and `INTO` moves the record.
4. `AT END` or `INVALID KEY` of the statement is executed, else the `USE` procedure for the file. With neither and without a `FILE STATUS`, a failure ends the run with a message.
5. At the end of the run open files are closed, in the same way as by `CLOSE`.

## Decisions

- **Status codes** are those of the manual (HRLHLPDF613U903 to HRLHLPDF613U908), and 9/nnn where the run-time error has no other code (fhscod of Server Express 2.0).
- **Which of two states a `WRITE` or `REWRITE` has whose record has a length which is not valid, while the file is not open for it or has no record for it, is UFI056**: 48, 49 or 43, or 44. For GnuCOBOL the state of the file counts, measured with cobc 3.2 (FILES-790 to FILES-792). ISO leaves it to the implementor, and the pages of IBM and Micro Focus have no order, so there the run stops (FILES-800 to FILES-808); `unguaranteed` does as cobc (FILES-793, FILES-798, FILES-799): [the pages](../docs/evidence/README.md#state-before-length).
- **`RELATIVE KEY` is not read in sequential access**: only `READ` and `WRITE` set it (HRLHLHPDFC0E, HRLHLHPDFB02).
- **`INTO` and `FROM` are a `MOVE`** by the kinds of the record and the item (HRLHLHPDFB02, HRLHLHPDFB04, HRLHLHPDFC0E, HRLHLHPDFB05; X3.23-1985 VII-45), for Micro Focus and ISO. Two differences are under Known limits: here `READ INTO` of IBM takes the record as characters, and cobc does so for GnuCOBOL, but not Cobaltite. Exceptions, which move as groups are moved:
  - `READ INTO` and `RETURN INTO` if the file has `RECORD VARYING` (HRLHLHPDFB04; X3.23-1985 VII-45, general rule 8b, for `READ`). Not for line sequential files, where the clause has no effect (HRLHLHPDF40I). `WRITE`, `REWRITE` and `RELEASE FROM` have no such exception. The rule `files.into-with-varying` decides: also a group move for IBM (Enterprise COBOL 6.5, READ and RETURN) and ISO, for GnuCOBOL as from a file without the clause (measured).
  - `READ INTO` and `WRITE FROM` with `NOIOCONV` (HRCDRHCDIR3U). The page does not name `RETURN`.
- **`REWRITE` to another length** within `RECORD VARYING` is done for indexed and relative files: HRLHLHPDFB05 asks for the same length only for sequential ones, and X3.23-1985 IX, `REWRITE` general rule 12, for a length within the clause. HRLHLPDF613U908 has 45 "(all files)" for it.
- **Records of several lengths in an indexed file** have a header for the file and for each record, the same bytes from `run`, compiled programs and Java. A file without that header whose records all have the longest length, as older versions of the Java runtime wrote them, gives 39, and a warning names [the page](../docs/using/java-files.md) with the remedy. In a relative file each slot has the length of its record (fhfile of Server Express 2.0, 14.3.4).
- **`VALUE OF FILE-ID`** names the file by `Program::named_by_file_id`, one rule for the lowering, the data flow and the graph. For Micro Focus it overrides a name in `ASSIGN` (HRLHLHPDF40S) and gives `DISK` alone its name (HRLHLHPDF209); the name is mapped as an external file name. For RM/COBOL the name in `ASSIGN` takes precedence (p. 107 of the Language Reference 12), and for GnuCOBOL too (cobc 3.2). With `PRINTER` alone it is refused: the first page overrides only a name, and the second makes it the printer. Where it overrides another name in `ASSIGN`, `Program::check_file_ids` gives the warning `check.files.file-id`, which `run`, `compile` and `java` give too (COBCH1658); the quotes of a literal and the case of a word make no other name. An undeclared name in the clause is an item of `PIC X(256)` for RM/COBOL (p. 107) and with `DIALECT"RM"` (GUID-DE0AF376), and refused otherwise (HRLHLHPDF40S).
- **`FDCLEAR`** (HRCDRHCDIR35) clears the record area after a `WRITE` whose status is not 2x or 34 (`leaves_record_area`, `Condition::AreaKept`): with an invalid key, or beyond the boundaries of a sequential file, "the contents of the record area are unaffected" (HRLHLHPDFC0E). For 48, 44, 30 and 9/nnn no page says so: that it clears then, "at each write operation", is our reading. No program gets 34 with a Micro Focus dialect, as a full disk is 9/007; the rule is tested in `cobaltite-runtime`.
- **`SAME RECORD AREA`**: what is read is in the records of all the files, whichever of them the program names (HRLHLHPDF20A).
- **The keys of an indexed file at `OPEN`**: with `KEYCHECK`, the default, all have to be named and match, else 39 (HRCDRHCDIR3Z, Enterprise Developer). The order of the alternate keys does not count. Older manuals differ: KEYCHECK of Object COBOL 4.1 to Server Express 2.0 (cyadir) only compares the number of keys, and `KEYCHECK=OFF` of the file handler in Server Express 2.0 (fhcnfg) still wants the keys which are named to match.
- **A run-time error can be recoverable in one edition and fatal in another**, and only a recoverable one gives a status: 021 is fatal in Server Express (emrunt) and recoverable in Enterprise Developer 6.0 and later.
- **`OPEN I-O` of a line sequential file is allowed**: `REWRITE-LS` is on by default (HRCDRHCDIR5Q, HRLHLHPDFA07).

## Refusals

- What the lowering does not know is refused with its place in the source before the program starts. The rows with `no` in the table are such refusals.
- A `USE` procedure for a mode asks for the point `URR014`.
- `NOANS85` and `ANS85"SYNTAX"`, whose statuses the manuals tell for few conditions, are refused before the run; so is `OPEN EXTEND` with `NOOPTIONAL-FILE` of a file without `OPTIONAL`.
- A line longer than the record, a control character without x"00" before it, and `REWRITE` of a line by a shorter one end the run at the statement, as not known.

## Known limits

Not yet, though the manual describes it; each is a row marked `defect`:

- `OPEN` of an indexed file without the record of its keys gives 00 with another place, length or number of keys, and `READ` by such a key with `NOKEYCHECK` does not give 39.
- `OPEN I-O` of an indexed or relative file which may only be read gives 00, not an error.
- `REWRITE` of a line by a shorter one ends the run, though it is successful (HRLHLHPDFB05); only what is left of the old line is not told.
- A part record at the end of a file gives 04, not 9/018 (emrunt), and `OPEN` in a folder which is not there 30, not 9/009.
- `ADVANCING` for a line sequential file; `USE` for a mode; split keys; `SUPPRESS`; `START WITH SIZE`; `DELETE FILE`; `REVERSED`; `ASSIGN TO DISK` without `VALUE OF FILE-ID`, and `TO LINE ADVANCING FILE`.
- Java refuses a `SORT` file whose `RECORD` clause has more characters than its records.
- IBM: `READ INTO` of a numeric record without `RECORD VARYING` is to follow the rules of `MOVE` (Enterprise COBOL 4.2 and 6.5, READ). Here the record is taken as characters: `PIC 9(3)V9` with 12.3 is 123.00 in an edited item, and a `COMP-3` record ends the run as no valid number.
- GnuCOBOL: `READ INTO` and `RETURN INTO` take the record of every file as characters (measured with cobc 3.2: `PIC 9(3)V9` with 12.3 is 123 in a number). Here a numeric record without `RECORD VARYING` keeps its decimals.
