# Files of one run

How sequential, line sequential, relative and indexed files work in one program run: `OPEN`, `CLOSE`, `READ`, `WRITE`, `REWRITE`, `DELETE`, `START`, their status, declaratives, record lengths and names. The cases are in [files.tsv](cases/files.tsv), for Micro Focus on UNIX.

Page IDs are those of Enterprise Developer 2.1 in English, unless an edition is named; in other editions the same ID can be another page. Directives (HRCDR...) are cited from Enterprise Developer 11.0 in Japanese, file names (emrunt, fhscod, fhfsta, fhorgs, fhfile, fhcnfg, fhmisc) from Server Express 2.0.

## Purpose and limits

- All dialects use the same code. What they do differently comes from the rule files (`files.*` of `MF-run.toml`, `IBM-run.toml`, `GC-run.toml` and others).
- Not here: files which several runs, or several descriptions in one run, have open at once; `SORT` and `MERGE`; reports; pipes, of which one left open at the end of a run or at `CANCEL` is in [policy-at-run-time.md](policy-at-run-time.md).

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-ir/src/files.rs` | Reads `SELECT`, `FD` and the statements. Refuses what cannot be executed, before anything runs |
| `crates/cobaltite-ir/src/declaratives.rs` | Which `USE` procedure belongs to a file |
| `crates/cobaltite-runtime/src/files.rs` | `SequentialFile`: record sequential, line sequential and printer files; `FileRules`; the path from an assigned name |
| `crates/cobaltite-runtime/src/keyed.rs` | `KeyedFile`: indexed and relative files |
| `crates/cobaltite-runtime/src/connection.rs` | One of both, and what `run` and compiled programs share |
| `crates/cobaltite-runtime/src/rm_statuses.rs` | The statuses of RM/COBOL with `FILETYPE"21"`; the same in `CobolFile.java` |
| `crates/cobaltite-interp/src/files.rs` | The statements in `run`: record area, status item, `RELATIVE KEY`, `LINAGE-COUNTER`, declaratives |
| `crates/cobaltite-llvm`, `crates/cobaltite-native` | The same statements in compiled programs, with the files of the runtime |
| `crates/cobaltite-java/src/files.rs`, `keyed.rs` | The statements in Java; `CobolFile.java` and `KeyedFile.java` are a second implementation of the files |

## Data and states

- **Sequential files** are read and written as they go. Records of one length follow each other; records of different lengths have a header for the file and for each record.
- **`ORGANIZATION RECORD SEQUENTIAL`** is `SEQUENTIAL` in every release (fhform of Object COBOL 4.1, BKFHFHORGSS004), and the directive `SEQUENTIAL` does not change it: that counts "without the qualifier LINE or RECORD" (fhdfed of Net Express 3.0). GnuCOBOL has it, `BINARY SEQUENTIAL` and `RECORD BINARY SEQUENTIAL` as `SEQUENTIAL` (cobc 3.2).
- **`ORGANIZATION BINARY SEQUENTIAL` of Micro Focus** is `SEQUENTIAL`, and `LINE SEQUENTIAL` with `RM"ANSI"` (HRLHLHDRMF01U904). With `RM` and `SEQUENTIAL"LINE"` it stays record sequential (compatibility-guide-102 of COBOL for UNIX 5.0). With `SEQUENTIAL"ADVANCING"` it is the point `UFI054`. It came with language level 2.0, so the levels 1 to 3 refuse it.
- **`RECORD DELIMITER` of Micro Focus** does nothing up to 3.0. From 4.0 on `LINE-SEQUENTIAL` and `BINARY-SEQUENTIAL` are the point `UFI053` where `ORGANIZATION` does not tell the kind of the file and the name is of another kind (HRLHLHPDF209 against GUID-C343BC7C). The decision is made when the program is lowered, so nothing runs before it.
- **`FILETYPE"21"` of Micro Focus** gives the statuses of RM/COBOL (BKCGCGRMSCS003). `File::rm_statuses` says so for a file by the settings of its `SELECT`. The files keep the statuses of Micro Focus inside, so that declaratives, `AT END`, `INVALID KEY` and `RM-FILE-ERRORS` go by them; `rm_statuses.rs` maps only what the item gets and what a message says. 9/007, 9/009, 9/018, 9/021, 9/029, 9/041, 9/042 and 9/129 are the point `UFI061` (accepted, they are 34 or 24, 35, 98, 30, 41, 98, 30 and 24, those of RM/COBOL itself), decided when the item gets the status and before it changes. An `EXTERNAL` file whose programs differ in it is refused where one has `FILE STATUS`.
- **`INTEROP=RM` of the file handler configuration file** (GUID-D5474B13) is checked when the run starts, for each file which some statement opens (`File::is_opened`), by its `FileKind`: `Handler::refused_interop`. A record sequential file with records of one length runs as it is; line sequential files and those for a printer are `UFI062`.
- **`DIALECT"RM"`** lets `RECORD DELIMITER` tell the organization (GUID-C343BC7C) and has `CODE-SET` in the `SELECT` (GUID-B364669E). Both are read, and the run is refused for the dialect.
- **`CLOSE WITH NO REWIND` of a line sequential file** runs as `CLOSE`; `no_rewind.rs` of cobaltite-semantics gives the remark `FIL002` (HRLHLHPDF807).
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
- **The name of a file is characters on Windows and bytes on UNIX** (`os_name` of cobaltite-runtime). A kanji of ISO-2022-JP with the byte X'2F' is one character on Windows, and none of those which its names cannot have (`<`, `>`, `:`, `"`, `/`, `\`, `|`, `?`, `*` and the values 0 to 31: Microsoft, "Naming Files, Paths, and Namespaces"), so the file is written (FILES-1025). UNIX would take the byte as the separator of folders: the point `UFI015`, refused at `OPEN` (PRT-015).
- **`RELATIVE KEY` is not read in sequential access**: only `READ` and `WRITE` set it (HRLHLHPDFC0E, HRLHLHPDFB02).
- **`INTO` and `FROM` are a `MOVE`** by the kinds of the record and the item (HRLHLHPDFB02, HRLHLHPDFB04, HRLHLHPDFC0E, HRLHLHPDFB05; X3.23-1985 VII-45), for Micro Focus and ISO. For GnuCOBOL `READ INTO` and `RETURN INTO` take the record of every file as characters (measured with cobc 3.2: `PIC 9(3)V9` with 12.3 is 123 in a number, and a `COMP-3` record 0). They become a number as those of any `MOVE` do (`characters_moved.rs` of cobaltite-runtime, `movedCharacters` in Java; FILES-770 to 778): cobc drops spaces and commas, takes one sign before the digits and one point, and gives 0 for other text, but some of its digits in an integer of `USAGE DISPLAY`, which is refused. Exceptions, which move as groups are moved:
  - `READ INTO` and `RETURN INTO` if the file has `RECORD VARYING` (HRLHLHPDFB04; X3.23-1985 VII-45, general rule 8b, for `READ`). Not for line sequential files, where the clause has no effect (HRLHLHPDF40I). `WRITE`, `REWRITE` and `RELEASE FROM` have no such exception. The rule `files.into-with-varying` decides: also a group move for IBM (Enterprise COBOL 6.5, READ and RETURN) and ISO, for GnuCOBOL as from a file without the clause (measured).
  - `READ INTO` and `WRITE FROM` with `NOIOCONV` (HRCDRHCDIR3U). The page does not name `RETURN`.
