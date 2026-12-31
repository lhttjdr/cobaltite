# Files which several runs have open

## Purpose and limits

Two processes that have one Micro Focus file open must not lose each other's records, and must see the status the manual gives: 9/065 for an OPEN that may not go together with another one, 9/068 for a record which another file connector has locked. The rule is the one between file connectors of any run unit (Sharing Mode, HRLHLHCPRO01U019; table of OPEN, HRLHLHPDFA07).

- The table, the locks for records and the changes beside the file are of Micro Focus only. For the relative and indexed files of GnuCOBOL, IBM and ISO 1985 there is one rule, without clauses: [one run writes, or several read](#other-dialects-one-run-writes-or-several-read). Their sequential files take no lock. Every dialect looks, before each OPEN, whether changes of a Micro Focus run are still kept beside the file.
- Two files of one run unit follow the same rule in Micro Focus. They are found in a list in memory, not by locks on the disk. In the other dialects both are open: [two SELECTs](#other-dialects-two-selects-of-one-run). A file of Micro Focus beside one of another dialect in the same run has 9/065 too.
- Users read [the guide](../docs/using/input/README.md) and [the execution notes](../docs/dialects/compatibility/execution.md).
- Cases: [cases/files-between-runs.tsv](cases/files-between-runs.tsv).

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-runtime/src/one_path.rs` | `OnePath`: who may open a path (the table), marks, joining other runs. `Lease`, `Held`, `Elsewhere` |
| `crates/cobaltite-runtime/src/run_lock.rs` | `RunLock`: a lock of the operating system on an empty file beside the data; `replace`, which puts a new data file in place |
| `crates/cobaltite-runtime/src/in_place.rs` | Writing a file where it is, with a complete copy first, and finding the copy which a run left that was broken off |
| `crates/cobaltite-runtime/src/connection.rs` | `Shape` and `Connection`: the order of an OPEN, and `OneWriter`, the rule of the other dialects |
| `crates/cobaltite-runtime/src/run_records.rs` | `RunRecords`: gate, who is there, locks of records, and the changes (`Header`, `Entry`) in one side file |
| `crates/cobaltite-runtime/src/record_locks.rs` | `Table` of record locks inside a run, and the doubts (UFI034 to UFI036) |
| `crates/cobaltite-runtime/src/keyed.rs` | Relative and indexed files in memory: `Store` (records shared by the SELECTs of a run), `Ledger` (what this run knows of the side file) |
| `crates/cobaltite-runtime/src/files.rs` | Record sequential and line sequential files: reading and replacing under the gate |
| `crates/cobaltite-runtime/src/connection.rs` | `open_at`: the order of an OPEN |
| `crates/cobaltite-java/src/CobolFile.java`, `KeyedFile.java` | The same in Java (`RunLock`, `RunRecords`, `Ledger`), with the same names and the same bytes on the disk |

`run` and compiled programs use the Rust runtime, translated programs the Java one. A run of any of the three can stand beside a run of any other, so a change of a file name, a byte or the order of steps is made in both, in one commit.

## Data and states

### Files beside the data

All names are made from the resolved path of the data (`beside`): symbolic links and `..` lead to one lock, hard links do not. For a file with several names (`number_of_linked`) each run also makes a mark in `/var/tmp`, `cobaltite-<device>-<number>-<checksum of the name>-<how>`, before it takes the locks beside the data (`apart_by_names`). `<how>` is `w` or `r`, and `s` for a file which can be beside a writer, `o` for a writer which shares with readers only, `u` where only the words of `SHARING` allow it (UFI025), `a` for a reader which has the file for itself (`EXCLUSIVE`) and so keeps other readers out too. Under the gate `cobaltite-<device>-<number>-gate` a run makes its mark and then looks for those of other names: 9/065, or a refusal if both could have a relative or indexed file open.

| Suffix | Content | Meaning |
| --- | --- | --- |
| `.cobaltite-lock` | empty | Held alone, or together with others, from OPEN to CLOSE |
| `.cobaltite-shared` | empty | The holder of the lock could be beside a writer: lets an OPEN that finds the lock taken tell 9/065 from an unsettled case |
| `.cobaltite-writes` | empty | Mark: writes, others may write |
| `.cobaltite-reads` | empty | Mark: reads, and shares with readers only |
| `.cobaltite-for-readers` | empty | Mark: writes, and shares with readers only |
| `.cobaltite-gate` | empty | Held for a moment while a run makes its mark and looks for the others, or makes the data file |
| `.cobaltite-records` | `cobrec1` or `cobrec2` | What the runs tell each other; changes of relative and indexed files |

The last holder removes an empty lock file. It writes the byte `x` into it after removing the name, so that a run which had opened the file before finds the byte and starts again with the file that has the name now. A killed run leaves empty files without a lock, which hinder nobody.

### Locks inside `.cobaltite-records`

They are locks on single bytes from 2^60 on, far behind the content, so the mandatory locks of Windows hinder no reading. The system frees them when a process ends.

| Bytes | Use |
| --- | --- |
| One byte, the gate | Alone to change something, shared to look. It is waited for |
| An area of 2^20 for each `Area` | A run has one byte in it: `Open`, `Replaces` (I-O), `Locks`, `Unknown` (UFI033), `Differs` (programs of an EXTERNAL file differ), `Blind` (does not look at record locks) |
| An area of 2^16 for each layout | Runs whose descriptions of the records differ find each other |
| 1024 for each record | The first 128 are the certain lock, and 128 follow for each set of doubts |

The number of a record is its offset in a sequential file, its relative number, or for an indexed file its place in the data file and then in the entries. All runs count alike, so there is no hash and no false 9/068.

### Content of `.cobaltite-records`

- `cobrec1\n` and a counter of 8 bytes. The counter grows when a run comes that can replace records: a reader sees by it that its buffer can be old.
- `cobrec2\n`: also the description of the records (kind, longest record, keys, with the character of `SUPPRESS`), two states of the data file (length and FNV-1a checksum), and then one entry for each WRITE, REWRITE or DELETE (kind, number, length, record, checksum).
  - State A: the data file when the changes began.
  - State B: the data file with the changes in it; 0 until CLOSE is about to write it.
- Any other beginning `cobrec…` belongs to a later version. It is never removed or written over, and the data beside it is not opened.
- A beginning that is none of these is that of a foreign file (`is_foreign`). It is never removed or written over, and the data opens. A relative or indexed file of Micro Focus warns of it (`warn_foreign`), or of the missing locks where the file is shared.
- A file that is there and cannot be read (`unreadable`) can have changes: no OPEN of any dialect opens the data beside it, `OUTPUT` neither.
- A DAM file or TAM table of OpenTP1 is looked at in the same way at its first use (`changes_beside`).

What `side_state` makes of it, for programs that cannot apply changes:

| State | When | OPEN |
| --- | --- | --- |
| `Current` | No entries, or the data file has state B | goes on |
| `Pending` | The data file has state A and there are entries | refused |
| `Differs` | The data file has neither state | refused |
| `Broken` | An entry with a wrong checksum that is not a half one at the end | refused |
| `Later` | Another version, or a header that cannot be read | refused |

### Who uses the side file, and whose description it has

Two rules, which every step below follows:

1. **A user of the side file is a run with a file open that others can change beside it**: one for which `OnePath::take` gives a `Member`, with a byte in `Area::Open`. INPUT that shares with readers only (`.cobaltite-reads`) and a file which is open alone are no users, also where they have read the changes and hold the side file open.
   - The last user puts the changes into the data file and removes the side file, whatever others have read of it. Before it writes the data file it tells the new state in the header (state B), and it marks the removed file with `x`.
   - What a run knows of the side file (its `Ledger`) counts only while it is a user. An OPEN that makes it one again (`Joins::Moves`) asks whether the last user has put the changes into the data file. It has, if the data file has another state than the ledger began with, or if the old side file, which this run still holds open, has the `x`, the present state as its state B, or not all the entries any more which this run has read (`is_saved`). The last is so if the last user was killed before it removed the file and another run has begun again with it. The state alone does not tell it: a REWRITE of the same record, or a change and its reversal, leave the data file as it was. Then the run begins with the data file. Else it reads on from where it was. If the side file with its changes is gone then, something else removed it, and the OPEN is refused.
   - The records in memory are right in all of this: while a file that shares with readers only is open, nobody can write.
   - A run that is no user any more and closes its last file finds the `x`, or another file with the name, and does nothing. The second is for a last user which was killed between removing the file and marking it: its header has a state B. Without one something else removed the file with the changes, and CLOSE tells that they are lost, status 30. The file that has the name now is that of other runs. The last user of a file which something else removed does the same (`is_of_others`): it does not write the data file if another file has the name, or if none has it and the data file is not in the state the ledger began with. If the data file is as it was, it puts the changes there.
2. **The side file has the description of the file that writes its first entry**, and not of the one that joined first. By the same record length the data file is written at the last CLOSE, also if that is the CLOSE of a file with another one.
   - Files of one run which only read a relative file can have several record lengths, each reads by its own. As soon as one of them can write, another length is 39.
   - Before a file opens I-O by another length than that by which the records were read, the data file has to fit its own length, else 39.
   - A run that finds a header takes over its description, if one of its open files has it (`Store::lengths`). An OPEN that makes a run a user must describe the records as the header does.

### In memory

- A relative or indexed file is read whole at OPEN. The SELECTs of a run that have it open share one `Store`; a statement takes its content out (`fetch`) and gives it back (`lend`).
- A file of the run that makes it a user joins the records which are there (`Joins`): `Begins` if they have no ledger, `Moves` if their ledger is of a side file which this run has read alone or has left, also if it is the same file which it joins again, else `AsItIs`.
- The `Ledger` belongs to the store. `at` is where the next entry begins, `base` the state of the data file that was read, `ordinals` and `numbers` lead between keys and places. `Side::Shared` is a file joined with other runs, `Side::Own` one with the changes of a killed run that this run has alone.

## Other dialects: one run writes, or several read

A relative or indexed file which one run has open I-O, OUTPUT or EXTEND is opened by no other run, and one which a run has open INPUT is opened by others for INPUT only. The OPEN which may not be changes nothing, also OPEN OUTPUT.

| Rules (`shape` of `crates/cobaltite-ir/src/rules.rs`) | What the OPEN gives | Source |
| --- | --- | --- |
| `has_gnucobol_statuses` (`GC` and every `GC+…`) | 61 | cobc 3.2, relative files: 61 for 15 of the 16 pairs, 00 for INPUT beside INPUT. An indexed file of cobc with BDB has 00 for all 16, and an update is lost: it gets 61 here too, so that none is |
| `Mapping::Allocated` (`IBM`) | 93 | SHAREOPTIONS 1: any number of VSAM control blocks for read, or one for read and write (SC23-6855-02, p. 199); 93 "Resource unavailable" for all files but QSAM (Enterprise COBOL 6.5 Language Reference, p. 312) |
| Neither, and not `Mapping::MicroFocus` (`Mapping::ByName` and `Mapping::AsWritten`: `ISO1985`, and rules of a user) | the run ends | 9x "is defined by the implementor" (X3.23-1985, VIII-5, IX-6); ours: no number of our own |

`Mapping::MicroFocus` wins over all three: its files have `one_path` and not this. RM/COBOL, ACUCOBOL, Fujitsu and Hitachi run no program with a file by their own rules (`Mapping::AsWritten` is the value which Hitachi gets with the rules for its files); by `--rules` a program has what these rules have.

### The parts

- **`Shape::one_writer: Option<OneWriter>`** (`connection.rs`, `#[serde(default)]`, as the shape is stored in compiled programs) is a field of its own. `Shape::one_path` stays `None`, as it means "a file of Micro Focus" in `Connection` as well: WRITETHROUGH in `open_there`, `can_apply`, 39 and `UFI047`, `UFI049` of `is_of_other_organization`, `UFI064` of `refused_after_lock`, the path for CLOSE WITH LOCK in `open`, `UFI024` and one store of a relative file. `OneWriter` has two things:
  - `refused`: the status (61 or 93), or that the run ends;
  - `has_one_store`: true for IBM and ISO 1985, false for GnuCOBOL ([two SELECTs](#other-dialects-two-selects-of-one-run)).
- `shape` sets it for a file with `keyed`, and for no other. Nothing else asks for the dialect. `Connection` copies it as it copies `one_path`. `is_shared_as` and the compiler, which clears the shares of an EXTERNAL file, leave it alone.
- **`OnePath::take` is used as it is**, with a value made for the one call (`for_one_writer` of `one_path.rs`): no clause (`shares: [None]`), no locks for records, not line sequential. With these no point of the policy is met, so it has the default one. So the marks (`.cobaltite-reads`), hard links (`/var/tmp`), `UNAVAILABLE` and the order of the locks are those of Micro Focus, and runs of both kinds keep each other away. `take_for_one_writer(name, path, mode)` of `one_path.rs` does this, and tries it again in Windows. It never asks `is_locked`: the table inside a run is for the OPEN of a Micro Focus file. A clause never gets there: the lowering leaves out LOCK MODE, SHARING and WITH LOCK of GnuCOBOL (`locks_files` is for the rules of Micro Focus only), and cobc has the same statuses with and without them.
- **The open file is in `OPEN`, as one of Micro Focus**: after the OPEN `hold` is called with the same value, `is_told` true, and the lease. So `take`, `has_mark`, `joined` and `apart_by_names` find what the run has already, `is_open` and `is_open_here` find the file for the routines and DELETE FILE of a Micro Focus program in the same run (`UCA056`, `UCA060`, `UFI069`), and `is_locked` finds it for the OPEN of a Micro Focus program: 9/065 unless both read, by the table, which is for every file connector (HRLHLHPDFA07 (VC 11.0 ja)), and `UFI024` for the versions which do not look at their run unit. The other way round, a program of another dialect which opens a file that one of Micro Focus has in the run, gets no status: its rule has none inside a run. The records of a relative file are one store for both then, and those of an indexed one too in IBM and ISO 1985; in GnuCOBOL the CLOSE which comes last wins.
- **The lock is alone only while a file needs it.** A SELECT which writes beside one which reads makes the lock of the run one for this run alone (`strengthen`). `Alone` in its `Lease` (Java: `needsAlone`) counts those which need it: with the last one the lock is one together with readers again (`weaken`, `giveAlone`). It is made right behind `strengthen`, so each way out of an OPEN which fails gives it back: a refusal, 39, 37, an error of the system. So does the CLOSE of the SELECT which writes. A file of Micro Focus which is open keeps it for the run until the last CLOSE (`stays_alone`, `UFI024`); only its OPEN which fails gives it back. A handle of `CBL_OPEN_FILE` which writes, or denies reading, has it in the same way until it is closed, and gives it back too when it could not be opened.
- **A lock once lost is not had again** (`strengthen`), and `take` keeps the run out as long as a file which was opened under it is open: another OPEN would join its old records.
- **That this run has a mark does not tell that no other one has it.** Marks of readers are held together. Whoever looks for a mark which this run has too asks `is_with_others`: the lock is made one for this run alone for a moment, under the gate. For that a run has one lock on each mark (`taken_mark`; Java: `ofThisRun`), as two of its own would be in the way of each other. So it is for the marks beside the data, those of hard links in `/var/tmp`, `.cobaltite-shared` and that of the byte-stream routines.
- **The versions of Micro Focus which do not look at their run unit** ask `UFI024` for a file of another dialect in the run too, as `hold` tells `is_told`; with it accepted both have the file open, an indexed one each for itself.
- **What `hold` gives lives in `Open::held` of `keyed.rs`**, as for Micro Focus. SORT, CANCEL and the end of a run close the file without `Connection::close`; so the lock goes with the open file in each case, and after the data file is written. With `locks` none `keyed.rs` asks `held` for nothing.

### Steps of the OPEN (`open_of_other_dialect`, the branch of `open_there` without `one_path`)

1. `refused_before` and `refused_by_side_file`, as for every dialect.
2. For a file with `one_writer`: `take_for_one_writer`.
   - `Free` or `Unlocked`: go on.
   - `Locked`: the status, or the message below. Nothing was written, made or emptied.
3. `refused_by_side_file` again, with the lock, as step 4 of Micro Focus. Java does it in `isTakenFromRuns` already.
4. `is_of_other_organization`, for every mode but OUTPUT.
5. The OPEN itself, with `with_one_store(has_one_store)` before it for an indexed file. It begins with the record of the keys in the file (`look`) and with [the record length of the others](#two-selects-with-other-record-lengths). `without_lock` is not called: OPEN OUTPUT without a lock empties the file at once in these dialects.
6. If it is open and not missing: `hold`, also where no lock could be had; `warn_unlocked` for every mode but INPUT. Otherwise the lease is dropped, and its files go.

In Windows a lock of a process which has ended can stay for a moment ("the time it takes for the operating system to unlock these locks depends upon available system resources", `LockFileEx`). `run_lock::take` tries a lock for one run once only. So in Windows alone, and for every mode but INPUT, step 2 is tried up to `TRIES` times with `PAUSE` between while it gives `Locked`, 0.2 seconds in all. INPUT has no loop: for a lock with others `take` waits its 20 tries itself, and a loop around it would take 4 seconds. An OPEN which another run really keeps out takes 0.2 seconds longer there. Micro Focus stays as it is.

### Java

- `files.rs` writes `.forOneWriter("61", false)`, `.forOneWriter("93", true)` or `.forOneWriter(null, true)` for a file with keys whose shape has `one_writer`. It takes both values from `shape`, not from the dialect. `CobolFile` keeps them; an EXTERNAL file has those of the program that made the object, as `run` has.
- `shares` is `NONE` for a file which is not of Micro Focus, as no clause is translated for it; `isLockedAt` of a Micro Focus file in the run, `isTaken` and `isApartByNames` read it.
- `isTaken` returns at once for `!microFocus`: it goes on for a file with `forOneWriter`. `isShared`, which asks `UFI025`, is false for the others: that point is not among theirs, and `point` would throw. `isLockedAt`, `canWriteWithOthers`, `aloneToMake`, `putsThrough` and `warnForeign` keep `microFocus`.
- `KeyedFile.load` gives `FILE_LOCKED` where `isTakenFromRuns` is false: it asks `refusedByRuns` instead, which gives the status or throws the message. The branches of OPEN OUTPUT with `unlocked != null` (the file is not emptied, and `isChanged`) get `microFocus`, as `unlocked` can now be set for the others.
- `RunLock.ofThisRun` finds the locks of both kinds, and `OPEN` has the files of every dialect: a Micro Focus program has 9/065 beside one of another dialect already. The loop for Windows is around `isTaken`, not for INPUT.

### The message of ISO 1985

`not supported: OPEN I-O of the file F (data), which another run has open: X3.23-1985 leaves the status for that to the implementor (9x, VIII-5, IX-6), and there is none here; the file was not opened. Start this run again when the other one has closed it`

It begins with `refused_beside_a_run`. A USE procedure is not performed. The point has no code: the standard does not leave the behaviour open, it leaves the number to us.

## Other dialects: two SELECTs of one run

Two files of a run on one path are both open in these dialects, also when both write, and the lock is that of the run. A relative file has one store for its path in every dialect. An indexed one has it in IBM and ISO 1985 (`has_one_store`), so that each sees at once what the other one writes, and the change of none is lost, in whatever order they are closed.

- **IBM.** Two ACBs on one DD statement share one control block structure, "the default" (SC23-6855-02, p. 194), and so do two DD statements with `MACRF=DSN`. No page tells which one the COBOL run time takes for two ddnames; without it the second OPEN would be under SHAREOPTIONS. The Programming Guide 6.5 says that two files "should not use the same ddname" and that "results could be unpredictable" (p. 9). By no page is a change lost with status 00, so one store is right for each reading which opens both. 93 is not given inside a run: it would stop programs which run.
- **ISO 1985.** REWRITE "logically replaces a record existing in a mass storage file" (IX-33): in the file, not in what one file connector sees. The standard has no rule on two file connectors for one file.
- **GnuCOBOL.** As cobc 3.2 with BDB does it, measured: each of the two has the file as it was at OPEN, and the CLOSE that comes last wins. This stays, and the guide tells it. With other record lengths the run ends, see [below](#two-selects-with-other-record-lengths).

The store is found by the file and not by its name (`is_same`: the device and the number, or what Windows has for them), so two hard links have one, of a relative file in GnuCOBOL too. Of Micro Focus only the same name leads to it, as such an OPEN is refused before. `MADE` is asked in the same way.

Rules of the store (`store_at`, `found` in Java) for an indexed file of IBM or ISO 1985. Micro Focus keeps its own in the same functions, told apart by `is_together` (Java: `isTogether`).

**What is compared.** The organization with the record type, the longest record, the record key, and the alternate keys as a set, by place and length.

- The order in which the alternate keys are written is no attribute: XVII-76 names the record key and the alternate record keys, IX-11 their description, their place and their number. A SELECT with another order joins.
- DUPLICATES alone is none either: the lists of both status 39 do not have it (Programming Guide 6.5, p. 207; XVII-75 and 76). Each SELECT keeps its own for WRITE and REWRITE: 22 where its key has no DUPLICATES.
- A SELECT that joins takes the order of the store: `keys` become its own keys in that order, each with its own DUPLICATES, and `numbers` leads from the key of the program to its place, as with the keys recorded in a file (`take_keys`, `number_in_file`; Java `keys` and `numberInFile`). `others` of the store and its orders on the disk are by that place. Without it a READ by one key would use the index of the other.

**With what it is compared.** The attributes are "fixed at the time the file is created" (XVII-75), and a mismatch is 39, "the failure of the OPEN statement" (Programming Guide 6.5, p. 207; Language Reference 6.5, pp. 154 and 310; IX-5, IX-11).

1. With the file: only one with the record of its keys tells them, and `look_in` compares those.
2. Else with the SELECT which has the file open. It can be the first one which does not fit; nobody knows it then, and the second has the 39. Nothing is emptied before it.
   - The lengths of the records: always, see [the next section](#two-selects-with-other-record-lengths).
   - The keys: if one of the two can change the file. OPEN OUTPUT beside SELECTs which only read is no such case, as the new file has a store of its own: a program which converts a file has 00. While all only read, each reads whole records by its own keys.
3. A SELECT which is open alone is compared with nothing but the file, also where the run made the file by another one: with other keys it gets 00, and such programs run right.

**The order of the keys in the file.** Where no order of the records is right for all alternate keys, the file begins with an order for each key (`ORDERS`), and it does not tell which is for which key. So a list `MADE` of the thread has for the path of a file which the run made the keys in the order of the SELECT which made it, and the stamp. An OPEN which makes or empties the file writes it; each `write_content` renews the stamp of an entry whose stamp was that of the file before. If the stamp is another one, something else has written the file, and the entry counts no more. The end of the run empties the list (`forget_unsaved`, for the next run on the thread). A SELECT with the same keys in another order, which finds the file closed, takes the order from there. It never gives a status. Java has a static map in `KeyedFile`.

**OPEN OUTPUT.** The books keep it apart: "During load mode processing, you cannot share data sets", and a data set opened for create or reset is the program's alone (SC23-6855-02, p. 194). They tell of no result where a COBOL program does it all the same, and no OPEN is refused here for it. So this is ours, and the guide tells it:

- Where the others which have the file only read, each keeps the records which it had: the new file has a store of its own, and a program which reads a file by one SELECT and writes it anew by the other has all records.
- Where one of them can write (I-O, OUTPUT, EXTEND), its CLOSE would put the old records over the new file. So OUTPUT joins its store and empties it, as for a relative file: a READ there finds nothing, and what each writes afterwards is in the file. The stamp of the store is then that of the emptied file, else the next SELECT would not find it. Another description is 39 beside such a one, before anything is emptied.
- A relative file is emptied for all who have it, in every dialect, as with cobc.

What else changes:

- `with_one_store` is set for indexed files only. For a relative one it would add the check of the record length of Micro Focus, which lets two readers differ, and the slots of `is_by_another`.
- Java: `hasOneStore` of `load`, the condition before `found`, and `withStore` ask `hasOneStore()`: `looksAtOnePath()` or, for an indexed file, the second value of `forOneWriter` (`isTogether`). `sharer`, `numbered` and `apartFrom` keep `looksAtOnePath()`.
- `UFI028` can be reached by an indexed file now: REWRITE or DELETE with sequential access of a record which the other SELECT deleted after the READ. `points_of_keys` of `keyed.rs` (Java) names it for these files: `is_others` is true for them.

EXCEPTION-STATUS of GnuCOBOL is `EC-I-O-FILE-SHARING` after 61 and EXCEPTION-FILE has `61` and the name (cobc 3.2): one more value of `Exception` in `exceptions.rs` of the interpreter. Without it both end the run as "not supported".

### Two SELECTs with other record lengths

**An OPEN of a file which the run has open by a description with another record length is not carried out, whatever the two modes are, by one name or by two hard links, and whatever the size of the file is.** IBM and ISO 1985 give 39, GnuCOBOL ends the run with a message. The one exception is OPEN OUTPUT beside SELECTs which only read: 00, as it makes the file anew.

Nothing in a relative file, or in an indexed one with records of one length, tells the length of its records. Without the rule:

- Relative: the SELECTs have one store, so each reads whole records, and the file is right as long as nobody writes, or only the one which fits it. CLOSE of another one writes the file by its own length, or parts of both: then one of the two, or neither, can open it again, and Java ends in the CLOSE.
- Indexed: G reads the file by its own length. Where the size does not divide, it has 39. Where it does (3 records of 8 characters are 2 of 12), it has 00, READ gives parts of two records, and REWRITE spoils the file.

The pages do not ask what the program does with the file: a relative file which both only read is no exception.

| Dialect | Relative | Indexed | Source |
| --- | --- | --- | --- |
| IBM | 39 if the longest record differs | 39 if the longest record or the record type (one length, or several) differs | Programming Guide 6.5, p. 207: "Maximum record size", "Record type", for ESDS, KSDS and RRDS |
| ISO 1985 | the same | the same | XVII-75: the maximum record size and the record type are fixed when the file is created, for every organization; VIII-4 and IX-5 (39) |
| GnuCOBOL | the run ends if the longest record differs | the run ends if the longest record or the record type differs, but not if both have records of several lengths | cobc 3.2 opens each of them ([measured](../docs/evidence/README.md#other-dialects-two-runs)); see below |

**GnuCOBOL.** cobc 3.2 has 00 for both OPENs.

- Relative: each SELECT of cobc reads and writes at the places of its own length. The second record of a longer G begins in the middle of record 2 of F. Only record 1 lies at the same place for both: READ of it gives the part which fits, with 00. READ of another one gives parts of two records, or 30, and REWRITE writes over parts of two. That is not done here: a file is kept as records, not as bytes.
- Indexed, one of the two with records of one length: cobc reads right, as Berkeley DB has the length of each record. The file here has none for records of one length. So this is not done yet.
- Indexed, both with records of several lengths (`RECORD VARYING`, or record descriptions of several lengths): the file here has the length of each record too, and the result is that of cobc. Each has the file as it was at OPEN, and the CLOSE which comes last wins. It goes on as before.

**Which length counts.** The file has one length as long as the run has it open: that of the SELECT which opened it first, and after an OPEN OUTPUT which was carried out that of this one, also for the readers which are still open. So:

- F reads, G with a longer record makes the file anew, is closed and opened again: 00 for G.
- F reads on. A relative file is emptied for F too, and F finds what G writes, cut to its own record. An indexed file keeps for F the records which it had. F does not write, so its CLOSE changes nothing.
- H, described as F, is opened while F still reads: 39 or the message. Without the change of the length it would join the records of G and write them by its own length.
- F is closed and opened again beside G: the same.

**One place answers it**: `described_otherwise(path, records, mode, is_gnucobol) -> Option<FileLength>` of `one_path.rs`. It asks the list `OPEN`, which has every relative and indexed file that is open in the run, of each dialect. The stores of `keyed.rs` cannot answer it: an indexed file of GnuCOBOL has none, and one of an indexed file which was made anew has the old stamp.

- `FileLength` is what the run knows of the length of a file: `largest`, `is_varying` (records of several lengths; for a relative file always false), `by` (the name of the file, as in the SELECT, whose description that is) and `is_made` (that one was opened OUTPUT). It is a new field `length: Option<FileLength>` of `Holder`, the entry of `OPEN`; none for a sequential file.
- `Records` of `keyed.rs`, which `hold` gets already, has `largest` and `is_varying` (`organization` other than `Fixed`) for it. `KeyedFile::records` and `KeyedFile::joins` fill them: for a relative file `largest` is that of its store, `Store::largest`, as a reader of Micro Focus can have another one than the file; else that of the description. `are_those_of` goes on comparing the store alone.
- `described_otherwise` looks at the entries whose file is the same (`is_same` gives `Some(true)`) and whose `is_relative` is that of the new one.
  1. `mode` is OUTPUT and each of these entries is INPUT: none.
  2. Else the `length` of the entry which was opened last among those which differ, or none. One differs by another `largest`, or for an indexed file by another `is_varying`; but it does not if `is_gnucobol`, the file is indexed and both are `is_varying`.
  - Several which differ have one length, but for indexed files of GnuCOBOL with records of several lengths: F up to 8, H up to 10 and then G with 12. Any of them is a right answer for the message; the last one is taken so that all ways name the same.
- `KeyedFile::open` asks it when it has `real`, before `store_at`, if the rules are not those of Micro Focus (`has_micro_focus_statuses`): so after `look` and after the lock, and before anything is made, emptied or read. With an answer it gives `DOES_NOT_FIT` for all but `has_gnucobol_statuses`, and there `not_fitted(Look::Refused(…))` with the message made of the answer. The lease goes as for each OPEN which fails (`strengthen` is given back).
- `hold` makes the entry with `by` its own name and `is_made` for OUTPUT. With OUTPUT it gives this same `length` to the other entries of the same file and the same `is_relative`. It is called only after an OPEN which was carried out, so one which fails (37) changes nothing.
- `store_at` stays as it is. For a relative file of these dialects it has no check, and needs none: whoever can write has the length of the store. For an indexed one its comparison of the length and the organization finds nothing any more; it is right for the keys.
- Java, the same in `KeyedFile`: a record `FileLength(largest, isVarying, by, isMade)` in a field of each file, set where it is put into `OPEN` (`largest` is `kept.size` for a relative file, else `size`), and for OUTPUT set in the others of the same file. `describedOtherwise(newMode)` goes over `OPEN` (`isSame`, `isRelative` alike, not `isMissing`), which has the order of the OPENs, and gives the last which differs, or null. `load` asks it for a file with `isForOneWriter` right behind `realPath = RunLock.resolved(path)`. It returns `39`, or throws the message for `isGnuCobol`. `numbered` stays: whoever writes has the length of the file.

A program of Micro Focus keeps its rule: 9/065, and for two files which only read [each its own length](#who-uses-the-side-file-and-whose-description-it-has). A program of the other dialects which opens a file that one of Micro Focus has open in the run has the rule of this section, by its own dialect. An indexed file of Micro Focus tells its lengths itself, and `look` answers before (39, `UFI047`).

**The messages of GnuCOBOL**, exit code 3; a USE procedure is not performed. What F changed before is in the file, as at each end of a run.

The message has four parts, and tells which file and which length are meant, as the two need not be those of the two files which are open:

1. `not supported: OPEN I-O of the file G (data) <G>, while the run has it open by the file F <F>: `. If `is_made`: `…, while the run has it open, made anew by the file F <F>: `. `<G>` and `<F>` are
   - relative: `with a longest record of 12 characters`
   - indexed, one length: `with records of 12 characters`
   - indexed, several lengths: `with records of several lengths, up to 12 characters`
2. Relative: `cobc 3.2 opens it too, and each of the two then reads and writes parts of the records of the other one. ` Indexed: `cobc 3.2 opens it too, as its file has the length of each record, which the file here does not have for records of one length. `
3. `The file was not opened. `
4. What to do:
   - `is_made`, so the length of the file is known: `Open it by a description with the longest record of the file F`; indexed: `… with the records of the file F`.
   - Else nobody knows whether F or G fits the file: `Give both files the longest record with which the data file was made. To use another one, copy the records into a new file first`; indexed: `Give both files the records with which the data file was made. To use others, copy the records into a new file first`.

"The same length in both" alone is no advice: with that of the wrong one both open an indexed file of 3 records of 8 characters by 12, and REWRITE loses a record.

| Case | The message, from the description of G on |
| --- | --- |
| Relative, F I-O with 8, G I-O with 12 | `with a longest record of 12 characters, while the run has it open by the file F with a longest record of 8 characters: cobc 3.2 opens it too, and each of the two then reads and writes parts of the records of the other one. The file was not opened. Give both files the longest record with which the data file was made. To use another one, copy the records into a new file first` |
| Indexed, F OUTPUT with 8, G I-O with 12 | `with records of 12 characters, while the run has it open, made anew by the file F with records of 8 characters: cobc 3.2 opens it too, as its file has the length of each record, which the file here does not have for records of one length. The file was not opened. Open it by a description with the records of the file F` |
| Relative, F INPUT with 8, G OUTPUT with 12 and closed, H I-O with 8 | `with a longest record of 8 characters, while the run has it open, made anew by the file G with a longest record of 12 characters: … Open it by a description with the longest record of the file G` |
| Indexed, F with 12, G `RECORD VARYING` up to 12 | `with records of several lengths, up to 12 characters, while the run has it open by the file F with records of 12 characters: … Give both files the records with which the data file was made. To use others, copy the records into a new file first` |

**Two runs.** What another run has open says nothing of its record length: the marks and locks of these dialects are empty files. No length is needed. A second run which writes, or comes beside one which writes, has 61, 93 or the message of the lock, whatever its length is. Two which only read open the file each as if it were alone, and neither can change it.

## Steps

### OPEN (`open_at`)

1. Look at the side file. What cannot be read or applied is refused before anything is taken.
2. `OnePath::is_locked`: the other files of this run. 9/065, a refusal, or go on.
3. `OnePath::take`: the other runs.
   1. If this run has the lock already, it is used, and made one for this run alone (`strengthen`) if the new OPEN needs that.
   2. Otherwise `.cobaltite-shared` is taken first if the file can be beside a writer, and then `.cobaltite-lock`, alone or shared. This order lets one who finds the lock taken find the other file too.
   3. The mark, under `.cobaltite-gate`: first the own one, then the look for the others. If one is there, the own mark goes and the status is 9/065.
   4. `joined`: under the gate of `.cobaltite-records`, look for runs that cannot be beside this one (blind, other layout, differing programs, UFI033, a header with another description), then enter the areas.
4. Look at the side file again, now with the lock: no other run is in the middle of a change.
5. Make the data file, if it has to be made, under `.cobaltite-gate`, so that only one run writes its header.
6. Read the data file. For a relative or indexed one `setup_ledger` applies the entries, cuts off a half one at the end, or begins again if the data file has state B.
7. Tell the warnings, and put the file into the list of this run (`hold`).

A step that fails drops the locks taken so far, and the data file is as before.

### READ, WRITE, REWRITE, DELETE and START of a shared relative or indexed file (`gated`)

1. Take the gate: alone for a file open I-O, shared for INPUT.
2. Apply the entries which came since (`sync_with`).
3. Do the statement. It looks at locks of this run first and at those of other runs then. A change is appended as an entry.
4. Tell the other runs the locks of this run, and give the gate back.

A new lock is taken before an old one is given back, so a record that stays locked is never free in between.

### READ and REWRITE of a shared sequential file

READ and REWRITE of a file open I-O hold the gate alone; the records are replaced where they are, without entries. A reader takes the shared gate, unless the record is in its buffer and the counter of `cobrec1` tells that no run that replaces records has come. EXTEND appends under the gate, so a reader never finds half a record.

### Waiting

READ WITH WAIT and RETRYLOCK give the gate back, pause (1 ms, doubled up to 50 ms) and do the READ again, without a limit. Before each try the record area is put back.

### CLOSE of a shared relative or indexed file (`close_with_ledger`)

1. With the gate alone, apply what others changed. If the last user has removed the side file, nothing is left to do.
2. If no other run has the file open, and a file of this run could write it: write state B into the header, write the new data file beside the old one, put it in its place, remove the side file.
3. Otherwise the entries stay for the others. A run that only reads leaves them too.

### When a run stops

| Where | What is there | The next OPEN |
| --- | --- | --- |
| Between two statements | Entries; data file in state A | applies the entries |
| In the middle of an entry | Half an entry at the end | cuts it off |
| After state B was written, before the data file is replaced | Data file in state A | applies the entries |
| After the data file is replaced, before the side file is removed | Data file in state B | applies nothing, begins again |
| In `begin_again`, after the entries were cut | Data file in state B by the old header | as before |
| CLOSE on a full disk | Entries; the status is that of the error | applies the entries |
| While it holds the gate, stopped but not ended | The gate stays taken | the others wait |

## Decisions

- **The lock is on a file beside the data, not on the data.** CLOSE puts a new file in the place of the old one, whose lock would be on a file without a name; on Windows a locked file can be neither read nor replaced.
- **A file with several names is written where it is.** A new file in its place would belong to one name, and the others would keep the old records. What is longer than the old content is written first, so that a full disk leaves the file as it was.
- **A complete copy is on the disk before the first old byte is changed** (`in_place.rs`, `InPlace` in `KeyedFile.java`), for a file with several names and for one in a folder closed to the run. It is written as `<name>.<process>.new` and renamed to `<name>.<process>.whole` when it is complete, so a `.whole` is never a half one; in a closed folder it is `/var/tmp/cobaltite-<device>-<number>-<process>.whole`. `/var/tmp/cobaltite-<device>-<number>-unfinished` has its path for the other names. Only the user can read the copy. In `/var/tmp`, where everybody can make files, what has the name of the copy is removed and the copy is made as a new file only, so no link is followed; if the name cannot be had, there is no copy and a warning. The copy goes when the file is written.
- **OPEN is refused in every mode and dialect while such a copy differs from the file**; one with the same content is removed. The copy is not put over the file by itself: something else can have written the file since. If the note in `/var/tmp`, or the copy it names, is from a user who is neither that of the run, root nor the owner of the data file, the OPEN is refused too, as the copy can be genuine, but the message names that user and tells to ask first. A copy beside a file with several names is trusted by its folder. The note is read only if it is a file, without following a link. A run which is writing now is waited for, up to 5 seconds, and a file with several names is read again if it was written meanwhile.
- **A mark of another run that cannot be opened is told** (`no lock can be had at`), and the OPEN goes on. If the own mark cannot be made, those of others are looked at all the same.
- **`fcntl` locks of the open file (OFD) in Rust.** Java has only `fcntl` locks, which do not see those of `flock`. OFD locks belong to the open file and not to the process.
- **Java keeps one channel for each path** (`TAKEN`, `JOINED`) and never opens a lock file a second time: closing any descriptor of a file frees all `fcntl` locks of the process on it.
- **Shared relative and indexed files keep changes as entries, not in the data file.** Each run has its own copy in memory; two that wrote it at CLOSE would lose each other's changes.
- **The state of the data file is written before the file is replaced**, and `begin_again` cuts the entries before it writes the header. In both cases the other order would let the next OPEN apply entries twice.
- **All gates of a run are taken in the order of the bytes of their paths** (`Held::turns`). Two runs that have a file open by two hard links would otherwise wait for each other.
- **The gate of OPEN has a limit, the gate of the records has none.** Without the first a run still never opens beside one it may not be with, as the mark is made before the look; two that come at the same moment can both fail. Without the second a statement could work on half a change.
- **A run that cannot have the locks goes on with a warning** when nobody else can lose something by it, and is refused when it would replace records beside another run. A program that has the file for itself does not have to end for that.
- **A reader is not told that no lock can be had beside the file.** It undoes nothing of what others write. A later OPEN that writes is still told. Of a file with several names a reader without its mark is told: a run that writes by another name then gets 00 and not 9/065.
- **Every dialect looks for changes beside the file.** Otherwise it would read old records with status 00.
- **LOCKING IS EXCLUSIVE and NO LOCKING of the directive MS are for no other**, as LOCK MODE IS EXCLUSIVE, also with INPUT: "open to one run unit only" (HRLHLHPDF61F), and INPUT can be overridden "only to Exclusive" (HRLHLHPDF61FU904). The lowering gives such a file, or such an OPEN, `NoOther`, so that run, compiled programs and Java have nothing of their own to decide. A line sequential file keeps what its mode says, as that page has no override for it. A sequential file without the clause has the table too; the page of MS calls EXCLUSIVE its default, the other page gives INPUT no lock, and which of them holds is not settled ([evidence](../docs/evidence/micro-focus.md#ms-locking-exclusive-input)).
- **COBOL 3.2 and Object COBOL 4.1** look at other runs, but on UNIX not at the files of their own run unit (UFI024).

## Refusals

| What | Where | Code |
| --- | --- | --- |
| EXTEND of a relative or indexed file, or OUTPUT, with SHARING beside a file the table lets go with it | OPEN | UFI025 |
| SHARING without LOCK MODE on I-O beside another run or file | OPEN | UFI033 |
| Two files of one run unit in COBOL 3.2 and Object COBOL 4.1 | OPEN | UFI024 |
| It is not known whether the lock is still there: IGNORE LOCK, a failed statement, UNLOCK of another SELECT | the statement that reaches the record | UFI034, UFI035, UFI036 |
| RELATIVE KEY after READ NEXT with 9/068 | the next use of the item ([unknown contents](unknown-contents.md#relative-key-after-a-locked-record)) | UFI037 |
| The record was deleted by another file after the READ | REWRITE, DELETE | UFI028 |
| Two runs that describe the records differently, SORT USING or GIVING beside I-O, EXTERNAL programs that differ, also in whether the file is for no other | OPEN, or the CALL that brings the differing program | none (not yet) |
| Changes beside the file: of a later version, for a program that cannot apply them, of another description, not matching the data file, damaged, not readable for this user | OPEN; if they get damaged while the file is open, the next statement | none |
| The side file with changes that are not in the data file was removed by something else, and the run becomes a user again | OPEN | none |
| The same, another run has made a new one, and the run that changed records is no user | CLOSE: status 30 and a warning, the data file stays | none |
| I-O beside another run when the record locks cannot be had | OPEN | none |
| ISO 1985: a relative or indexed file which another run has open, unless both read | OPEN, also of SORT and MERGE | none |
| GnuCOBOL: a relative or indexed file which the run has open with another record length, but for OUTPUT beside INPUT | OPEN, also of SORT and MERGE | none |

## Known limits

- Other dialects:
  - Sequential files of GnuCOBOL take no lock, while cobc has 61 for them as for relative ones: not yet.
  - A file has no record of its keys: of two SELECTs with different keys the second has 39, also where the first is the wrong one; one alone is opened as it is, also after the run made the file by the other one.
  - A file which is open alone is not compared with the length by which it was made, as it does not tell it: not yet. So it is for G as soon as F is closed.
    - Indexed, records of one length: a longer and a shorter record get 00 where the length divides the size of the file (3 records of 8 opened with 12, 2 of 12 opened with 8). READ gives parts of records, and a REWRITE spoils the file. Else 39.
    - Relative: a longer record gets 00 where the file has one record, and a REWRITE leaves a file which the right description cannot open. A shorter one gets 39 where the records are as long as the longest.
  - Two SELECTs of a relative file with the same longest record, one with records of one length and one with several: 00, where the Programming Guide 6.5, p. 207, and XVII-75 have 39. So it is for the shortest record of ISO 1985 (XVII-75) in both organizations. The file is the same for both, and nothing is lost.
  - A file with `ORDERS` which another run made by a SELECT whose alternate keys are in another order: records with equal values come in the wrong order among themselves.
  - One run which opens an indexed or relative file by two hard links where the system does not tell which file a name leads to (some drives of a network) has two stores, and the last CLOSE wins. On Windows CLOSE gives the name a new file, so the other name keeps the old records after it.
  - Where a lock cannot be changed without giving it back (Windows, and Java everywhere), another run can take the file in the moment in which `Alone` weakens it. The one which only reads goes on with the records which it has, which can be old then. The run opens the file no more, in any mode (61, 93, 9/065 or the message), until that one is closed, whether the other run still has it or not; so no old record is written over a new one.
  - In Java `isWithOthers` gives the lock of an own mark back for a moment to ask whether another run has it too. If that run closes its file in just that moment, it removes the mark, and a third run which comes by another hard link does not find this reader until the file is closed.
  - Windows has not been tried: the test for it (`an_open_beside_another_run_ends_soon_on_windows`) runs on GitHub only.
  - A file which may only be read has 61 in GnuCOBOL while another run has it, where cobc has 37 for I-O.
  - SHAREOPTIONS 2 to 4 and DISP cannot be told: nothing in a description of the input names them.
- Hard links between runs: a link which is made while a run has the file open is not found until the next OPEN, and neither are the changes which a killed run left beside another name (`Differs` then refuses the file by that name). On Windows hard links are not found between runs, and CLOSE gives the name a new file, as Java does not tell the number of a file there. Two runs which share a sequential file by different names do not see the locks of each other for records.
- `/var/tmp` is not the same folder for runs in different containers, for services with `PrivateTmp`, and for hosts which share a file by NFS (the number of the device differs there too). Such runs do not find each other by different names of a file. A copy beside the file is found by its own name all the same.
- Systems which clear `/var/tmp` by age take the copy of a file in a closed folder and the note away (systemd-tmpfiles: 30 days). The file with parts of both contents is opened then.
- Another user can block the OPEN of a file by a note with its number in `/var/tmp`.
- If no copy or note can be made in `/var/tmp`, and for a closed folder on Windows, the file is written where it is without one, with a warning.
- A sequential program which opens a relative or indexed file does not look for the copy. A copy left for a file which was deleted can meet a new file with the same number: the OPEN is refused and names the copy, which can be deleted.
- More than 128 runs with the same doubt on one record: the statement fails with status 30.
- Two runs that wait for each other's records hang, as the manual says of RETRYLOCK.
- Programs that are not ours read the state before the last CLOSE while a relative or indexed file is shared.
- UNIX systems without OFD locks, other than Linux, Android and those of Apple, have the lock for the file but none for records.
- File systems of a network have not been tested.
- On Windows Java gets no number of a file from the system (`fileKey` is null). It finds whether the side file is still the one it has open by a lock of its own on one byte, which the JVM refuses on the same file through a second channel (`isTheOpenOne`). The time a file was made does not tell it: Windows gives a new file the time of one with the same name removed shortly before. On a drive of a network which gives all files one number the data file seems to have the lock too: then it is not known which file it is, and CLOSE goes by the state of the data file, as `run` does.
