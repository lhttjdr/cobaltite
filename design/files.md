# Files of one run

How sequential, line sequential, relative and indexed files work in one program run: `OPEN`, `CLOSE`, `READ`, `WRITE`, `REWRITE`, `DELETE`, `START`, their status, declaratives, record lengths and names. The cases are in [files.tsv](cases/files.tsv), for Micro Focus on UNIX.

Page IDs are those of Enterprise Developer 2.1 in English, unless an edition is named; in other editions the same ID can be another page. Directives (HRCDR...) are cited from Enterprise Developer 11.0 in Japanese, file names (emrunt, fhscod, fhfsta, fhorgs, fhfile, fhcnfg, fhmisc) from Server Express 2.0.

## Purpose and limits

- All dialects use the same code. What they do differently comes from the rule files (`files.*` of `MF-run.toml`, `IBM-run.toml`, `GC-run.toml` and others).
- A file of an `OBJECT` or `CLASS-OBJECT` paragraph has a connector for each object: [mf-classes.md](mf-classes.md#files-of-objects).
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
  - **`JUSTIFIED` counts for these group moves too.** A group move is one of characters to characters without conversion (Enterprise COBOL 6.5 Language Reference, p. 418; HRLHLHPDFA02 (ED 2.1 en); X3.23-1985 VI-105, rule 5), and such a move fills a `JUSTIFIED` item from the right and loses what is too much on the left (p. 203; X3.23-1985 IV-17). The bytes stay as they are, whatever the record is: only the side is that of the item.
    - `as_group` of `ir/src/files.rs` makes the kind `Text` of every place but one with `RightText`, which stays, as `raw` in `move_to` has it. It is asked for the receiver in `got_record` and for sender and receiver in `record_of`. A `JUSTIFIED` sender sends the same characters as before: a written `MOVE` of it has that kind too.
    - An item with reference modification is alphanumeric and not `JUSTIFIED`: left, as `MOVE` has it (FILES-1275). A national or DBCS `JUSTIFIED` item gets what the `MOVE` of a group gives it.
    - **With `RECORD VARYING` a shorter record sends what was read**, in every dialect: "The size of the current record is determined by rules specified for the RECORD clause", then the group move (HRLHLHPDFB04 (ED 2.1 en); X3.23-1985 VII-45; Enterprise COBOL 6.5 Language Reference, p. 438). So 2 of 4 characters stand at the right end of the item, with no space behind them (FILES-1276 to 1278). The same where the clause allows more than the record has: 4 characters of 6 (FILES-262).
    - `describe_files` makes `length_read` for this too: for `RestOfArea::Spaces` (Micro Focus without `HOSTFD`) where `INTO` is a group move by the clause (`varying_clause` and `files.into-with-varying`, no file of lines) and `smallest` is less than the size of the area. The rest of the area is spaces as before; only `INTO` asks the length, and only a `JUSTIFIED` item shows it, as every other item is filled with spaces at the end. Its readers (`interp/src/files.rs`, `native/src/lib.rs` with `emit.rs`, `java/src/files.rs`, `java/src/unknown.rs`, `gets` of `shared.rs`) do with it what they do for ISO:1985, whose `Kept` has it by the same condition on the lengths. `rest_in_doubt` is asked apart, so no mark of `UFI041` comes with it.
    - **Without `RECORD VARYING`** Micro Focus without `HOSTFD` sends the area, whose rest is spaces, as `READ` and `MOVE` do: 2 of 4 characters are `    12  `, with `NOIOCONV` too (FILES-1330). The page of the directive says that the move is one of groups and not how long the record is, so this is ours. IBM and `HOSTFD` have the length there (FILES-1279). Files of lines are the same, with and without the clause (FILES-1331).
    - `RETURN INTO` of a shorter record sends the characters of the current record for IBM, ISO:1985 and Micro Focus: `length_read` is made at `RETURN` where `has_rest` and the file is not W2-like (and not GnuCOBOL), so FILES-1332 shows `      12` and FILES-1579 `  0025`; GnuCOBOL keeps the whole area, as cobc 3.2 gives `    12  ` (measured). W2-like files keep today's result until slice 2, which adds the length only for W2-like IBM variable-length records. See [RETURN from an SD with records of several lengths](#return-from-an-sd-with-records-of-several-lengths).
    - Java takes the text of `sends_record`, whose `full` is what was read and no space more, and `Cobol.right`.
    - Nothing else asks the side: compiled programs and Java follow the kind in the IR; `check`, lint and graph know no side. A record with `JUSTIFIED` has a field in Java (`find_passing_records`).
- **`INTO` of a file with one record description sends that description**: `READ` and `RETURN` with `INTO` give what the statement without it and a `MOVE` of the record give (Enterprise COBOL 6.5 Language Reference, pp. 313, 438 and 444, and 4.2, p. 423; HRLHLHPDFB02 (ED 2.1 en); X3.23-1985 VII-45, general rules 7a and 8b, and VI-105, rule 5). Two exceptions: GnuCOBOL sends characters (below), and what a shorter or a longer record gives is a choice of ours where the pages do not tell it. `got_record` of `ir/src/files.rs` asks in this order:
  1. A group move by one of the exceptions above: the record as characters, as many as were read. `VARYING` is the node `recordIsVaryingClause` of the clause, in `describe_file` and in `got_record`; a constant `VARYING-L` in `RECORD CONTAINS` is none.
  2. GnuCOBOL: the record as one alphanumeric item, also where it is a group (measured, `READ INTO` and `RETURN INTO`: a group with 0123 into `S9(6)V99` is 123.00). The sender has no item, so that `move_to` does not take it for a group.
  3. **Everything else is the written `MOVE`.** The sender is the item as a `MOVE` of the record has it, whole and with its own name, and goes through the same functions: `check_moved` and `move_to_all` of the lowering, and in Java `moves_of_into`, which does with each operation what `move_statement` does. So a directive (`SIGNDISCARD`, `HOST-NUMMOVE`, `DE-EDIT`, `TRUNC"ACU"`, `RM`), a class of items (DBCS, `BINARY-LONG`, national-edited) and `RETURN-CODE` count for `INTO` as for `MOVE`, with the same words. The test `into_moves.rs` holds the two against each other for each kind of record, receiver and directive (FILES-1168). Two things are the record's own:
     - Characters and groups are cut to the length read (`File::length_read`: IBM; Micro Focus with `HOSTFD`, and without it where `INTO` is a group move by `RECORD VARYING`; ISO:1985; for the last two where the records of the file have several lengths). A group stays a group for `move_to` (p. 418), so its move converts nothing, and `JUSTIFIED` counts (p. 203).
     - A value: a number of any usage, floating point, numeric-edited, a pointer, bits, and DBCS characters, of which `MOVE` asks a fixed length. Neither the length read nor a longer `RECORD CONTAINS` changes it. Only where the record is shorter than the item, and the receiver takes the bytes as they are, are the bytes read sent instead: the receiver is a group, or it is no number and the record is an unsigned integer of `USAGE DISPLAY` without `P`, or numeric-edited. That is a branch of its own on the length read; a record of full length never comes to it.
     - Characters and groups into a DBCS item have the same branch, as `MOVE` asks there how long the sender is: the whole record is moved as `MOVE` has it, a shorter one, also by `OCCURS DEPENDING ON`, as far as it was read. They never stop for their length (FILES-1169 to 1171).
  - **A record shorter than its one description.** The bytes behind it are undefined (6.5, pp. 439 and 442). That only the bytes read are sent is told for `RECORD VARYING` (p. 192), and taken for characters and groups of other files too (ours). No page tells the number of a part of a numeric item, so a value which is sent whole ends the run, whatever the receiver is:
    - IBM: `undefined::tracks` has no marks where the file has one description. `got_record` compares the length read with the size of the description before the move and ends with `Operation::Fail` and the text of `undefined::message`. Java writes `Cobol.shortRead` with the same text.
    - Micro Focus with `HOSTFD`: the marks tell it, `UFI041`. `run` and compiled programs ask them at the `Move`. Java leaves the sender out before a `READ` (`undefined_before` of `java/src/undefined.rs`), as nothing is read then. So `into` of `java/src/files.rs` writes `defined_places` for a sender which is an item, behind `Cobol.readTo`.
    - Where the rest of the area has a rule (spaces for Micro Focus without `HOSTFD`, kept for ISO:1985; both open) `INTO` gives what `READ` and `MOVE` give there. This is of files without `RECORD VARYING`; with it `INTO` sends what was read, above.
    - The record is asked before the receiver: a subscript of the item which is undefined too is told second, in each way (FILES-1160, 1161).
    - After an unsuccessful `READ` none of this is reached.
  - **A record longer than its one description** is cut to it for IBM: "the record is truncated on the right to the maximum record definition size" (p. 439). The pages of Micro Focus and X3.23-1985 leave the size to the `RECORD` clause, so characters and groups keep the area there (ours). The bytes of a value (step 3) end at its description in each of these dialects, with and without `HOSTFD`: for Micro Focus and ISO:1985 this is ours too, so that a number does not depend on what follows it, and `INTO` gives what `READ` and `MOVE` give.
  - Where the record can be longer than what is sent, a `Move` before that one sets the length read to the size of the sender, as the count of a cut has it for its greatest value. Java takes the lesser one itself.
  - A `READ INTO` of a file which is not open keeps its status with `HOSTFD`: the move is no use of the record area of its own file (`hostfd_implicit`, FILES-1150), as that of `WRITE FROM`.
  - Java gives the characters of the record from what was read, as the record need not have a field (`sends_record`), and then moves them as any `MOVE` does (`moved_from_text`). Of the operations which end a run it takes only the one with the text of `undefined::message` for the short record.
  - `URR061` is asked for the whole record area, not for the item, as "the record areas associated with file-name-1 and identifier-1 must not be the same storage area" (p. 438).
  - **One table for `MOVE` and `INTO`**: `[move]` of the rule files, which `semantics/src/types.rs` asks (`can_move`). It walks `readStatement` and `returnStatement` with `INTO` too and gives `move_item` the record description and the item, with the same words and the same certainty, unless `INTO` is a group move or the dialect is GnuCOBOL. Of a dialect without a value of `files.into-with-varying` (RM/COBOL, Fujitsu, Hitachi), whose manuals were not read for `INTO`, nothing is told. What it reports stops `run`, `compile` and `java` before anything is executed, as for `MOVE`, and `check` tells it. Whether `INTO` is a group move is one function in the semantics, which `got_record` asks as well; the caller says whether the file has lines (check by `ORGANIZATION` and the directives, `is_line_sequential` of `no_rewind.rs`; the lowering by the organization it has found): `is_group_move` of `semantics/src/into.rs`. `check_move` of the lowering stays behind it for what the table of a dialect leaves open.
  - `WRITE`, `REWRITE` and `RELEASE FROM` are the written `MOVE` to the record: the next decision.
  - lint and graph know `INTO` as a read of the record and a write of the item, not the kinds: nothing changes for them.
- **`FROM` is the written `MOVE` of its operand to the record**, for `WRITE`, `REWRITE` and `RELEASE`: "equivalent to ... MOVE identifier-1 TO record-name" and the statement without `FROM` (HRLHLHPDFC0E, HRLHLHPDFB05, HRLHLHPDFB03 (ED 2.1 en); Enterprise COBOL 6.5 Language Reference, pp. 313, 443, 445 and 487; X3.23-1985 VII-48, VII-53, VIII-31, VIII-37, IX-34, IX-41, XI-13; GnuCOBOL measured with cobc 3.2). No step of it is a copy:
  1. `record_of` of `ir/src/files.rs` finds the record as before. With `FROM` it calls what `move_statement` does behind `CONVERSION` and `CORRESPONDING`, taken out as a function of its own, `move_one(from, to, s)`: the operand of `FROM`, one receiver, the identifier in `recordName`, and the statement. That asks, in this order, for bits (`moves_bits`), the value (`sent_value`: `DBCS` literals, functions, `CURRENT-DATE`), an object reference, an address (`move_address`), an index of Micro Focus, the number of a function, a `b""` literal, `HOST-NUMMOVE` (`check_moved`), and then moves (`move_to_all`, with `TRUNC"ACU"`). The loop over the operands for an index goes over `from` and `to`, not over the nodes of the statement: those of `WRITE` have `ADVANCING` too.
     - The receiver is `target`, whose length is that of a receiver (`Length::Received`): a record with `OCCURS DEPENDING ON` gets all of what is sent (FILES-1286).
     - The words are those of `MOVE`. `written` finds the operand of `FROM` as it finds that of `MOVE` behind `sending`: a constant of level 78 is told as it is written (FILES-1282).
     - `Operation::Write`, `Rewrite` and `Release` follow in the block in which the `MOVE` ends. A branch which stops the run stands before them, so nothing is written (FILES-1244).
  2. **`NOIOCONV`**: `WRITE FROM` an item stays a group move, and neither the table nor `HOST-NUMMOVE` is asked (HRCDRHCDIR3U names `READ INTO` and `WRITE FROM`). `record_of` asks `sent_value` itself then. An item goes the way of the group move; an object reference is refused with the words of `MOVE`; what is no item goes through `move_one`. Whether it is a group move is one function of the semantics, `is_group_from` in `semantics/src/into.rs`, which the check of types asks too: only an item, not a literal, a constant of level 78 or a function. `is_group_from` looks at the syntax; the check of types asks besides whether the name is that of an item (FILES-1251, 1266).
  3. **The number of a function** after `FROM` is refused with its reason, but for GnuCOBOL, which takes it (measured with cobc 3.2): "it must reference an alphanumeric function" (HRLHLHPDFC0E, HRLHLHPDFB05, HRLHLHPDFB03 (ED 2.1 en); X3.23a-1989, VII-48, VII-52, VIII-37, IX-33, IX-41, XI-13), "an alphanumeric function", "a national function" (Enterprise COBOL 6.5 Language Reference, pp. 443, 445 and 487). It is the arm `Value::Expression` of `move_one`, which gets told that it moves for `FROM`. `FUNCTION LENGTH` is a literal in ISO:1985 and GnuCOBOL and no expression; it runs there as before, though the standard excludes it, as its result is certain. `LENGTH OF` is a special register and no function: it runs (FILES-1260, 1261, 1285, 1287, 1288).
  4. **The table of `MOVE`**, for `check` and before `run`, `compile` and `java`: the walk of `semantics/src/types.rs` takes `writeStatement`, `rewriteStatement` and `releaseStatement` with a `recordName` and `FROM` to the same code as `moveStatement`, with the operand of `FROM` as sender or literal and the record as the one receiver, for the dialects which have a value of `files.into-with-varying` (IBM, ISO:1985, Micro Focus, GnuCOBOL). RM/COBOL, Fujitsu and Hitachi, which only `check` reads, are not asked: nothing is told there, as of `INTO`. What is uncertain in the table stays so (ISO:1985: alphabetic and number, FILES-1265). A literal which does not fit is told as for `MOVE` (`DAT006`, FILES-1268). The operand is found by its place behind the word `FROM` (`from_phrase` in `semantics/src/into.rs`, which `overlaps.rs` and `written` ask too), as `ADVANCING` has an identifier as well.
  5. **Shared storage with `TRUNC"ACU"`.** The number goes through a temporary (`cut_numbers`), so the pair of sender and record would not be asked for `URR061`. See [move-arithmetic](move-arithmetic.md), "MOVE"; the cure there is for `MOVE`, `INTO` and `FROM` alike (FILES-1262, 1267). A group is not sent through it: its bytes go to the record as they are, as today (FILES-1340).
  6. **A file which is not open.** The `MOVE` comes first. So a number which `HOST-NUMMOVE` does not take stops the run before the file is asked, and a good one gives 48 (FILES-1264). The moves and the branch are no use of the record area with `HOSTFD`: `operation_files` leaves out every `Move` at the position of the statement (FILES-1263).
  7. **Java** writes `FROM` in `write` of `java/src/files.rs`, operation by operation:
     - `Move`: the guard of `HOST-NUMMOVE` as a line of its own, then as now: the field gets the value, or, for a record without a field (`find_passing_records`), the text is kept for the call. The guard stands before the text is taken, in both.
     - `Fail`: nothing, if its text is that of the guard; it is written with the move. Any other is not supported, as now.
     - `Compute`, of a function of GnuCOBOL: `operation`, as for `MOVE`.
     - The packed number of `TRUNC"ACU"` is a local variable, declared before the `Move` or `Compute` which fills it; the next `Move` reads it. [move-arithmetic](move-arithmetic.md), "MOVE", step 5, has it for `MOVE`, `INTO` and `FROM`.
     - `host_num_move_guard` (`java/src/texts.rs`) gives the guard only if the operations of the statement have a `Fail` with the same text. The item of a group move is a number, but the IR asks nothing for it (`NOIOCONV`): without this Java would stop where `run` goes on, for `READ INTO` too (FILES-1266).
  - lint and graph read `FROM` as a use of the item and a write of the record, not the kinds: nothing changes.
- **The words behind a refusal of `FROM`** tell what it is and what can be done, as those of `INTO`: the reason, then `: WRITE FROM moves it as MOVE does` with `REWRITE` or `RELEASE` for the other statements, then the remedy of this case (`as_from` in `semantics/src/into.rs`). The guard and `URR061` keep the words of `MOVE` alone.

  | What is moved | to | Remedy in the message |
  | --- | --- | --- |
  | an alphabetic or alphanumeric-edited item | a number, an edited number | `; an item with PICTURE X is moved as an integer` |
  | an integer, an edited number, a numeric literal, `ZERO` | `PIC A` | `; a record with PICTURE X takes it` |
  | an item with decimals | characters | `; a record which is a group takes its bytes` |
  | a literal with decimals, an index, a pointer, an object reference | anything which cannot take it | none |
  | the number of a function | the record | `FUNCTION LENGTH(S) is a number, and after FROM only a function which gives characters can stand (<page>): move it to a numeric item, and write from that` |

- **A literal after `FROM`** is Micro Focus and GnuCOBOL. The formats of IBM (pp. 442, 445, 486 and 487) and of X3.23-1985 (VII-48, VII-53, VIII-31, VIII-37, IX-34, IX-41, XI-13) have identifier-1 alone. The grammar marks it for `RELEASE`; `WRITE` and `REWRITE` get the same mark for IBM and ISO before 2002. A mark refuses nothing without `--strict`: the program runs, as `MOVE` tells what a literal gives (FILES-1281).
- **`SORT` and `MERGE` fill a shorter record with spaces where the records of the `SD` have one length**, when it is released, and `GIVING` does the same for a file whose records have one length: "is space filled on the right ... when that record is released" (X3.23-1985 XI-17, rule 1, XI-20, rule 13, and `MERGE`, rule 2; HRLHLHPDFC04, HRLHLHPDFA01 (ED 2.1 en)). So `RETURN`, and `RETURN INTO`, have a whole record, and nothing in it is undefined: a binary number of `56` and two spaces is X"35362020" (FILES-1113, 1290 to 1295).
  - The pages of Enterprise COBOL say that the input may be shorter (6.5 Language Reference, p. 466) and not what fills it. For IBM it is **ours by the standard**, which Enterprise COBOL supports (p. 805). The page of IBM on ILE COBOL has blanks: "Sort records will be padded with blanks" (Programmer's Guide 7.5, "Sorting variable length records"). [The search](../docs/evidence/README.md#ibm-sort-and-merge-of-a-file-whose-records-are-shorter-than-the-one-record-of-the-sd).
  - `RETURN` says "If any data items lie beyond the length of the current record, their contents are undefined" (Enterprise COBOL 6.5 Language Reference, p. 444; X3.23-1985 XI-14) of records of several lengths: see [RETURN from an SD with records of several lengths](#return-from-an-sd-with-records-of-several-lengths).
  - One length: `smallest == size` of the `SD`, in `lengthened` of `runtime/src/sorting.rs` and in `CobolSort.add`; the description decides it and not the file of `USING`. Compiled programs use the first.
  - The guide tells it beside `INTO`, with what to do ([read-into](../docs/using/read-into.md#return-into-of-a-short-record-after-sort-or-merge)); `file_cases.rs::return_into_of_a_short_record_as_the_guide_tells_hrlhlhpdfc04_hrlhlhpdfa01` runs its programs, and `justified_items_as_the_guide_tells_hrlhlhpdfa02_hrlhlhpdfb04_hrcdrhcdir3u` runs those of RETURN INTO with several lengths.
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
- **A part record at the end of such a file for ISO:1985 and GnuCOBOL is read**: 04 for ISO:1985 ("successfully executed but the length of the record being processed does not conform to the fixed file attributes", X3.23-1985 VII-3), 00 for GnuCOBOL (measured: [probes](probes/short-last-record/cobc-3.2.txt)). The run goes on, `NOT AT END` is executed, no `USE` procedure is, and the next `READ` is at the end. `REWRITE` of it gives 44, as its length is not that of the record. Rows `FILES-1510` to `FILES-1528`.
  - **The area has what was read, then what was there before**, byte by byte whatever the fields are, x"00" if nothing was there. That is measured for GnuCOBOL. X3.23-1985 VII-47, rule 13, calls the part behind the last character "undefined"; ISO:1985 has the rule `files.rest-of-area = "kept"` of GnuCOBOL here, which is a choice of ours, and no program should use it. `RETURN` of an `SD` with several record lengths is another rule: `files.return-rest-of-area` marks them for ISO:1985 (X3.23-1985 XI-14) as for IBM, while `READ` stays `kept` ([below](#return-from-an-sd-with-records-of-several-lengths)).
  - `run` and compiled programs read into the area itself, so nothing has to be done. IBM fills with spaces (04), and Micro Focus is above.
  - **Java** has to be told what was there, as a record is not always one piece of storage. Which `READ` needs it is one question, `can_leave_rest(file)` of `java/src/files.rs`, false for a file of `SORT`: `keeps_rest(f) && !has_whole_area(f)`, as for records of several lengths, or a file which is written with `CobolFile.fixed` (`Organization::Fixed`, not printed elsewhere, no keys) and `rules.keeps_rest_of_area()`. There are two ways, and a file has exactly one:
    1. *The program has a field for the record* (`file_records[file]` is there): each `READ` is written with `over(…)` of `area_text(file)` before it, which `inArea` of `CobolFile.java` uses. A record in an area gives `area.text()`; a record of text fields alone is a class, which `area_text` gives its method `text()` by `read_as_text`; an elementary one is `Cobol.pad(r, size)`, and one which is a number is its bytes, as `text()` of a group has them. So the rest is what the fields have now, whoever changed them: a `MOVE`, a contained program with a `GLOBAL` file, another program with an `EXTERNAL` one.
    2. *It has none*, as only `READ INTO`, `WRITE FROM` and `REWRITE FROM` name the record, or nothing does: the file is written with `.keepsRecord()`. `CobolFile` then has the area itself, `lastArea`, x"00" in its whole length at first. In `inArea`, if no `over` came and the file keeps its record, the rest is that of `lastArea`, and `lastArea` becomes what was read with that rest. `write(String)` and `rewrite(String)` put their record there first, with spaces up to `size`, before they look at the state of the file: the `MOVE` of `FROM` is done also if the statement fails with 48, 49 or 44 (FILES-1517). `SORT` changes `lastArea` in neither way: what it reads has `over("")`, and `write(long, String)`, which writes a record of it, puts `lastArea` aside meanwhile (FILES-1524).
  - **Where one record of such a file has a field, no other goes past the program.** A record which only `FROM` and `INTO` name is "passing" (`find_passing_records`): its text goes to the file and no field gets it. If another record of the file has a field, as a number or a `JUSTIFIED` item has it, that field would keep the old area after `REWRITE A FROM X`, and `over(…)` would give it. So `find_fields` (`java/src/data.rs`), when `find_passing_records` is done and before it looks at the places one by one: for each file with `can_leave_rest`, if some place of the program or of those in it has a record of the file which is not in `passing`, all records of the file leave `passing`. `FROM` then sets the record and writes it, as where the program names it otherwise. If all pass, they stay so, and the file keeps the record (FILES-1528).
  - **`SAME RECORD AREA` where no record of the files has a field** is the one case in which another file changes the area. There the first record of the file gets one: the loop of `find_fields` (`java/src/data.rs`) which does this for an `EXTERNAL` file that is read does it too for `shares_record` and `can_leave_rest`, if no record of the files which share the area is used. Its base is `Some(record.address)`. `find_areas` makes one `Cobol.Area` for all of them, as it does today when one is named, and `find_files` gives it to each file. An `EXTERNAL` file always has a field by the same loop.
  - The Java of programs of IBM and Micro Focus has neither `over` nor `keepsRecord` for such a file: `readRecord` returns before `inArea` for Micro Focus, and IBM fills with spaces.
  - No program which is translated today is refused: `text_method` walks the same `parts_of` as `set_method`, which each such `READ` needs already, and a number, a pointer or a table has a form in both.
  - `OPEN INPUT REVERSED` is refused in both dialects before the run, so `UFI066` does not meet this.
- **`OPEN INPUT REVERSED`** (HRLHLHPDFA07) is for record sequential files with records of one length, which the lowering checks. The file remembers how many bytes are before the record which was read last, and each `READ` goes to the record before it (FILES-900 to 909, 985).
- **`DELETE FILE`** (HRLHLHPDF80C) looks the name up as `OPEN` does. An open file gives 9/029 and stays; 35 for a file which is not there and 38 after `CLOSE WITH LOCK` are inferences from RT013 and RT210 (fhscod). What is kept beside the file goes with it (FILES-910 to 920).
- **`START WITH SIZE`** (HRLHLHPDFC05) compares so many bytes of the key, also over the parts of a split key (FILES-921 to 932). The limit is the whole key, also where `KEY` names its first part (FILES-1001 to 1004).
- **A split key** (HRLHLHPDF209) is `Key::place` and `Key::more`: its value is the parts one after the other, of a table all occurrences. Its name is known to `READ` and `START` only (FILES-933 to 944, 986, 988, 1014, 1018, 1019). `SUPPRESS` compares its literal with the whole key (FILES-998 to 1000). The record of the keys in the file has the parts ([indexed-file-format](indexed-file-format.md)).
- **`ASSIGN TO DISK` without a name** has the name of the `SELECT` in upper case, unless `VALUE OF FILE-ID` has one (HRLHLHPDF209; FILES-224, 225, 972), also after `EXTERNAL` or `DYNAMIC` (FILES-994 to 996). **`LINE ADVANCING FILE`** is the organization of `SEQUENTIAL"ADVANCING"` (FILES-219, 945 to 950, 970).
- **`NOT OPTIONAL`** keeps only `OPEN I-O` from making a file which is not there (HRLHLHPDF209): `makes` of the two kinds of files (FILES-011, 012, 016, 979, 992, 993).
- **`WRITE` of the relative record 0** gives 9/129 (emrunt), which is no invalid key (FILES-107). `READ`, `REWRITE`, `DELETE` and `START =` find no such record: `INVALID KEY`, 23, by the rule of each statement (FILES-976, 977, 982 to 984 and 1024). An extended status without a counterpart in RM/COBOL is `UFI061` with `FILETYPE"21"`, this one too (FILES-987, 989).
- **An equal key in sequential `OUTPUT` or `EXTEND`** is 21, as each has to be greater than those before it (HRFLRHEXFH1N, NOSEQCHECK; FILES-103, 978).
- **`REWRITE` of an indexed file of GnuCOBOL gives 22, not 21, where the record would double a key**, in two states (measured: [probes](probes/rewrite-taken-key/cobc-3.2.txt)). Rows `FILES-1500` to `FILES-1508`.
  - The question is that of `WRITE`: does a record have the prime key of this one, or does another record have the value of one of its alternate keys without `DUPLICATES`? One function in each implementation answers it for the three places: `would_double(open, key, record)` in `keyed.rs` (`records.contains_key(key) || conflict(open, key, record)`, asked by `write_to` and twice by `rewrite_in`), and `wouldDouble(first, record)` in `KeyedFile.java` (`records.containsKey(first) || isTaken(first, record)`, asked by `write` and twice by `replace`). `key` is always the prime key which is in the record now, not that of the record which was read.
  - **There is no record with this key** (`ACCESS RANDOM` and `DYNAMIC`): 22 or 21. In `replace` this is the branch `result.equals("23") && isGnuCobol && !isRelative`; `lastRead` is null then and stays so, and the next `READ NEXT` goes on where it would have (FILES-1500, 1501).
  - **`ACCESS SEQUENTIAL` and the prime key is not that of the record which was read**: 22 or 21, behind the length (44) and the lock of the record (51), which are asked before it as now. In `rewrite_in` the question stands where `OUT_OF_ORDER` is returned for `k.value(record) != key`, with `self.knows_position()` before it; in `replace` at `!isRelative && !first.equals(own)`, with `isGnuCobol` before it (FILES-1502, 1503).
  - Nothing is changed in the file by a `REWRITE` which gives 21 or 22, and both are an invalid key. The key is unchanged and only an alternate key is taken: 22 as before, by `conflict` alone.
  - Only where `has_gnucobol_statuses` is set and the file has keys. The other dialects keep 23 for a record which is not there and 21 for the changed key, whatever the alternate keys are (FILES-1506; HRLHLPDF613U906 (ED 2.1 en)). `DELETE` asks nothing of alternate keys: 23 (FILES-1507). A relative file has no such keys.
  - Compiled programs use the files of the runtime, so nothing is written for them. `check`, `lint` and the graph read no status of `REWRITE`.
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

- The bytes of the phrase: x"0A" for each line, x"0C" for PAGE, x"0D" for 0 lines.
- The x"0A" at `CLOSE` where the last WRITE with the phrase had AFTER, or BEFORE 0 lines; a record without the phrase behind it changes nothing of that (`in_line`).

**A record written with the phrase keeps its own length for now, by our choice; not yet the record area.** HRLHLHPDFC0E tells that "the entire record area is written to the file" for fixed-length records and does not leave the phrase out. Where such a record is shorter than the area, the file has records of two lengths (FILES-1186).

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
- Java: `check_external` takes a pair where `agreed` is `WholeArea` and `only_writes` holds; the object is of the kind `print` in both. `writeWhole` has the decision on `UFI052` with it, as `writeBefore` has that on `UFI042`, for a device. `printed_elsewhere` tells the kind apart from the notice. Where the program without the phrase describes fixed format and another one variable format, `agreed` is not `WholeArea`: Java refuses before the run by default, and with `UFI052` `unguaranteed` translates the pair and writes as AFTER 1 (FILES-1225 to 1228, 1237, 1238). Java refuses before the run, at both levels, where the program without the phrase describes variable format, does more than write the file, such as reading it, or has it `GLOBAL`.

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

### The remark FIL003: a WRITE without ADVANCING beside one with it

Rows `FILES-1360` to `FILES-1387`. **`check` (remark, exit code as without it) and `lint` (warning, exit code 1) name each WRITE without the phrase in a Micro Focus file which gets the record area alone by the section above, where another WRITE of the file has the phrase.** `run`, compiled programs, Java and the graph say nothing of it. The pages are those of the section above; none calls the mix wrong, so it is never an error.

**Parts**

| Place | What |
| --- | --- |
| `cobaltite-semantics/src/plain_write.rs`, new | `Program::has_fixed_format(&File)`, `Program::writes_area_alone(&File)` (both `pub`), and `remark(&mut Model)` (`pub(crate)`) |
| `cobaltite-semantics/src/lib.rs` | `mod plain_write;`; `remarks::PLAIN_WRITE = "lint.file.plain-write"`, also in `remarks::ALL`; `plain_write::remark(&mut model);` behind `no_rewind::remark` |
| `cobaltite-ir/src/files.rs`, `plain_record` | gets `file: &sem::File` for `says_fixed` and `records`; the lines from `is_fixed` on become `organization == Organization::Fixed && !is_keyed && self.program.has_fixed_format(file)`. `has_variable_table` goes. The two questions before it (`writes_without_line`, `lines_of_micro_focus`) stay, as they tell `Alone` of GnuCOBOL apart. ir has no second copy of the conditions of the format |
| `cobaltite-rules/src/device_names.rs`, new | the tests of names which the runtime has now, moved: `is_detected` with `DETECTED`, `is_printer_on_unix`, `is_below_dev`, and `starts_process` (`is_pipe` of `pipes.rs`). `files.rs` and `pipes.rs` of cobaltite-runtime call them. `is_below_dev` looks at the text of the path only (`.`, `..` and doubled `/` taken away), so it is the same on Windows; the runtime makes the path absolute before it asks, as now. So a relative name is never below `/dev` here. Their unit tests move too |
| `cobaltite-lint/src/lib.rs`, `RULES` | behind FIL002: code `FIL003`, source `MF`, `Severity::Warning`, no options, what: `WRITE without ADVANCING in a record sequential file which other WRITEs write with it: the record area alone, without a new line`, basis: `HRLHLHPDFC0E of Enterprise Developer 2.1; system-reference-2-54 of COBOL for UNIX 5.0` |

**`has_fixed_format(file)`**: all of

1. `settings.rules.run.record_lengths` is `RecordLengths::Fixed` (RECMODE"F");
2. no record of `file.records` has ANY LENGTH, itself or below it; and RECORDING MODE F or FIXED is in the description, or no record of `file.records` has `occurs.variable`, itself or below it at any depth;
3. `settings.rules.storage.ebcdic` is not `Some(true)`.

**`writes_area_alone(file)`**: what the description tells, equal to `ir::File::plain_write == WholeArea`. All of

1. `run.writes_without_line` and `run.lines_of_micro_focus` are `Some(true)`;
2. not DIALECT"RM" (`mf_is_dialect_of_rm`): `run` refuses every such program, so no file of one has changed;
3. it is no sort file and has a SELECT; ORGANIZATION is not INDEXED, RELATIVE or XML; `no_rewind::is_line_sequential` is false. That function is asked as it is, by FIL002 too;
4. `Program::device` of its ASSIGN is none of
   - `Printer` and `LineAdvancing`;
   - `Console` (KEYBOARD, DISPLAY) where `mf_console_devices_disagree()`: by `UFI029` the file is line sequential where that is accepted, else refused. The level of the point is not asked, here and in the next point: `lint` takes no `--unspecified`, and has a level only from `[unspecified]` of a project;
5. not `sequential_advancing` with an ORGANIZATION which says neither RECORD nor BINARY, or with none. BINARY SEQUENTIAL with it is `UFI054`: record sequential where accepted, so it is told, whatever the level is;
6. the description has no `linageClause` or `reportClause`, no `recordingMode` V or VARIABLE, none of S but in COBOL 3.2 and before, no `codeSetClause` with an alphabet of other characters than ASCII, and no `recordClause` with a `recordIsVaryingClause`. RECORD CONTAINS n TO m stays fixed;
7. `has_fixed_format(file)`.

**The name** is asked by the remark only, as it is no part of the description. ASSIGN with KEYBOARD or DISPLAY and no name is the console (HRLHLHPDF209), PRINTER? without a name is no file which a page tells of, and one of an XML stream (`xmlStream`, HRLHLHXMLS01) is storage: silent. `Program::name_of_file(file)` gives it by the rule of the lowering, `VALUE OF FILE-ID` before ASSIGN:

- `Unknown` (an item, DYNAMIC): told, and the text says "if the file is on disk". So is a name which `dd_` maps at run time.
- `Literal` by `calls::characters_in`, without NULs and spaces at its end; what that does not know is told. `Word` as it is.
- Silent if one holds: `is_detected`, with or without a colon at the end, in letters of any case and on each platform (a device, or refused at OPEN); `is_below_dev`; the last part of the path `is_printer_on_unix`; `starts_process`.
- `starts_process` does not count where `file_name_mapping()` is `ObjectCobol`, `Cobol32` or `Level10`: there `">rep"` is a file of that name (2.3.6.1 of fhname, Object COBOL 4.1), which `run` writes.

**`remark`**

1. End at once if no program has the settings of point 1.
2. Walk each program, not into units in it (`is_unit`), and take each `writeStatement`. Unlike `no_rewind::closes`, go on into the statement: a WRITE stands in `END-OF-PAGE` of another one too. The file is that of the record: `calls::resolved(p)`, with `texts::target_in` for the `recordName`, gives a `Definition::Item`; `record_of` and `Item::file` of the program of the target give the file, so GLOBAL files, `R OF F` and the file of a method are right. A name which is not resolved has its own error and is left out.
3. The statement has the phrase if `assigned::parts(statement)` has the word BEFORE or AFTER. Only its own words are there: not an item `R-AFTER`, nor `TEST AFTER` in a statement of `END-OF-PAGE`. POSITIONING, TAB and FORMFEED are phrases as well; `run` refuses the program for them, and what is told stays right.
4. The files which are the same: the file itself; if its description has an `externalClause`, all files of the model with one whose SELECT has the same name, by `run.external_files_have_case`.
5. A statement without the phrase is told if a WRITE of one of these files has it, and `writes_area_alone` and the name hold for all of them, each by the settings of the program which describes it. It does not matter whether a WRITE is reached, nor in which order they stand.
6. The issue is `Certainty::Remark` at the `writeStatement`, so at the word WRITE, in the program of the statement, in the order of the source.

**Words**, `R` as it is written and `F` the name of the file in capitals:

```text
WRITE of R without ADVANCING, while other WRITEs of the file F have it: if the file is on disk, the record area is written alone, without a new line (HRLHLHPDFC0E, system-reference-2-54); to keep the lines apart, write the phrase in every WRITE of the file, all with AFTER or all with BEFORE, as AFTER ADVANCING 1 LINE; for a file which is printed, LINE ADVANCING FILE before the name in ASSIGN gives other bytes (docs/using/files.md)
```

- The part from `; for a file which is printed` to `other bytes` stands only where the source takes it. All three have to hold:
  - `assigned_to` of the ASSIGN clause is `Named` with a node which is no `diskClause`, `External`, `Dynamic` or `Qualified`: a literal, a word or an item, also after EXTERNAL or DYNAMIC. So it is not said for `DiskFrom` (DISK FROM an item), nor for a clause without a name;
  - `device` is `None`: no DISK, FILE, KEYBOARD or DISPLAY before the name. This alone is not enough, as it is `None` for DISK FROM too, where LINE ADVANCING FILE is not understood before, behind or in place of DISK;
  - the file is not EXTERNAL: every program with it would have to change.
- "all with AFTER or all with BEFORE": AFTER 1 beside BEFORE 1 joins two lines, `<LF>AA  BB  <LF><LF>CC  <LF>`.
- Nothing is said of older versions: a run with an EXTERNAL file of two programs stopped there with `UFI052`.

**Forms which only `run` refuses.** `check` takes them, so the remark has an answer for each. The question is what kind of file the page makes of it, not whether `run` executes it.

| Form | Answer | Why |
| --- | --- | --- |
| KEYBOARD, DISPLAY without a name | silent | the console (HRLHLHPDF209, `FILES-1381`) |
| PRINTER? without a name | silent | `run` refuses it, and no page tells what file it is: without DIALECT"RM" such words "will not be treated as printers" (sjz1742952238557, `FILES-1381`) |
| RECORDING MODE U | told | "documentary only" (HRLHLHPDF40J, `FILES-1382`) |
| RECORDING MODE S | told in COBOL 3.2 and before, else silent | `The "U" and "S" options are documentary only` (language-reference-37 of COBOL for UNIX 5.0). The release notes of Object COBOL 4.1 (`dun`) change the rule to "U" alone, and no later page says what S is |
| CODE-SET with EBCDIC or literals | silent | the records are translated (HRLHLHPDF406), as with EBCDIC data (`FILES-1383`) |
| A record with ANY LENGTH | silent, with RECORDING MODE F too | the clause is for items of the Linkage Section (HRLHLHPDF403), and no page tells the length of such a record (`FILES-1387`) |
| A record with USAGE BIT or NATIONAL | told | its length is fixed; the usage does not change the format of the file (`FILES-1386`) |
| The directives FILETYPE"4" and "6", DG, NOANS85, RECMODE"variable" | told | FILETYPE is for indexed files, and for others only with CALLFH (HRCDRHCDIR37); DG and NOANS85 change switches, locks and file statuses, not the format; RECMODE has no such value (HRCDRHCDIR5H), which has its own message (`FILES-1386`) |
| ORGANIZATION IS XML, ADDRESS OF | silent | an XML stream (`FILES-1384`) |
| The clauses, words of ASSIGN and phrases of WRITE of `FILES-1385`, TAB and FORMFEED | told | they do not make it another kind of file, or the program is wrong for another reason, which has its own message |

**Decisions**

- The condition stands in semantics, as cobaltite-lint does not know ir. The kind of file is worked out in ir over the whole description and here by a shorter list; the test of FILES-1380 holds them equal. Lowering in `check` and `lint` was ruled out: twice the time, and silent where lowering refuses.
- A simpler rule, every file with both kinds of WRITE, was ruled out: it would report printers and LINAGE, which are the usual reports.

**Known limits**

- `check` and `lint` look at one source at a time, so for an EXTERNAL file with programs in several source files
  - WRITEs with and without the phrase in different sources are not told;
  - WRITEs of both kinds in one source are told also where a program of another source describes the file with variable format. The bytes are then as with AFTER ADVANCING 1 LINE, by `externals::agreed`: a false alarm.
- The mapping of names and `device_name_detection=FALSE` are known at run time only: a file on disk can be silent (a file named `NUL`), and a device can be told (`dd_REP=LPT1`).
- With `CALLFH` the handler of the program writes the file, and decides by `FILETYPE` what the records look like, `11` for a printer of the mainframe (HRCDRHCDIR37). `run` refuses it; the remark is told as without it.
- The desktop application shows the text in English in each language, as that of FIL002.

**Who is affected**: no program runs otherwise. `cobaltite lint` ends with 1 where this is the only warning of a source; `--rule FIL003=off`, `[lint]` or a comment turns it off. `check` prints a line more for each such WRITE.

**Tests**

| Test | Rows |
| --- | --- |
| `who_is_told_hrlhlhpdfc0e` in a new file `plain_write.rs` of the tests of cobaltite-cli, with `plain_write_cases.txt`: `check` and `lint` of each program, the lines with FIL003 compared with those of the case, none in the others. The exit code is asserted with them: 0 for `check`, 1 for `lint` where a line is told; an exit code 2 fails the test, as a program which was not looked at tells nothing. Versions of Micro Focus get the rules `extends = ['MF']` by `--rules`. A case with a level (UFI029, UFI054) runs in a project, `--project .` with `[source] dialect`, `format`, `rules` and `[unspecified] rules = { UFI054 = "unguaranteed" }`, once so and once with `refuse`: the same lines at both | 1360 to 1377, 1381 to 1387 |
| `the_remedies_of_the_message_hrlhlhpdfc0e_hrlhlhpdf209`, there: the text whole, with and without its last part; each remedy as it says it with `run`, compiled and in Java, the bytes compared, and `check` and `lint` tell nothing then | 1378 |
| `check_and_lint_tell_it_in_text_and_json_hrlhlhpdfc0e`, there: kind, severity, `id`, `name`, `group`, `source`, position, exit codes; `allow-next`, `allow-file`, `--rule FIL003=off`; a WRITE in a copybook. | FML-148 |
| `only_check_and_lint_tell_it_hrlhlhpdfc0e`, there: the program which is told goes through `run`, `compile` and the compiled program, `java` and the translated program: the standard output and error of each of the five has no `FIL003` and no `without ADVANCING`, the exit code is 0, and the file has the same bytes; `run` refuses TAB and FORMFEED, and the forms above | 1377, 1379, 1381 to 1387 |
| `semantics_and_ir_agree_on_plain_write_hrlhlhpdfc0e`, and `semantics_and_ir_agree_on_the_cases_of_files_hrlhlhpdfc0e` for `file_cases.txt`, in a new file `mf_plain_write.rs` of the tests of cobaltite-interp | 1380 |
| `apps/cobaltite-cli/tests/file_cases.rs::a_report_with_both_kinds_of_write_as_the_guide_tells_hrlhlhpdfc0e`, extended: `check` of the program of the guide gives the two lines which the page shows, and none for its two remedies | 1378 |
| `the_docs_have_the_rules`, `codes_and_sources`, unchanged; the unit tests of `device_names.rs`, with `/dev/./fd/1` and `CON:` | |

`semantics_and_ir_agree_on_plain_write_hrlhlhpdfc0e` parses, analyses and lowers in the process, as `lowered_in` of `mf_assign_printer.rs` does. For each file of each program, paired by the names of program and file, it compares `writes_area_alone` with `plain_write == WholeArea`; sort files are left out, as no WRITE can name one.

- Its own table has a program for each line of the two lists above and each ORGANIZATION beside SEQUENTIAL"LINE", RM, RM"ANSI" and SEQUENTIAL"ADVANCING", with the expected value, so that two equal mistakes are found. It has a file in a method of a class, of fixed and of variable format, too: the program is the method. The programs are those of rows 1360 to 1370, with every WRITE with the phrase left out where the kind of file does not take it; UFI029 and UFI054 are at `unguaranteed`. Each has to lower.
- Then the programs of `file_cases.txt` with the dialect MF and without `--- args`. One whose status is 0 and whose run is `yes` has to lower; the others are left out if ir refuses them.
- It prints and asserts how many files were compared, and how many of them are `WholeArea`: at least one of each kind in the table, and at least the number of the MF rows FILES-1170 to 1203 in the second part.

### A record which OCCURS DEPENDING ON makes shorter

**In a file whose records have one length, `WRITE` and `REWRITE` give all of the record area to the file, whatever length the record has now.** "When the file contains fixed-length records, the entire record area is written to the file" (HRLHLHPDFC0E, ED 2.1 en). For IBM, `RECORD CONTAINS integer-3` is "the number of bytes contained in each record" (Enterprise COBOL 6.4 Language Reference, p. 187); that the bytes behind are those of the area is ours there. Rows `FILES-1300` to `FILES-1323`.

- `run` and compiled programs ask it with the length of now: `connection::record_bytes`.
- Java asks when it translates, in `writes_whole_area` (`files.rs`): the record is shorter than the area, or an `OCCURS DEPENDING ON` can make it so (`record.size < f.smallest || record.cut.is_some()`). Besides: no length by `RECORD VARYING ... DEPENDING ON`, `f.smallest == f.record.size`, and neither a line sequential file nor one of the organization `Print`.
- `f.smallest == f.record.size` leaves out the files with records of several lengths: with IBM and ISO 1985 `RECORD CONTAINS 1 TO 8` makes them (FILES-1323), while for Micro Focus it is a file of one length (HRCDRHCDIR5H (VC 11.0 ja), HRLHLHPDF40J (ED 2.1 en); FILES-1322).
- **The number of occurrences is looked at all the same**, as `run` finds the record before it takes the area. In other records the look stands in the text which goes, `substring(0, Cobol.occurrences(...))`, which the area does not have. So in the branch with `writes_whole_area` a record with a `cut` gets `check_counts(record.name, cut)` (`texts.rs`), which writes one statement for each count that can be wrong, before `area_text`. It stands behind the `MOVE` of `FROM`, which can change the count, and before the file is asked anything: a count which is not valid ends the run also where the file is not open (FILES-1314 to 1318), and nothing is written.
- With a record as long as the area the bytes are the same. `area_text` has all occurrences, whether the record is a class or a `Cobol.Area`, and whichever record of the file is named first (FILES-1320).
- It is for each organization, for `FROM` (the `MOVE` comes first), and for `EXTERNAL`, as `write` is the only caller. `RELEASE` is not asked, and stays.
- Where some `WRITE` of the file has `ADVANCING`, `writeWhole` has the area already (above); the other text, for a device, stays the record of now, as such a file has the organization `Print`.

Who is affected: translated programs of Micro Focus, IBM and ISO 1985 which write a record that ends with a table with `OCCURS DEPENDING ON` into a file of fixed length: `RECORD CONTAINS n`, `RECORDING MODE F`, for Micro Focus also no clause at all or a range `RECORD CONTAINS n TO m` (FILES-1322); for IBM and ISO 1985 a range makes records of several lengths, which are not affected (FILES-1323). Not files of variable format or line sequential ones, not printer files (organization `Print`: `LINAGE`, `REPORT` or `WRITE … ADVANCING`, FILES-1324), not GnuCOBOL, `run` or compiled programs. But a Micro Focus file which is `Print` only by `ADVANCING`, on disk and of fixed format, gets the record area at a WRITE without the phrase (FILES-1212). The guide says with it:

- What stands behind a short record is what the area had, often the end of an earlier record: `SECRET12`, then `AA`, gives `AACRET12` (FILES-1319 a). Who passes such a file on passes that on too.
- Who wants spaces moves them to the record before each record is filled, with the largest number of occurrences: N to its maximum, `MOVE SPACES`, N, then the fields (FILES-1319 b, c). Before a `REWRITE` the record which was read is gone by that, so what is needed of it is kept in another item first (FILES-1319 d, e).
- Files which are there keep their spaces. One which is extended or rewritten has both kinds (FILES-1319 f), and a comparison with an old file shows differences. It matters only to who reads the bytes behind the number of occurrences.

A record which is shorter than the shortest one of a file with records of several lengths is another case: it is not written, with status 44.

### What `FROM` as a `MOVE` and `JUSTIFIED` of a group move change

Rows `FILES-1243` to `FILES-1296`, `FILES-1330` to `FILES-1344`, `FILES-262`, `FILES-326`, `FILES-329` and `FILES-332`. `FROM` stands for `WRITE`, `REWRITE` and `RELEASE`, in the three ways, if nothing else is said. The remedies were run as they are told.

| Who is affected | Before | Now | What to do |
| --- | --- | --- | --- |
| Micro Focus with `HOST-NUMMOVE`: `FROM` a number of `USAGE DISPLAY` whose characters are no number | The characters were written, or error 163 where the record is a number; status 48 where the file is not open | The run stops before anything is written: `moving S with HOST-NUMMOVE, as its characters are not a valid number` | Correct the characters first, test with `IS NUMERIC`, or write from the group around the item |
| IBM, Micro Focus, GnuCOBOL: `FROM` an alphabetic item to a record which is a number | Digits ran, else the run stopped | Refused before the run | `PICTURE X` for the item |
| The same dialects: `FROM` an integer, an edited number, a numeric literal or `ZERO` to a record `PIC A`. ISO:1985: the literals | The characters were written | Refused before the run | `PICTURE X` for the record |
| IBM, Micro Focus: `FROM` an index data item or an index-name, or to a record of `USAGE INDEX` | Its value was written | Refused before the run | `SET` an integer item to the index, and write from that |
| Micro Focus: `FROM` an object reference | Its address was written; Java wrote a class which does not compile | Refused before the run | None: an object has no characters for a file |
| Micro Focus with `TRUNC"ACU"`: `FROM` a number, or digits, larger than the picture of a `COMP-5` record | All of it: 1234567 in `S9(5)` | The digits of the picture: 34567 | `COMP-5` with a picture which has room |
| The same directive: `MOVE` of a group to a `COMP-5` item, also by `INTO` and `CORRESPONDING` | The run stopped with error 163, as the bytes went through a packed number | The bytes of the group, as without the directive | |
| The same directive in Java: `MOVE` and `INTO` to a `COMP-5` item, and `FROM` a number with more digits than the bytes of the record surely hold | Refused before the run | Runs, as with `run` | |
| The same directive: `MOVE` and `INTO` of an item which shares storage with the `COMP-5` item | Ran | The point `URR061`, as without the directive | An item of its own between the two, or the level of `URR061` |
| IBM and ISO:1985 with `--strict`: `WRITE` and `REWRITE FROM` a literal, also `SPACES` or `ZERO` | Ran | Refused by `--strict` | `MOVE` the literal to the record, then the statement without `FROM` |
| IBM, ISO:1985, Micro Focus: `INTO` a `JUSTIFIED` item of a file with `RECORD VARYING`; Micro Focus with `NOIOCONV`: `READ INTO` one, `WRITE FROM` to a `JUSTIFIED` record | From the left: `1234    `; of `PIC XX` the first two characters; of a shorter record `12      ` | From the right: `    1234`; the last two; of a shorter record with `RECORD VARYING` `      12` (by `RETURN INTO` too: FILES-1332, FILES-1579); without the clause, with `NOIOCONV`, `    12  ` (FILES-1330); GnuCOBOL keeps the whole area on `RETURN`, `    12  ` (measured with cobc 3.2) | An item without `JUSTIFIED` for the left side |
| Micro Focus with `DBCS(3)`: `FROM G"..."` and `N"..."`; a `USAGE BIT` item with `run`; GnuCOBOL: a numeric function | Refused | Runs | |
| All: a refusal of before | Its words | The words of `MOVE`, and what to do | |

The guide has a page on `FROM`, [write-from](../docs/using/write-from.md), beside the one on `READ INTO`: a program for the first three lines and one for `TRUNC"ACU"`, each with its message and its remedy (FILES-1283). `JUSTIFIED` stands in the page on `READ INTO`. The page of other results links both. `from_moves.rs` crosses each kind of sender, record and directive (FILES-1243), and has the 238 pairs of FILES-1341.

`MOVE`, `INTO` and `FROM` with a guard: `HOST-NUMMOVE` in the page on the effects of options names `WRITE`, `REWRITE` and `RELEASE FROM` too.

### The numbers of the RECORD clause

Rows `FILES-1400` to `FILES-1459`, `FILES-1490` and `FILES-1491`. In every dialect, for `FD` and `SD`. Each row is a program of `file_cases.txt`, or several with a letter, and runs in the three ways. `FILES-1440` has a test with the switch for debugging, which only `run` takes; `FILES-1441` one with `check`; `FILES-1451` to `FILES-1455`, `FILES-1458`, `FILES-1459`, `FILES-1490` and `FILES-1491` run the program of the guide. The old files of `FILES-1444` to `FILES-1458` are given as bytes, as this version no longer writes them.

**A constant in the RECORD clause counts as the integer which is its value.** "Its effect is as if the literal in the VALUE clause of its data description had been written instead. A constant-name with an integer value can also be used wherever a format requires an integer" (HRLHLHCLANU014F005, ED 2.1 en). GnuCOBOL does the same (cobc 3.2). IBM and ISO 1985 have no constants; a program which has one all the same gets its value there too, as in `PICTURE` and `OCCURS`.

**One function reads the clause:** `record_numbers(clause, file)` in `ir/src/files.rs`, which gives `RecordNumbers { from: Option<usize>, to: Option<usize> }` or the refusal.

| Clause | `from` | `to` |
| --- | --- | --- |
| `CONTAINS n` | - | n |
| `CONTAINS a TO b`, `VARYING a TO b`, `VARYING FROM a TO b` | a | b |
| `VARYING FROM a`, `VARYING a` | a | - |
| `VARYING TO b` | - | b |
| `VARYING`, `VARYING CHARACTERS` | - | - |

1. Take the children of `recordContainsClause` or `recordIsVaryingClause` in their order. The token `TO` tells that the next node `integer` is `to`; every other `integer` is `from`. Tokens without text stand between `TO` and the number, so "the token before the number" is not asked. What is behind `DEPENDING` has no node `integer`.
2. `CONTAINS` with one number: it is `to`.
3. The value of a node `integer` is `integer_in_clause(node, what, before)` in `ir/src/operands.rs`, which knows nothing of this clause: `what` is how a refusal names it, `before` what a constant has to be described in front of. So another clause which wants an integer can ask it:
   - its text is digits, with or without `+`: that number;
   - it has an `integerConstant`: `resolved` gives the target. Of a constant of this program or one around it (`around`), the value is asked with `integer_value`, below. A constant without a value (`Constant::unknown`) has the refusal of its own point; `has_value` in `operands.rs` tells it, for `named` too;
   - everything else is refused, see the words below. A name which is not defined, has two definitions or is described later is told by semantics, which ends the run before the lowering; the function returns `N is not defined` for it, and nobody sees a second message.
4. `integer_value(settings, text) -> Option<u64>` is one function of cobaltite-semantics: digits with or without `+`, or `H"nn"`. `Builder::number` (`build.rs`) calls it for `OCCURS` and `PICTURE`. No second rule for the text of a value is written in ir. The settings are those of the program which describes the constant.
   - `H"nn"` counts where the dialect has it (`z_and_h_literals`, not ACU), and in the value of a constant with GnuCOBOL (`Rules::has_hexadecimal_constants`): cobc 3.2 takes `78 KK VALUE H"04"` in `RECORD CONTAINS` and in `OCCURS`. Without that a program would stop which runs right today. `OCCURS KK` with it, refused today with GnuCOBOL, runs then.

**Who asks it**

| Place | What it takes |
| --- | --- |
| `describe_file`, the record area and the format | both numbers; the only place which tells the refusal, so it is told once |
| `longest_by_clause`, for storage (`lower.rs`, 3 places), `USE FOR DEBUGGING` (`debugging.rs`), the width of a report line (`reports.rs`) | `to`, or 0. A clause which is refused gives 0 |
| `describe_files`, the record of a report file without records (`numbers_of_clause`) | `to`, else `from`, else 1 |
| the lengths which `VLR` of IBM checks (`bounds` in `describe_file`) | both, for `VARYING` |

At `READ`, `DEBUG-CONTENTS` has as many characters of the area as were read (`length_read`), and spaces behind them (`FILES-1440`).

**What `describe_file` does with them**

| Clause | Refused unless | Area | Format |
| --- | --- | --- | --- |
| `CONTAINS n` | n is 0, or n >= the longest record; never for GnuCOBOL. With `HOSTCONTZERO` 0 has its own refusal, for a constant too (`FILES-1442`) | the longer of n and the longest record | as before for one number |
| `CONTAINS a TO b` | a <= the shortest and b = the longest record; GnuCOBOL: a < b, as cobc has it (`FILES-1434`) | the longer of b and the longest record | as before for a range |
| `VARYING a TO b` | a <= the shortest and b >= the longest record; GnuCOBOL: a < b | the same | variable |
| `VARYING a` | a <= the shortest record; never for GnuCOBOL | the longest record | variable, from a on |
| **`VARYING TO b`** | b >= the longest record; never for GnuCOBOL | the longer of b and the longest record | variable, from the shortest record on |
| `VARYING` | - | the longest record | variable |

Only `VARYING TO b` is new. Its one number was taken as `a`. "Record descriptions for the file must not describe records which contain fewer character positions than specified by integer-2, nor records which contain a greater number of character positions than that specified by integer-3", and without integer-2 the shortest record counts (HRLHLHPDF40I, ED 2.1 en; Enterprise COBOL 6.5 Language Reference, pp. 187 and 191). It goes in together with the constant: with the constant alone, `VARYING TO KK`, which runs today as its number is not seen, would stop.

The same holds for a report. With `VARYING FROM 2` the line was compared with 2, the least length, and refused as too long. Only `to` is the most.

**Words of the refusals**, before anything runs, at the number, `F` being the file:

| What stands there | Text |
| --- | --- |
| `LENGTH OF`, `BYTE-LENGTH OF` | `the RECORD clause of F needs an integer or a constant-name with an integer for its value (HRLHLHNOTN, HRLHLHCLANU014F005), and LENGTH OF W is neither: write the number, or the name of a constant of level 78 with this for its VALUE, described behind the item and before this entry` |
| a name which is no constant | `..., and N is no constant: write the number, or the name of a constant of level 78 which is described before this entry` |
| a constant whose value is no integer from 0 on | `..., and the constant KK has the value "4": give it an integer, as VALUE 4 at level 78 or NAME(4) in the directive CONSTANT` |
| `-4` | `..., and -4 is none: write the number of characters` |
| more digits than a number of 64 bits has | `there is too much data`, as for every other record which is too long |

- Only Micro Focus has pages which name constants (`Rules::pages_name_constants_for_integers`). In the other dialects the text is `the RECORD clause of F needs an integer, and ...: write the number`.
- "Integer must be a numeric literal which is an integer, and must be neither signed nor zero unless explicitly allowed" (HRLHLHNOTN, ED 2.1 en). LENGTH OF "can be used wherever a numeric data item can be used" (HRLHLHCLANU020, ED 2.1 en), and the clause takes no data item for a length. cobc 3.2 reports each of these too: "unsigned integer value expected" for `"4"`, `4.0`, `x"04"` and `-4`, a syntax error for LENGTH OF and an item.
- 0 is taken as before, as a literal and as a constant. So is `+4`, though the page has integers without a sign: it means nothing else, and it runs today.
- `$SET CONSTANT LK(4)` is a number and `LK"4"` characters (HRCDRHCDIR24, ED 11.0 ja), so the second is refused.

**Decisions**

- Resolved by name and node, not by the text of the clause: `VARYING-L` or `TO-L` as the name of a constant is no word of the clause.
- `LENGTH OF` is not computed here, though its value is known: no page allows it, and a constant with it for its value does the same.
- Lowering alone refuses these. `check --json --for run,compile,java` tells what lowering tells; `check` without `--for` stays silent, as for the other lengths of this clause.

**Who is affected.** The guide has to tell it in the same change, with the programs of the rows.

**Files which are there.** The question is asked for each way in which the new program meets a file of an older version, not only for reading:

| Old file | `INPUT` | `I-O` | `EXTEND` | `SORT USING` |
| --- | --- | --- | --- | --- |
| Micro Focus, IBM, ISO 1985, sequential, `CONTAINS KK`: headers before, none now | 00, wrong records (`1457`) | 00, wrong records, `REWRITE` writes over the headers (`1444`) | 00, bare records behind those with headers: the file is spoilt (`1445`) | wrong records (`1446`) |
| The same, indexed: Micro Focus | 39 (`1456`) | 39 (`1450`) | - | - |
| The same, indexed: IBM, ISO 1985 | 00, wrong records (`1456`) | 00, `WRITE` spoils the file (`1450`) | - | - |
| Micro Focus, sequential, `VARYING ... TO KK` with KK above the longest record: the header had that record, and has KK now | right (`1449`) | right (`1449`) | 39 (`1449`) | as `INPUT` |
| The same, indexed | the run stops (`1450`) | the run stops (`1450`) | - | - |
| GnuCOBOL, one length of record, `CONTAINS KK` or `VARYING ... TO n` above it, n a constant, or a number behind `TO` alone: no lengths before, lengths now | 39 (`1448`) | 39 (`1448`) | 39 (`1448`) | as `INPUT` |
| Relative files; IBM and ISO 1985 with `VARYING`; GnuCOBOL with records of several lengths | right (`1431`, `1448`) | right | right | right |

**Only a file which an earlier Cobaltite wrote is "old" here.** One of the product, of another program or of Cobaltite with a number in the clause is right, and the new version is the first which reads it rightly. The guide says so before all else, and tells the two apart by their first bytes. Then it says that the old ones are converted before the first run of the new version, and that every program which uses them is compiled and translated again with it.

**RENEW, the program of the guide**, is run on the only data of a user. So nothing which is not complete ends with 0, and nothing is written before all of `old.dat` was read. Its properties, each with its reason:

- It writes `new.dat`, not the name which the programs use. The user gives the name when the program has said `is complete`. So no program meets a part of a file.
- **Before it writes, it looks at each byte and then at each record** (`FILES-1454`, `1459`, `1490`, `1491`).
  - The bytes: IBM and ISO 1985 want a length before every record, up to the last byte, and not longer than the longest record. GnuCOBOL wants a file which has not that, whose size is a multiple of the record, and which does not begin as one of Micro Focus. Micro Focus wants the first bytes of a header, `30 7e 00 00`, or `30 00 00 7c` where a record can have 4095 characters or more. An indexed file of Micro Focus cannot be opened so: 39 there leaves it to the second look.
  - The records: only the status 10 is the end. The bytes which they take in the file, with their headers and the spaces behind them, are as many as the file has; so records which are left out, as system records of Micro Focus, are noticed. An indexed file of Micro Focus is asked for its status alone: `OPEN` gives 9/041 for one which is damaged, and 39 where the `SELECT` entries do not say `INDEXED`.
- `DIALECT` begins with spaces, and nothing is done without one of the four values. Where it is not that of the compiler, the two looks do not agree, or `OPEN` gives 39.
- Every status of `new.dat` is asked, that of `CLOSE` too, as a full disk is often told there. Then `new.dat` is read and its records are counted.
- One constant, `LONGEST`, is the length of both records, so that none is cut by the other.
- It cannot tell who wrote a file: a right file of a program with `RECORD VARYING` has the same headers. Nor can it tell the length of a record of GnuCOBOL. The guide says both.
- It does nothing when `new.dat` is there or `old.dat` is not (`FILES-1451`), or where one may not be read or written.
- It moves only `OLD-RECORD (1:OLD-LENGTH)`. `WRITE ... FROM OLD-RECORD` gives bytes of the record before behind a short one with ISO 1985 (`FILES-1452`).
- A short record gets spaces up to the length of the new one: the new file has one length.
- For a new file of variable format the clause gets `DEPENDING ON OLD-LENGTH`, so that the lengths stay (`FILES-1453`). `TO` alone has no least length, so the shortest record has to be described as well; one which is shorter than all gets 44, and `new.dat` is told as not complete.
- A GnuCOBOL file with records of several lengths needs nothing, as its bytes do not change.

**Programs.**

- What ran and is refused:
  - a constant shorter than the longest record; a range or `VARYING` whose constants do not fit the records; `VARYING TO b` with b below the longest record, with a number too;
  - with GnuCOBOL `CONTAINS KK TO KK` and `VARYING FROM KK TO KK`, and every other range whose first constant is not the smaller one, as cobc (`FILES-1434`);
  - an indexed file with `VARYING FROM K2`, or with GnuCOBOL `CONTAINS K2 TO n`, whose key is not within the first K2 characters (`FILES-1430`);
  - with `HOSTCONTZERO` a constant of 0 (`FILES-1442`);
  - what is no integer, above;
  - `SD ... RECORD CONTAINS KK` longer than the record of the file after `GIVING` (as with the number, not yet supported);
  - with IBM a constant with an expression, `VALUE 2 * 2`, and with IBM and ISO 1985 one with `H"04"`, which these dialects do not have (`FILES-1427`).
- What was refused and runs: `CONTAINS 2 TO KK`, `VARYING KK TO 4`, `VARYING TO 4`, a report with `VARYING FROM 2`, and an EXTERNAL file whose length is a constant in one program and a number in the other.
- GnuCOBOL: `RECORD VARYING TO 0` writes the records alone, where it wrote their lengths (`FILES-1411`).

**Not yet: `OPEN` does not notice an old file.** A program of fixed format opens a file with headers with 00 and spoils it by `EXTEND`.

- Micro Focus: it could. A file with headers begins with 128 bytes which `Headed::from_file_header` (`runtime/src/files.rs`) knows already, so `open_here` can read them for a file of fixed format and give 39 where they are one. It costs one condition there and its copy in `CobolFile.java`, a row for each mode in the three ways, and first a search: no page was looked up which says that `OPEN` gives 39 for that, and a file of data which begins with these bytes would be refused.
- IBM and ISO 1985: there is only a length before each record, which data can look like. The whole file would have to be followed from length to length, and a chance hit remains. A warning is the most it could give.

### The end of the name of a file in Java

Rows `FILES-1460` to `FILES-1489`. In every dialect. Each row is a program of `file_cases.txt`, or several with a letter, in the three ways. `FILES-1487` runs the example of the guide.

**Java takes the name in the literal of ASSIGN or VALUE OF FILE-ID without the spaces and x"00" at its end, as `run` and compiled programs do.** An item has that already.

| Where the name comes from | Who cuts it |
| --- | --- |
| `run`, compiled: any | `trimmed_name` (`runtime/src/outside.rs`) |
| Java: an item, and a literal beyond ASCII | `Cobol.fileName`, before `CobolFile.named` and `nameNow` get it |
| Java: the name which a library routine gets | `nameOfRoutine` |
| **Java: a literal in ASCII** | **the private constructor of `CobolFile`, with `Cobol.trimmedEnd`** |

- The constructor is the one place which every kind of file comes through: `lines`, `fixed`, `varying`, `counted`, `headed`, `print`, `lineAdvancing`, and `KeyedFile` by `super`. The generated code has the literal as it is written.
- `Cobol.trimmedEnd` takes the characters of `trimmed_name`: space and x"00", at the end only. A space before the name or in it stays.
- Everything that reads `assigned` then has the name of `run`: devices, the mapping by `dd_`, `DD_` and the name itself, the `files` of a description of the input (test `files_which_the_description_places_docs_using_input`), quotation marks in the name, a name of only spaces, messages.
- A name of only spaces is empty and comes into the branches which are there for an item: `not supported: opening F, as its name is only spaces, and it is not known what the compiler does then`, `deleting F` for `DELETE FILE`, and status 31 with GnuCOBOL.
- Hitachi ends a name at the first space or X'00' (`cutAsWritten`; 3021-3-602-50, pp. 124 and 129). It is asked behind the constructor. What the constructor takes away is behind such a character or is one, so its result is the same.
- [The pages](../docs/evidence/README.md#spaces-and-x00-at-the-end-of-the-name-of-a-file): Micro Focus ends the name of a file with a space for its file handler and says nothing of the literal in ASSIGN. For IBM and ISO no page settles it. There Java follows `run`.
- Ruled out: cutting in the generated code (`java/src/files.rs`), as each kind of file has its own call there.

**Who is affected**: translated programs of every dialect but Hitachi with such a literal, as [the guide](../docs/using/other-results.md#spaces-at-the-end-of-a-file-name-in-java) tells: they open `o.dat`, and not `o.dat ` with the space, which an earlier translation wrote. `run` and compiled programs change nothing, nor does Java with Hitachi.

**Known limit**: `"o.dat"` and `"o.dat "` in two programs with one EXTERNAL file are still told as different, in the three ways (`FILES-1486`): `externals.rs` compares the literals as they are written.

### RETURN from an SD with records of several lengths

Rows `FILES-1332`, `FILES-1571` to `FILES-1582`, `FILES-264`, `FILES-305`, `FILES-546`, `FILES-1093`, `FILES-1113`, `FILES-1272`, `FILES-1290` to `FILES-1295`, `CHK-174` to `CHK-176`. Two slices: slice 1 gives `RETURN INTO` the length of the record; slice 2 marks the bytes beyond the current record and applies IBM's rules 1 and 2 for `INTO`.

**Pages.** Enterprise COBOL 6.5 Language Reference p. 444 (same in 6.4): after `RETURN`, "only the contents of the current record are available. If any data items lie beyond the length of the current record, their contents are undefined." Under `file-name-1`, `INTO` with one description or all records alphanumeric is the statement without `INTO` and then a `MOVE`; with several descriptions not all alphanumeric, **rule 1** variable-length records (RECORDING MODE V when all 01 lengths are not equal or one has `OCCURS DEPENDING ON`, p. 195; fixed "when all 01 record description entry lengths are the same", p. 191) use a group move of the current record, **rule 2** fixed-length records use a `MOVE` of the description with the largest number of positions, the first under `file-name-1` on a tie. X3.23-1985: RETURN general rule 1 (XI-14) has the same "undefined at the completion of the execution of the RETURN statement"; INTO general rule 6b (XI-15) is `MOVE` with the size by the RECORD clause (rules 11 and 12, VII-30 and VII-31); general rule 5 (XI-15) allows `INTO` only with one description or all alphanumeric; 2.1.4 (II-3) leaves fixed or variable without a RECORD clause to the implementor; no rule like IBM rule 2 exists. Micro Focus HRLHLHPDFB04 general rule 1 says the same, with spaces kept per D1(a) (`files.rest-of-area = spaces`); HRCDRHCDIR8S (ED 10.0 ja): "HOSTFD を指定しても、EXTERNAL または SORT ファイルへの影響はありません"; HRLHLHPDFC04 and HRLHLHPDFA01 fill one-length records. GnuCOBOL with cobc 3.2 moves the whole area at `RETURN INTO` (`    12  `, measured).

**Parts.**

| Place | What |
| --- | --- |
| `crates/cobaltite-rules/src/run.rs` | `marks_return_rest: bool = "files.return-rest-of-area"`, choices `("marks", true)` / `("none", false)`, accessor `marks_return_rest()` on `RunRules`, `Some(false)` in `SELDOM_NEEDED`; `RunRules::return_rest_citation()` gives the page text used in messages (IBM when `rest_of_area == Undefined`, else ISO:1985) |
| `rules/IBM-run.toml`, `ISO1985.toml`, `MF-run.toml`, `GC-run.toml` | `return-rest-of-area = "marks"` for IBM and ISO:1985; `"none"` for Micro Focus and GnuCOBOL; evidence `manual` (IBM p. 444, ISO X3 XI-14), `open` (MF: HRLHLHPDFB04 says undefined; spaces per D1(a); HRCDRHCDIR8S), none for GC. Not in `FILE_RULES`. |
| `crates/cobaltite-semantics/src/into.rs` | `w2_like(program, file, rule, has_lines)`: `records.len() > 1`, not all records a group or an elementary item of category `Alphanumeric`, and not `is_group_move_by_clause`; `variable_records(program, file, rule, has_lines)`: `is_group_move_by_clause`, or record description sizes (layout size times occurrences) not all equal, or an `OCCURS` with a range or `UNBOUNDED` in a record; `largest_record(program, file)`: the record with the largest size, the first on a tie; `fixed_return_record(program, file, s, rule, has_lines) -> Option<ItemId>`: `Some(largest_record)` for RETURN of an IBM-rule W2-like file whose records are fixed (`marks_return_rest && rest_of_area == Undefined`, not `variable_records`), else `None`; `is_group_move` also true for RETURN of an IBM-rule W2-like file with `variable_records` (rule 1) |
| `crates/cobaltite-ir/src/files.rs` | `describe_files` makes `length_read` where `has_rest(f)` and (`!is_for_sort` or (`surroundings != GnuCobol` and (`!w2_like` or slice 2: `marks_return_rest && rest_of_area == Undefined && smallest < record.size`))); `got_record` keeps `one = only_record` for one description, adds `one` from `fixed_return_record` for rule 2, and passes the group move of rule 1 (`one` None) through `as_characters` with `length_read`; readers of `length_read` unchanged (`sent_by_into`, `interp/files.rs`, `native/lib.rs`, `llvm/emit.rs`, `java/files.rs`, `java/unknown.rs`, `shared.rs::gets`, `debugging.rs`) |
| `crates/cobaltite-ir/src/sorting.rs` | `return_statement`: `Operation::Return`, `can_stop`, `got_record`, then `Operation::ReturnMarks { file }` when `return_marks(rules, file)` |
| `crates/cobaltite-ir/src/undefined.rs` | `return_marks(rules, file)`: `marks_return_rest`, `is_for_sort`, `smallest < record.size`, `outer.is_none()`, `record.area == Own`, not `Lines`/`Print`; a union helper for `watched`, `has_tracked`, `has_tracked_items`, `is_watched`, `uses`/`calls`/`refused_calls`/`can_be_undefined` (`:666, :691, :726, :745, :786, :1028` and `files.rs:1970`) beside `tracks`, which stays READ's; `Operation::ReturnMarks` arms in `checks.rs`, `undefined.rs`, `hostfd.rs`, `when.rs`, `ebcdic.rs`, `shared.rs`, `library.rs`, `lower.rs`, `show.rs` |
| `crates/cobaltite-runtime/src/sorting.rs` | `Work::last_length: Option<usize>`, set by `next_record` to the record's length or `None` at the end |
| `crates/cobaltite-runtime/src/undefined.rs` | `Cause::Return { file, citation }`, `Marks::mark_return`, `Cause::Return` in `pass_over`; `Left { Read, Return(&'static str) }`, `Marks::left_by` in place of `left_by_read`; `text`, `text_behind`, `text_answered` take `Left`; `passed_text` names `RETURN` too |
| `crates/cobaltite-interp/src/sorting.rs`, `files.rs`, `lib.rs`, `cics.rs` | `return_record` sets `length_read` (slice 1) and refuses nothing (D7 unreachable); `return_marks` method after `defines` (slice 2) marks `[length..range.end)` from `Work::last_length` with `mark_return`; `lib.rs` dispatches `Operation::ReturnMarks` and includes it beside `Return`; `check_behind`, `check_behind_answered`, `commarea_is_defined` use `left_by` with `Left` |
| `crates/cobaltite-native/src/lib.rs`, `undefined.rs`, `cics.rs`; `crates/cobaltite-llvm/src/emit.rs`, `emit/undefined.rs` | `cbl_return_record` guards `areas.length.is_there()` and sets `areas.length_read` guarded; `LLVM` passes areas to `Return` when `length` or `length_read` is there and keeps `Release` keyed on `length`; `Operation::ReturnMarks` emits `cbl_return_marks(ctx, file, ptr, len)`; `cbl_return_marks` marks from `Work::last_length`; CICS uses `left_by` with `Left` |
| `crates/cobaltite-java/src/CobolSort.java`, `Cobol.java`, `files.rs`, `undefined.rs`, `areas.rs`, `statements.rs`, `nest.rs`, `filled.rs`, `data.rs`, `assigned.rs`, `sharing.rs` | `CobolSort.whole(String)`; `tracks_file` is the union of READ and RETURN; `find_areas` (`areas.rs:246`) and `storage_behind` (`undefined.rs:270`) ask the union; `Undefined` carries `returned` (the citation; null for READ) through every constructor and copy (`Cobol.java:6825` to `:7098`), `leftUndefined` and `usedBehind` choose the cause, `usedPart` uses `u`; `set_record` skips `readTo` for a RETURN and emits `Cobol.returnTo(area, name.length(), file, page)` after `into`; `for_into` ignores `ReturnMarks`; Java matches on `Operation` accept `ReturnMarks` beside `Return` |

**Steps.**

1. **Slice 1: the length at `RETURN`.** `describe_files` makes `length_read` for a sort file where `has_rest(f)` (`ir/src/files.rs:180-187`) and it is not W2-like and not GnuCOBOL. `GnuCOBOL` is excluded because cobc 3.2 gives the whole area (`    12  `): `return_marks` never gives it, and its `INTO` takes characters. `return_record` (interp) and `cbl_return_record` (native) set `length_read` to `length.min(size)` when a record came; LLVM passes the record's `areas` to `Return` when `length_read` is there, with `length` (DEPENDING ON) guarded separately; `Release` stays as today (`areas` only for a `length` item). Java reads `name.length()` in `sends_record`; `CobolSort.whole(String)` pads `Cobol.strip(record)` with `Cobol.pad(record, length)` when shorter, as `CobolFile.whole` does. After step 2 the INTO move cuts the characters to `length_read`.
2. **The record and its length.** `Operation::Return` fetches the record, pads it to the area with spaces (as today), clears the marks of the area (`defines`) and sets the `DEPENDING ON` item and `length_read`. `Work::last_length` records the record's own length or `None` at the end. Nothing is stored after an unsuccessful RETURN (`CHK-176` keeps the marks of READ).
3. **The INTO move.** For `RETURN` of a W2-like IBM file with `variable_records` (`smallest < record.size`), `is_group_move` is true (rule 1) and `got_record` sends the current record's characters via `length_read`, then `as_group(to)` makes it a group move: `56          ` into `9(10)V99` (`FILES-1571`) and `      56` into `X(8) JUSTIFIED RIGHT` (`FILES-1572`). For a W2-like IBM file whose records are fixed (rule 2), `one` is `fixed_return_record`, the first description on a tie after the largest, and the move is the written `MOVE` of that description: `000000002500.` (`FILES-1573`). W2-like ISO:1985 and Micro Focus keep their result: ISO:1985 stops at the `MOVE` of the whole area with `S does not have a valid number in it, but X"35362020"` (or `'56  ' is not a number` in Java) and gives `    56  ` for W2c; Micro Focus stops with error 163 or gives `    56  ` (D6, D1(a)). The MOVE table check (`semantics/src/types.rs:759, :999, :1008`) asks the same `fixed_return_record` for rule 2, so what `MOVE` cannot take is refused before the run; rule 1 and W2-like ISO/MF/GC give no MOVE check as today.
4. **Marks at the completion of `RETURN` (slice 2).** `Operation::ReturnMarks { file }` follows `Return` and all INTO moves; it is emitted only when `return_marks(rules, file)` holds. Interp `return_marks` and native `cbl_return_marks` take `Work::last_length`; when it is `Some(length)` and `length < size`, they mark `[record.start + length .. record.start + size)` with `Cause::Return { file, citation }`. Java emits `Cobol.returnTo(area, name.length(), file, page)` after `into` in `set_record`; at the end of the file `name.next()` gives null and nothing is marked. Placing the marks after the INTO move is what keeps W2-like ISO:1985 at its own result: the whole-area MOVE reads unmarked bytes, stops 3 at a number or gives `    56  `, and the marks stand for later statements (D6).
5. **Use of a marked byte.** `look_before` (interp), `cbl_used*` (compiled) and Java's `defined_places` (with `watched_area`) ask the union of `tracks` and `return_marks`. A statement using a byte of `Cause::Return` ends the run with the RETURN message; `left_by` returns `Left::Return(citation)` so a CALL that reaches beyond an argument (`check_behind`, `cbl_used_behind`), an answer (`check_behind_answered`, `cbl_used_by_answer`), and LINK/XCTL COMMAREA (`commarea_is_defined`, native `commarea_is_defined`) give the same RETURN words. `INITIALIZE` passes over the marks as for READ (`Cause::Passed`), and `passed_text` tells them. `MOVE` of a marked byte carries the mark to the receiver where marks are followed; `defines` clears it.
6. **Several records and one length.** An SD with one length (`smallest == record.size`, e.g. `CHK-174` to `CHK-176`, `FILES-1113`, `FILES-1290`) has `return_marks` false; SORT fills it with spaces, `length_read == record.size` and nothing is marked. `W6` and `CHK-174`/`CHK-175` stay. `FILES-1272a/b/c` return 4 of 4 characters; `length_read` 4 gives the same result. `FILES-264` (Micro Focus, `RECORD VARYING FROM 4 TO 6` with a 4-byte record) cuts 4 of 6 and keeps `0025  .`; `FILES-1579` with `X(6) JUSTIFIED RIGHT` shows `  0025` for IBM, ISO:1985 and Micro Focus. `FILES-546` (shared storage, `URR061=unguaranteed`, 8 of 8) is unchanged. `FILES-1093`, `FILES-305`, `FILES-1291`, `FILES-1292`, `FILES-1294`, `FILES-1295`, `FILES-277`, `FILES-308`, `FILES-311` are unchanged.

**Messages.** IBM: `{used}, but RETURN left it undefined, as the record of {file} was shorter (Enterprise COBOL 6.5 Language Reference, p. 444; no IBM manual from OS/VS COBOL of 1983 to Enterprise COBOL 6.5 tells what these bytes hold, see docs/evidence/README.md#ibm-rest-of-area)`. ISO:1985: `{used}, but RETURN left it undefined, as the record of {file} was shorter (X3.23-1985 XI-14)`. `{used}` is `N is used`, or for a CALL `what is after N in its record is used by P, whose parameter A is longer`, or `what is after N in its record can be used by P, which is no program of the run`. Java gives the same words.

**Decisions.**

- **D1(a): Micro Focus stays spaces.** HRLHLHPDFB04 calls the rest undefined as X3 and IBM do, and `files.rest-of-area = spaces` keeps them; HRCDRHCDIR8S says HOSTFD has no effect on SORT files. No mark is made for MF, with or without HOSTFD, and `W2` MF keeps stop 255 (`COBRT163`).
- **D2: IBM rules 1 and 2 only in slice 2, for `RETURN` alone.** `fixed_return_record` and `variable_records` live in `semantics/src/into.rs`, asked by `is_group_move`, `got_record` and the MOVE table check. `READ INTO` of W2-like IBM keeps the limit. No rule 2 exists for ISO:1985 (D6).
- **D3(b): the RETURN message.** The new cause reaches `left_by`, every text helper, CICS and Java, and `pass_over`; the words name `RETURN` and cite the page of the dialect (`RunRules::return_rest_citation()`). It is a run-time error of the program, not a refusal before the run.
- **D5/D6: the RETURN rule is `files.return-rest-of-area`, not `rest-of-area`.** GC and ISO:1985 both have `Kept`, and READ of ISO:1985 stays kept (design/files.md, line 150). Slice 2 adds marks for IBM and ISO:1985 only; W2-like ISO:1985 and MF keep over their results. Marks stand after the INTO move (`Operation::ReturnMarks`), not exempting the INTO source.
- **No rule 1 or 2 for a W2-like file with a varying clause**: `is_group_move_by_clause` makes it not W2-like, so `W2b` and `W3` are group moves already.
- **D7 (non-Own sort SD) cannot be reached by a program.** `sdFileDescriptionEntry` (`Cobol.kg:2567`) has neither `EXTERNAL` nor `GLOBAL`; `SD S EXTERNAL` and `SD S GLOBAL` fail to parse (`not understood`), `01 R EXTERNAL` in a file is refused (`EXTERNAL here`; Micro Focus `R cannot be EXTERNAL, as it is a record of the file S`), a `GLOBAL` `FD` of an outer program is refused for `SORT` (`S is not for SORT`), and an inner program cannot name an outer SD (`S is not defined`). Every SD a program can use has `outer.is_none()` and `record.area == Own`. The `refused_short`-like refusal for RETURN is therefore not written (a place no program can reach is not a refusal); `return_marks` keeps the own-storage conditions, and a later syntax which admits an SD with `GLOBAL`/`EXTERNAL` must add the refusal at `RETURN` with the words `not supported: RETURN {name} gave a record shorter than its record area, whose rest is undefined ({page}), and {name} is {whose}: that rest is followed only in the record areas of the program's own files`.
- **GnuCOBOL is excluded from slice 1's length at `RETURN`** (`surroundings != GnuCobol`): cobc 3.2 gives `    12  ` for the whole area on `RETURN INTO` of a short record, measured; adding `length_read` there would change GC without a page.

**Affected.** Slice 1: `FILES-1332a/b/c` (`    12  ` -> `      12`), `FILES-1579` for ISO:1985 and MF (`0025  ` -> `  0025`), and no other program changes its result; new cut paths run for `FILES-264`, `FILES-305`, `FILES-546`, `FILES-1093`, `FILES-1113`, `FILES-1272`, `FILES-1290`, `CHK-174` to `CHK-176`, `W2b`, `W4`. Slice 2: programs with an SD of several lengths that `RETURN` a short record and then use the bytes beyond it stop in IBM and ISO:1985 (`W1`, `W3`, `W8` and like; `FILES-1574` to `FILES-1578`); W2-like IBM variable-length `RETURN INTO` gives `56          ` / `      56` (`FILES-1571`, `FILES-1572`); W2-like IBM fixed-length follows rule 2 (`FILES-1573`). Micro Focus (also with HOSTFD), GnuCOBOL, W2b, W5, W6, W7, W2-like ISO:1985 (stops as a number, `FILES-1581`) and one-length SDs do not change. The guide tells both changes in [read-into](../docs/using/read-into.md) and [other-results](../docs/using/other-results.md).

**Docs plan (en, zh and ja).** `docs/using/read-into.md` (and zh/ja): the `Not yet` paragraph after the `JUSTIFIED` table becomes the new result (`      12`) for IBM, ISO:1985 and MF and keeps `    12  ` for GC; the `JUSTIFIED` table row for RETURN INTO; the `RETURN INTO` after `SORT`/`MERGE` section: the `Not yet` paragraph and table row become the RETURN marks for IBM and ISO:1985, spaces for MF and GC, the remedy only the length; the `RETURN INTO` paragraph of [read-into](../docs/using/read-into.md) and the `X3.23-1985 XI-15` citation. `docs/using/other-results.md` (and zh/ja): the table row "Java, GnuCOBOL and ISO 1985: READ of a sequential file ..." (ISO:1985 READ keeps, RETURN of several lengths stops, XI-14), the section "Items which a shorter record leaves undefined" (IBM READ and RETURN; ISO:1985 RETURN only; the RETURN example and message), the `CALL` section (what is after an argument stops with the RETURN words), and the `JUSTIFIED` row for RETURN. `docs/dialects/compatibility/options.md` (and zh/ja) line for `NOIOCONV` adds X3 XI-15 beside VII-45. `docs/execution/semantic-rules.md` (and zh/ja): `files.return-rest-of-area` values and pages, and `files.rest-of-area` stays READ's. `docs/evidence/README.md`: the RETURN sentence (IBM p. 444, 6.4 p. 444; X3 XI-14), INTO rules 1 and 2 and X3 XI-15 rule 5, RECORD rules 11-12, 2.1.4, HRCDRHCDIR8S SORT sentence, and the cobc 3.2 measurement `    12  ` for GC. Tests of the guide: `file_cases.rs::justified_items_as_the_guide_tells_hrlhlhpdfa02_hrlhlhpdfb04_hrcdrhcdir3u`, `file_cases.rs::return_into_of_a_short_record_as_the_guide_tells_hrlhlhpdfc04_hrlhlhpdfa01`, `arithmetic_cases.rs::the_guide_on_other_results`, `the_guide_on_a_call_with_a_part_of_a_shorter_record`.

**Tests.** `file_cases.rs::file_cases` for rows `FILES-1332`, `FILES-1571` to `FILES-1580` (and `every_row_has_its_program` for the table), the new rows carry programs in `file_cases.txt` with the words of each message (`--- told`), `three_ways` picks `FILES-1332a/b/c` (results change). `crates/cobaltite-interp/tests/cics.rs::return_undefined_bytes_passed_by_link` (run) and `apps/cobaltite-cli/tests/compile.rs::compiled_programs_do_what_run_does[undefined-return-link-ibm.cbl]` for the CICS row. `crates/cobaltite-interp/tests/micro_focus.rs::return_from_an_sd_leaves_spaces_hrlhlhpdfb04_hrcdrhcdir8s` for the MF row of `micro_focus_probes.rs` (`OTHERS` entry `run.files.return-rest-of-area`); `crates/cobaltite-interp/tests/options.rs` for the `Marks`/message and `pass_over` units; `crates/cobaltite-rules/tests/files.rs` evidence checks; `crates/cobaltite-rules/src/options/dump.rs` list and `tests/options_dump/hashes.tsv` regenerated with `COBALTITE_WRITE_OPTIONS_DUMP=1 cargo test -p cobaltite-rules --lib options::dump`; `crates/cobaltite-rules/tests/rm_cobol.rs` adds the key to the missing list; `crates/cobaltite-rules/src/probe.rs` `RUN_RULES` adds `("files.return-rest-of-area", None)`; `design_cases`, `manual_pages`, `docs`.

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
- GnuCOBOL: a sequential `REWRITE` of an indexed file with a prime key and alternate keys which no record has. cobc 3.2 gives 00 and changes the key; here it is 21 and the record stays (FILES-1504). Without an alternate key cobc takes the record which was read out of the file where it gives 22 for a prime key which is there; here it stays (FILES-1503).
- Java refuses a `SORT` file whose `RECORD` clause has more characters than its records.
- IBM: `READ INTO` of a file with several record descriptions which are not all alphanumeric takes the record as characters. The page asks for a group move where the records are variable, and for the longest description where they are fixed (Enterprise COBOL 6.5 Language Reference, p. 438). `RETURN INTO` follows pp. 444 rules 1 and 2 ([below](#return-from-an-sd-with-records-of-several-lengths)). X3.23-1985 VII-45 does not allow `INTO` there; `RETURN INTO` of W2-like ISO:1985 keeps its result, a stop as a number (D6).
- `READ` of a record shorter than the one description, then `MOVE` of the record: the bytes behind it are not told as undefined. `INTO` of IBM tells it.
- `RETURN INTO` of a `JUSTIFIED` item of a record which is shorter than the area: fixed for IBM, ISO:1985 and Micro Focus (FILES-1332, FILES-1579); GnuCOBOL keeps the whole area (measured with cobc 3.2).
- `RETURN` from an `SD` with records of several lengths, then a use of what lies behind a shorter record: IBM and ISO:1985 stop with a `RETURN` message; Micro Focus (also with `HOSTFD`) keeps spaces and GnuCOBOL keeps the rest, as cobc 3.2 does. Java follows the rules, and a W2-like ISO:1985 `RETURN INTO` keeps its stop as a number.
- A `USAGE BIT` item after `FROM` runs only with `run`: compiled programs and Java have no bit items, in `MOVE` neither. With `NOIOCONV` it is refused.
- Java has no DBCS items, no numbers of `USAGE NATIONAL` and no `MOVE` to a national-edited item, so no `INTO` with them either (FILES-1048, 1154, 1157, 1169 to 1171).
- ISO:1985: `MOVE` and `INTO` of an alphabetic item to a number, and of a number to an alphabetic item, are only told by `check`, as uncertain, and run. X3.23-1985 VI-104 forbids them.

## Interfaces touched

- `ir.files` — crates/cobaltite-ir/src/files.rs (describe_files, got_record, sent_by_into), crates/cobaltite-ir/src/sorting.rs (return_statement); consumers run, compiled, Java; tests test:cli:file_cases (rows FILES-1332, FILES-1571 to FILES-1579, FILES-264, 305, 546, 1093, 1113, 1272, 1290), test:rules:design_cases.
- `ir.undefined` — crates/cobaltite-ir/src/undefined.rs (return_marks, union sites, Operation::ReturnMarks), crates/cobaltite-ir/src/checks.rs, when.rs, hostfd.rs, ebcdic.rs, shared.rs, library.rs, lower.rs, show.rs, crates/cobaltite-interp/src/sorting.rs, files.rs, lib.rs, cics.rs, crates/cobaltite-llvm/src/emit.rs, emit/undefined.rs, crates/cobaltite-native/src/lib.rs, undefined.rs, cics.rs, crates/cobaltite-runtime/src/undefined.rs, crates/cobaltite-runtime/src/sorting.rs; consumers run, compiled, Java; tests test:cli:file_cases (rows FILES-1571 to FILES-1578), test:interp:cics (return_undefined_passed_by_link), test:cli:compile (undefined-return-link-ibm.cbl), test:interp (options Marks/message units), test:runtime.
- `run.interpreter` — crates/cobaltite-interp/src/sorting.rs (return_record, return_marks), crates/cobaltite-interp/src/files.rs (check_behind, check_behind_answered), cics.rs (commarea_is_defined); tests test:interp, test:cli:file_cases, test:cli:compile, three_ways:file_cases.txt.
- `java.runtime`, java.areas — crates/cobaltite-java/src/CobolSort.java (whole), Cobol.java (Undefined.returned, returnTo, leftUndefined, usedBehind, passedOver), files.rs (read, for_into, set_record, sends_record, tracks_file), undefined.rs (tracks_file, storage_behind), areas.rs (find_areas), statements.rs, nest.rs, filled.rs, data.rs, assigned.rs, sharing.rs; tests test:java, test:java:files_and_calls, test:cli:file_cases (rows FILES-1571 to FILES-1577, 1579, 1580), three_ways:file_cases.txt.
- `rules.tables` — crates/cobaltite-rules/src/run.rs (marks_return_rest, return_rest_citation, SELDOM_NEEDED), crates/cobaltite-rules/rules/{IBM,ISO1985,MF,GC}-run.toml, crates/cobaltite-rules/src/options/dump.rs, crates/cobaltite-rules/src/probe.rs; tests test:rules, test:rules:options_dump (hashes regenerated), test:rules:files (evidence), test:rules:rm_cobol, test:interp:micro_focus_probes.
- `docs.evidence`, docs.compatibility, docs.three_languages, docs.guide_messages — docs/evidence/README.md (new RETURN section), docs/using/read-into.md, docs/using/other-results.md, docs/dialects/compatibility/options.md, docs/execution/semantic-rules.md and their zh and ja copies; tests test:rules:manual_pages, test:cli:file_cases (justified_items_as_the_guide_tells_..., return_into_of_a_short_record_as_the_guide_tells_...), test:cli:arithmetic_cases (the_guide_on_other_results, the_guide_on_a_call_with_a_part_of_a_shorter_record), docs.
- `cases.tables` — rows FILES-1332 and FILES-1571 to FILES-1580 of design/cases/files.tsv; programs in apps/cobaltite-cli/tests/file_cases.txt and the CICS programs in the test of crates/cobaltite-interp/tests/cics.rs, added with the code (planned in the selfcheck case table); tests test:rules:design_cases, test:cli:file_cases, test:interp:cics.