- **`INTO` of a file with one record description sends that description**: `READ` and `RETURN` with `INTO` give what the statement without it and a `MOVE` of the record give (Enterprise COBOL 6.5 Language Reference, pp. 313, 438 and 444, and 4.2, p. 423; HRLHLHPDFB02 (ED 2.1 en); X3.23-1985 VII-45, general rules 7a and 8b, and VI-105, rule 5). Two exceptions: GnuCOBOL sends characters (below), and what a shorter or a longer record gives is a choice of ours where the pages do not tell it. `got_record` of `ir/src/files.rs` asks in this order:
  1. A group move by one of the exceptions above: the record as characters, as many as were read. `VARYING` is the node `recordIsVaryingClause` of the clause, in `describe_file` and in `got_record`; a constant `VARYING-L` in `RECORD CONTAINS` is none.
  2. GnuCOBOL: the record as one alphanumeric item, also where it is a group (measured, `READ INTO` and `RETURN INTO`: a group with 0123 into `S9(6)V99` is 123.00). The sender has no item, so that `move_to` does not take it for a group.
  3. **Everything else is the written `MOVE`.** The sender is the item as a `MOVE` of the record has it, whole and with its own name, and goes through the same functions: `check_moved` and `move_to_all` of the lowering, and in Java `moves_of_into`, which does with each operation what `move_statement` does. So a directive (`SIGNDISCARD`, `HOST-NUMMOVE`, `DE-EDIT`, `TRUNC"ACU"`, `RM`), a class of items (DBCS, `BINARY-LONG`, national-edited) and `RETURN-CODE` count for `INTO` as for `MOVE`, with the same words. The test `into_moves.rs` holds the two against each other for each kind of record, receiver and directive (FILES-1168). Two things are the record's own:
     - Characters and groups are cut to the length read (`File::length_read`: IBM, Micro Focus with `HOSTFD`, and ISO:1985 where the records of the file have several lengths). A group stays a group for `move_to` (p. 418), so its move converts nothing, and `JUSTIFIED` counts (p. 203).
     - A value: a number of any usage, floating point, numeric-edited, a pointer, bits, and DBCS characters, of which `MOVE` asks a fixed length. Neither the length read nor a longer `RECORD CONTAINS` changes it. Only where the record is shorter than the item, and the receiver takes the bytes as they are, are the bytes read sent instead: the receiver is a group, or it is no number and the record is an unsigned integer of `USAGE DISPLAY` without `P`, or numeric-edited. That is a branch of its own on the length read; a record of full length never comes to it.
     - Characters and groups into a DBCS item have the same branch, as `MOVE` asks there how long the sender is: the whole record is moved as `MOVE` has it, a shorter one, also by `OCCURS DEPENDING ON`, as far as it was read. They never stop for their length (FILES-1169 to 1171).
  - **A record shorter than its one description.** The bytes behind it are undefined (6.5, pp. 439 and 442). That only the bytes read are sent is told for `RECORD VARYING` (p. 192), and taken for characters and groups of other files too (ours). No page tells the number of a part of a numeric item, so a value which is sent whole ends the run, whatever the receiver is:
    - IBM: `undefined::tracks` has no marks where the file has one description. `got_record` compares the length read with the size of the description before the move and ends with `Operation::Fail` and the text of `undefined::message`. Java writes `Cobol.shortRead` with the same text.
    - Micro Focus with `HOSTFD`: the marks tell it, `UFI041`. `run` and compiled programs ask them at the `Move`. Java leaves the sender out before a `READ` (`undefined_before` of `java/src/undefined.rs`), as nothing is read then. So `into` of `java/src/files.rs` writes `defined_places` for a sender which is an item, behind `Cobol.readTo`.
    - Where the rest of the area has a rule (spaces for Micro Focus without `HOSTFD`, kept for ISO:1985; both open) `INTO` gives what `READ` and `MOVE` give there.
    - The record is asked before the receiver: a subscript of the item which is undefined too is told second, in each way (FILES-1160, 1161).
    - After an unsuccessful `READ` none of this is reached.
  - **A record longer than its one description** is cut to it for IBM: "the record is truncated on the right to the maximum record definition size" (p. 439). The pages of Micro Focus and X3.23-1985 leave the size to the `RECORD` clause, so characters and groups keep the area there (ours). The bytes of a value (step 3) end at its description in each of these dialects, with and without `HOSTFD`: for Micro Focus and ISO:1985 this is ours too, so that a number does not depend on what follows it, and `INTO` gives what `READ` and `MOVE` give.
  - Where the record can be longer than what is sent, a `Move` before that one sets the length read to the size of the sender, as the count of a cut has it for its greatest value. Java takes the lesser one itself.
  - A `READ INTO` of a file which is not open keeps its status with `HOSTFD`: the move is no use of the record area of its own file (`hostfd_implicit`, FILES-1150), as that of `WRITE FROM`.
  - Java gives the characters of the record from what was read, as the record need not have a field (`sends_record`), and then moves them as any `MOVE` does (`moved_from_text`). Of the operations which end a run it takes only the one with the text of `undefined::message` for the short record.
  - `URR061` is asked for the whole record area, not for the item, as "the record areas associated with file-name-1 and identifier-1 must not be the same storage area" (p. 438).
  - **One table for `MOVE` and `INTO`**: `[move]` of the rule files, which `semantics/src/types.rs` asks (`can_move`). It walks `readStatement` and `returnStatement` with `INTO` too and gives `move_item` the record description and the item, with the same words and the same certainty, unless `INTO` is a group move or the dialect is GnuCOBOL. Of a dialect without a value of `files.into-with-varying` (RM/COBOL, Fujitsu, Hitachi), whose manuals were not read for `INTO`, nothing is told. What it reports stops `run`, `compile` and `java` before anything is executed, as for `MOVE`, and `check` tells it. Whether `INTO` is a group move is one function in the semantics, which `got_record` asks as well; the caller says whether the file has lines (check by `ORGANIZATION` and the directives, `is_line_sequential` of `no_rewind.rs`; the lowering by the organization it has found): `is_group_move` of `semantics/src/into.rs`. `check_move` of the lowering stays behind it for what the table of a dialect leaves open.
  - `WRITE`, `REWRITE` and `RELEASE FROM` are the `MOVE` to the record already (p. 313).
  - lint and graph know `INTO` as a read of the record and a write of the item, not the kinds: nothing changes for them.
- **`REWRITE` to another length** within `RECORD VARYING` is done for indexed and relative files: HRLHLHPDFB05 asks for the same length only for sequential ones, and X3.23-1985 IX, `REWRITE` general rule 12, for a length within the clause. HRLHLPDF613U908 has 45 "(all files)" for it.
- **Records of several lengths in an indexed file** have a header for the file and for each record, the same bytes from `run`, compiled programs and Java. A file without that header whose records all have the longest length, as older versions of the Java runtime wrote them, gives 39, and a warning names [the page](../docs/using/java-files.md) with the remedy. In a relative file each slot has the length of its record (fhfile of Server Express 2.0, 14.3.4).
- **`VALUE OF FILE-ID`** names the file by `Program::named_by_file_id`, one rule for the lowering, the data flow and the graph. For Micro Focus it overrides a name in `ASSIGN` (HRLHLHPDF40S) and gives `DISK` alone its name (HRLHLHPDF209); the name is mapped as an external file name. For RM/COBOL the name in `ASSIGN` takes precedence (p. 107 of the Language Reference 12), and for GnuCOBOL too (cobc 3.2). With `PRINTER` alone it is refused: the first page overrides only a name, and the second makes it the printer. Where it overrides another name in `ASSIGN`, `Program::check_file_ids` gives the warning `check.files.file-id`, which `run`, `compile` and `java` give too (COBCH1658); the quotes of a literal and the case of a word make no other name. An undeclared name in the clause is an item of `PIC X(256)` for RM/COBOL (p. 107) and with `DIALECT"RM"` (GUID-DE0AF376), and refused otherwise (HRLHLHPDF40S).
- **`FDCLEAR`** (HRCDRHCDIR35) clears the record area after a `WRITE` whose status is not 2x or 34 (`leaves_record_area`, `Condition::AreaKept`): with an invalid key, or beyond the boundaries of a sequential file, "the contents of the record area are unaffected" (HRLHLHPDFC0E). For 48, 44, 30 and 9/nnn no page says so: that it clears then, "at each write operation", is our reading. No program gets 34 with a Micro Focus dialect, as a full disk is 9/007; the rule is tested in `cobaltite-runtime`.
- **The record area starts with the byte of `DEFAULTBYTE`** for Micro Focus, spaces by default, and has it again after `CANCEL` (HRLHLHCPRO01U052), that of a sort file too; that of an `EXTERNAL` file has it once in the run (`cyadir` of Object COBOL 4.1: "of the Data Division"). Object references in it are null (HRLHLHPDF40R). `cleared` and `first_of_external` in `crates/cobaltite-ir/src/lower.rs`; FILES-730 to 738.
- **`SAME RECORD AREA`**: what is read is in the records of all the files, whichever of them the program names (HRLHLHPDF20A).
- **The keys of an indexed file at `OPEN`**: with `KEYCHECK`, the default, all have to be named and match, else 39 (HRCDRHCDIR3Z, Enterprise Developer). The order of the alternate keys does not count. Older manuals differ: KEYCHECK of Object COBOL 4.1 to Server Express 2.0 (cyadir) only compares the number of keys, and `KEYCHECK=OFF` of the file handler in Server Express 2.0 (fhcnfg) still wants the keys which are named to match.
- **`SUPPRESS` of an alternate key of Micro Focus**: a record whose key has only the suppressed character gets no entry in the index of the key (fhmisc). `READ`, `START`, `READ NEXT` and the uniqueness of the key follow from that, as they only look at the index. How many records are suppressed is the number of records less that of the entries.
  - The value is one byte, as in the file handler (fhexfh). A literal of that character repeated over the whole key is the same value (system-reference-1-31, tfx1742953306603); any other is `UFI057`.
  - A key without `DUPLICATES` is `UFI058`, which no level accepts: the language reference wants the values of such a key to be in one record of the file only and has no exception for `SUPPRESS` (HRLHLHPDF209).
  - Both points are decided when the program is lowered.
  - A second suppressed record gives 00: 02 is for a write which "created a duplicate key value" (HRLHLPDF613U903), and the value is not stored. Another key of the record can still give 02.
  - With `NOKEYCHECK` the keys are those of the file, so a program whose key has no `SUPPRESS`, or which leaves the key out, suppresses the value too.
  - A file without the record of its keys, but with their orders, has a place for every record. A suppressed one with a place contradicts the key: 39.
  - Other dialects refuse the clause.
- **A run-time error can be recoverable in one book and fatal in another**: 021 is fatal in Server Express (emrunt) and in the English contents of Enterprise Developer 7.0, 8.0 and 12.0, and recoverable in the Japanese contents of 6.0 to 11.0. With a `FILE STATUS` either kind gives 9 and its number (4.2.2 of emrunt; 4.2.3 has the program end at a fatal one), so 9/021 is given in every version.
- **`OPEN OUTPUT` of a folder gives 9/021, and in a folder which is not there 9/009** (emrunt, fhscod), for every organization and version. `FileRules` decides it by the statuses of Micro Focus; the other dialects have 37 and 30.
- **A `USE` procedure for a mode** is for the files which are open in the mode or being opened in it, but not for one which another `USE` names (X3.23-1985 VII-51, general rules 4 and 5). The page of `USE` (HRLHLHPDFC0C) does not tell the files. The program with the statement comes first, then the `GLOBAL` ones of each program around it (X-34).
  - `Connection::starts_opening` sets the mode of the `OPEN` before the name of the file is looked up, as that can give a status already.
  - An `OPEN` of a file which is open in another mode can need the one for either mode. If one program has both, it asks for the point `UFI044`.
- **`SORT` and `MERGE` execute the `USE` procedures** for the files of `USING` and `GIVING` (HRLHLHPDFC04, HRLHLHPDFA01), in every dialect but GnuCOBOL (`sort_performs_use`; Enterprise COBOL 6.4 Language Reference p. 453, RM/COBOL 12 Language Reference pp. 346 and 410, X3.23-1985 XI-11 and XI-19). Only for Micro Focus do they go on after it. In compiled programs `Operation::SortDeclared` follows `SortUsing` and `SortGiving`: it performs the procedure and goes on with the files until none needs one. `ends_file` decides what follows: after a `WRITE` beyond the boundaries (24, 34, 9/007) the file is closed and the statement goes on, and so does a `SORT` after an `OPEN` or `CLOSE`; else it asks for the point `UFI043`. 16 in `SORT-RETURN` ends a `SORT` "on the next RETURN or RELEASE statement" (HRLHLHPDFC04), also on one which it does itself: after the first record of the next file of `USING`, or the first `RETURN` for the next file of `GIVING`, which is there and empty then. `stops_itself` marks the work file (`Work::is_stopped`), the file is closed, and `End::StopSort` with `implied` goes on after the statement (FILES-860 to 863). The page of `MERGE` has 16 for its output procedure only, so `GIVING` refuses it there (FILES-870).
- **`WRITE BEFORE ADVANCING n LINES` of a line sequential file** writes the line and n line ends on UNIX, and with 1 line on Windows (HRLHLHPDFC0E: format 1 is for these files too, and without the phrase it is as `BEFORE ADVANCING 1 LINE`). In COBOL 3.2 and before such a file must not have the phrase (file.1), so `Rules::mf_line_sequential_may_advance` refuses it there before the run.
- **A `WRITE` without `ADVANCING` beside one with it, in a record sequential file of Micro Focus which is no printer**, is the record area alone where the file is on disk and without doubt of fixed format, and as AFTER 1 elsewhere: see [below](#write-without-advancing-beside-write-with-it).
- **A file which may only be read** gives 37 at `OPEN I-O` and `EXTEND` for every organization (HRLHLPDF613U907). Relative and indexed files are written at `CLOSE`, so `OPEN` asks for the permission.
- **A folder which is not there** gives 9/009 where `OPEN` makes the file (HRERRHRERR0B).
- **A part record at the end of a file with records of one length** gives 9/018 (emrunt). The `READ` was not successful: `INTO` moves nothing, a `REWRITE` gives 43 and the next `READ` 46 (HRLHLPDF613U908). What the record area holds then no page tells; here it stays as it was (FILES-779, unsettled), and the guide says not to use it.
- **`OPEN INPUT REVERSED`** (HRLHLHPDFA07) is for record sequential files with records of one length, which the lowering checks. The file remembers how many bytes are before the record which was read last, and each `READ` goes to the record before it (FILES-900 to 909, 985).
- **`DELETE FILE`** (HRLHLHPDF80C) looks the name up as `OPEN` does. An open file gives 9/029 and stays; 35 for a file which is not there and 38 after `CLOSE WITH LOCK` are inferences from RT013 and RT210 (fhscod). What is kept beside the file goes with it (FILES-910 to 920).
- **`START WITH SIZE`** (HRLHLHPDFC05) compares so many bytes of the key, also over the parts of a split key (FILES-921 to 932). The limit is the whole key, also where `KEY` names its first part (FILES-1001 to 1004).
- **A split key** (HRLHLHPDF209) is `Key::place` and `Key::more`: its value is the parts one after the other, of a table all occurrences. Its name is known to `READ` and `START` only (FILES-933 to 944, 986, 988, 1014, 1018, 1019). `SUPPRESS` compares its literal with the whole key (FILES-998 to 1000). The record of the keys in the file has the parts ([indexed-file-format](indexed-file-format.md)).
- **`ASSIGN TO DISK` without a name** has the name of the `SELECT` in upper case, unless `VALUE OF FILE-ID` has one (HRLHLHPDF209; FILES-224, 225, 972), also after `EXTERNAL` or `DYNAMIC` (FILES-994 to 996). **`LINE ADVANCING FILE`** is the organization of `SEQUENTIAL"ADVANCING"` (FILES-219, 945 to 950, 970).
- **`NOT OPTIONAL`** keeps only `OPEN I-O` from making a file which is not there (HRLHLHPDF209): `makes` of the two kinds of files (FILES-011, 012, 016, 979, 992, 993).
- **`WRITE` of the relative record 0** gives 9/129 (emrunt), which is no invalid key (FILES-107). `READ`, `REWRITE`, `DELETE` and `START =` find no such record: `INVALID KEY`, 23, by the rule of each statement (FILES-976, 977, 982 to 984 and 1024). An extended status without a counterpart in RM/COBOL is `UFI061` with `FILETYPE"21"`, this one too (FILES-987, 989).
- **An equal key in sequential `OUTPUT` or `EXTEND`** is 21, as each has to be greater than those before it (HRFLRHEXFH1N, NOSEQCHECK; FILES-103, 978).
- **`OPEN I-O` of a line sequential file is allowed**: `REWRITE-LS` is on by default (HRCDRHCDIR5Q, HRLHLHPDFA07).

### WRITE without ADVANCING beside WRITE with it

Rows `FILES-1170` to `FILES-1236`, `FILES-422` and `FILES-424`. For Micro Focus; other dialects keep their rule (`run.files.write-without-advancing`).

**In a file on disk whose records are without doubt of fixed format, a WRITE without the phrase writes the whole record area and no control character.** HRLHLHPDFC0E (ED 2.1 en): only "when output is directed to a list device" it is as AFTER ADVANCING 1 LINE, and with fixed-length records "the entire record area is written to the file". system-reference-2-54 (COBOL for UNIX 5.0), Fixed Format Sequential Structure: "No additional control characters are written to the file unless you use WRITE BEFORE or WRITE AFTER ADVANCING statements", and each record has "the same length as the maximum length record".

All of these have to hold; else the record is written as with AFTER ADVANCING 1 LINE, in its own length, as before. What makes variable format is in file.1 of COBOL 3.2 and in HRCDRHCDIR5H (ED 2.3 u1 ja):

| Asked | Holds | Does not | When |
| --- | --- | --- | --- |
| organization | record sequential, without LINAGE and REPORT | printer files (`ASSIGN TO PRINTER`, `PRINTER-1`, `LINE ADVANCING FILE`, `SEQUENTIAL"ADVANCING"`), line sequential, LINAGE | description |
| `RECMODE` | `"F"`, the default | `"V"`, `"OSVS"`, `"RMCOBOL"` and the other values, which `DIALECT"ENTCOBOL"` and others set, also where the records have one length | description |
| clauses | none, `RECORDING MODE F`, `RECORD CONTAINS`; several lengths too | `RECORDING MODE V`, `RECORD VARYING` | description |
| `OCCURS DEPENDING ON` in a record | with `RECORDING MODE F` | without | description |
| `CHARSET` | `"ASCII"` | `"EBCDIC"`: with the phrase the file is in ASCII, without it in EBCDIC | description |
| what is open | a regular file, whichever way it is named: literal, item, `DYNAMIC`, `EXTERNAL`, `DISK`, `VALUE OF FILE-ID` | a device; every name below `/dev/`, also where the output is redirected to a file; a process (`>`, `<`, `\|`); `LPT1` and `LPT2`, the names of printers, which are files on UNIX: as the name in ASSIGN or as that of the file which is opened | `OPEN` |
| the other programs with an `EXTERNAL` file | the description of each holds too | one of them does not | before the run |

What no page tells, and is kept as it was:

- The bytes of the phrase: x"0A" for each line, x"0C" for PAGE, x"0D" for 0 lines. A record written with the phrase has its own length.
- The x"0A" at `CLOSE` where the last WRITE with the phrase had AFTER, or BEFORE 0 lines; a record without the phrase behind it changes nothing of that (`in_line`).

**Two places decide, each one part:**

- `ir::File::plain_write`, an `enum PlainRecord { NextLine, Alone, WholeArea }`, by the lines "description" above. It is set at the end of the description of the file in `ir/src/files.rs`, behind LINAGE, REPORT and the formats, and before any statement is lowered: the first ADVANCING makes the organization `Print` later (there, in `nested.rs`, and in the connectors of EXTERNAL files), and the format cannot be told any more. `Alone` is `same-line` of GnuCOBOL. For `same-line` of Micro Focus (`lines_of_micro_focus`) it is `WholeArea` if all four hold, else `NextLine`:
  1. the organization is `Fixed`;
  2. `record_lengths` is `RecordLengths::Fixed`, which is RECMODE"F"; RECORDING MODE F in the program does not stand in for it;
  3. one of the two: no record has OCCURS DEPENDING ON below it, in the middle or at the end (asked of the items, as `cut` is only for one at the end); or RECORDING MODE F is given (`says_fixed`), and then it may;
  4. the program is not `ebcdic`.

  The lengths of the records do not tell it: `RECORDING MODE V` with one record has one length too.
- `Connection::writes_area_alone()` for "what is open": `WholeArea`, and `OPEN` got a file for which all of these hold. False while the file is closed. The same in `CobolFile` of Java.
  - It is no device and no process of the run, and a regular one by its metadata.
  - Its path, made absolute and without `.` and `..`, does not begin with `/dev/`: `/dev/stdout` is a regular file by its metadata where the output is redirected.
  - Neither the name in ASSIGN, or in the item, nor the last part of the path which is opened is `LPT1` or `LPT2`, in letters of any case: a name can be mapped to another one (`dd_LPT1`).

`rules/MF-run.toml` gets `same-line`, with these pages in its comment. `Shape` gets `plain_write`, and `FileRules::writes_without_line` goes.

| Reader | What it does |
| --- | --- |
| `SequentialFile::write_record` | `Print` without a phrase: the record alone for `Alone` and where `writes_area_alone()`; else as now |
| `connection::record_bytes` | gets `whole`, true for a WRITE without the phrase where `writes_area_alone()`: then `Print` does not count as text, so a record shorter than the area gives the bytes of the area. WRITE of `interp/src/files.rs` and `cbl_write` of cobaltite-native pass it; REWRITE and SORT pass false |
| Java, `files.rs` | for a WRITE without the phrase in a `WholeArea` file the text is what a file of the kind `fixed` gets: `writes_whole_area`, `can_be_too_short` and `text.code` are asked so. The call is `writeWhole(whole, own)`: the area, and the record as now; or `writeWhole(record)` if the record is as long as the area and has no `OCCURS DEPENDING ON` |
| Java, `CobolFile.writeWhole` | writes `whole` where a regular file is open, else `write(own)`. Spaces stand only where `FIXED` pads today, behind a text which has the bytes of the area already |

**An EXTERNAL file which one program writes with the phrase and another without:**

- `externals::plain_write` stays: `Point` for Micro Focus where the program itself has no phrase. The point `UFI052` is asked only if not `writes_area_alone()`; `check_print` of the interpreter and `cbl_write_begin` ask in this order. So fixed format on disk is written, and variable format, devices and closed files are as before.
- One of the descriptions which does not hold is enough: `externals::agreed(programs, file)` gives the `plain_write` of the connector, `WholeArea` only if every program with the file has it. The interpreter asks it in `connector`, the compiled program in `emit.rs` for the shape of the group, Java in `check_external`. The order of the programs and which of them has the phrase do not matter.
- Java: `check_external` takes a pair where `agreed` is `WholeArea` and `only_writes` holds; the object is of the kind `print` in both. `writeWhole` has the decision on `UFI052` with it, as `writeBefore` has that on `UFI042`, for a device. `printed_elsewhere` tells the kind apart from the notice. A program which also reads the file is refused in Java before the run, and so is every other pair.

**Two SELECTs of one path** are two files: what each writes goes by its own statements. The one without any phrase is a plain file, before and now (`FILES-1223`, `FILES-1224`).

Published results agree, in words only, without the bytes and without the version. Both statements are by one author in one ticket (SourceForge, GnuCOBOL patches/52, R. Norman), so they count as one source:

- 2021-10-27: "records written using no BEFORE/AFTER look like RECORD SEQUENTIAL format but then the records written using BEFORE/AFTER look like LINE SEQUENTIAL format";
- 2021-10-28: "the data on disk ends up as part fixed size SEQUENTIAL records with no separator and part LINE SEQUENTIAL records with CR/LF".

The rule rests on the pages. The search is in [the search records](../docs/evidence/micro-focus.md#mf-write-without-advancing).

### What changes for a program with a plain record sequential file

| Program | Before | Now | What to do |
| --- | --- | --- | --- |
| Micro Focus, a file on disk of fixed format as above, a WRITE without the phrase beside one with it, also if that is never reached, as a heading with AFTER PAGE and lines without | each record on a new line, a new line at the beginning, records of their own length | records without the phrase follow one another, each as long as the record area | `AFTER 1` in each WRITE; `LINE ADVANCING FILE` or `PRINTER` in ASSIGN for a file which is printed |
| the same, EXTERNAL, two programs | the run stopped with `UFI052`, or with `unguaranteed` as above | written so, without a warning | the same; the setting of `UFI052` has no effect for it |
| everything else | | the same bytes, points and refusals | |

## Refusals

- What the lowering does not know is refused with its place in the source before the program starts. The rows with `no` in the table are such refusals.
- `WRITE` with `AFTER ADVANCING`, `PAGE` or 0 lines of a line sequential file asks for the point `UFI042`, and so does `BEFORE` with 2 or more lines on Windows (`is_untold_advance` of cobaltite-runtime): before the run, or at the statement where the number of lines is an item. Its accepted form keeps the end of the line after every record, as system-reference-2-54 of COBOL for UNIX 5.0 has it.
- A `USE` procedure which comes back after a `READ` or `WRITE` of `SORT`, or any error of `MERGE`, asks for `UFI043`, and an `OPEN` of an open file with a `USE` for both modes for `UFI044`, at the statement.
- What the pages of these statements leave open is asked for at the statement: a part record with `REVERSED` (`UFI066`), `DELETE FILE` of a file which is open elsewhere (`UFI069`), a file which another `SELECT` closed `WITH LOCK` (`UFI064`), a `SIZE` which does not fit (`UFI065`, a literal before the run), and `REWRITE` of another length (`UFI067`).
- 16 in `SORT-RETURN` at the end of a `SORT` or `MERGE`, with no `RELEASE` or `RETURN` left, asks for `UFI060` (`none_left`).
- `INTO` and `FROM` with an item which shares storage with the record are the point `URR061` for Micro Focus and IBM (HRLHLHPDFB02 to HRLHLHPDFB05, HRLHLHPDFC0E; FILES-520 to 547), asked before the file is touched. See [move-arithmetic](move-arithmetic.md).
- The message of a failed statement which ends the run has the name to which the file is assigned. Of an item it is the one which it has then, also where the file was never opened or the item has changed since (FILES-1030 to 1037): `path` of the interpreter and of compiled programs, `nameNow` in Java, which only a file without a `FILE STATUS`, or with `RM-FILE-ERRORS`, gets.
- `NOANS85` and `ANS85"SYNTAX"`, whose statuses the manuals tell for few conditions, are refused before the run.
- A line longer than the record, and a control character without x"00" before it, end the run at the statement, as not known.
- `REWRITE` of a line by a shorter one is the point `UFI009`: refused with the file as it was, or the rest of the line filled with spaces.
- Before an `OPEN` takes or changes anything: `UFI055` for a file which it does not make, in a folder which is not there.
- `INTO` with a record and an item which `MOVE` cannot have (Table 51 of Enterprise COBOL 6.5, pp. 417 and 418; HRLHLHPDFA02 (ED 2.1 en), rules 3a to 3c; X3.23-1985 VI-104, rule 3), before the run. R is the record, T the item, READ or RETURN the statement:
  - by the table, in `check` too: `R is alphabetic, so it cannot be moved to T, which is numeric: READ INTO moves the record as MOVE does`; the same with `alphanumeric-edited`, with `numeric` and `alphabetic`, and for IBM with `a number with decimals` or `floating point` and `alphanumeric`.
  - by the lowering, where the table of the dialect is open: `T cannot receive a number with decimals: READ INTO moves R as MOVE does`, `not supported: this MOVE to T, as only numbers are moved to and from floating point: READ INTO moves R as MOVE does`, `not supported: moving the alphanumeric-edited R to a number: READ INTO moves the record as MOVE does`.
  - Behind each stands the remedy: for a receiver which is a number `; a record with PICTURE X is moved as an integer`, for one which is not `; a record which is a group is moved as its characters`.
- IBM: `INTO` of a value whose record is shorter than its description: `R is used, but READ left it undefined, as the record of F was shorter` and the words of `undefined::message`, at the statement, before the item changes.

## Known limits

Not yet, though the manual describes it; each is a row marked `defect`:

- `OPEN` of an indexed file without the record of its keys gives 00 with another place, length or number of keys, and `READ` by such a key with `NOKEYCHECK` does not give 39.
- Java refuses the file-name mapping of COBOL 3.2, so also its `USE` procedures for a name with `$` and no variable.
- `ASSIGN TO DISK FILE`, `FILE`, `KEYBOARD` and `DISPLAY` without a name.
- Java refuses a `SORT` file whose `RECORD` clause has more characters than its records.
- IBM: `READ INTO` and `RETURN INTO` of a file with several record descriptions which are not all alphanumeric take the record as characters. The pages ask for a group move where the records are variable, and for the longest description where they are fixed (Enterprise COBOL 6.5 Language Reference, pp. 438 and 444). X3.23-1985 VII-45 does not allow `INTO` there.
- `READ` of a record shorter than the one description, then `MOVE` of the record: the bytes behind it are not told as undefined. `INTO` of IBM tells it.
- `RETURN INTO` of a value whose record is shorter than the one description of the `SD` computes from spaces: `SORT` fills each record to the length of the `SD` before it puts them in order (`lengthened` of `runtime/src/sorting.rs`, `CobolSort.add`), so the length of what was sorted is not there at `RETURN`.
- Java has no DBCS items, no numbers of `USAGE NATIONAL` and no `MOVE` to a national-edited item, so no `INTO` with them either (FILES-1048, 1154, 1157, 1169 to 1171).
- ISO:1985: `MOVE` and `INTO` of an alphabetic item to a number, and of a number to an alphabetic item, are only told by `check`, as uncertain, and run. X3.23-1985 VI-104 forbids them.
