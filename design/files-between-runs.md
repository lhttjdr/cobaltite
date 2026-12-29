# Files which several runs have open

## Purpose and limits

Two processes that have one Micro Focus file open must not lose each other's records, and must see the status the manual gives: 9/065 for an OPEN that may not go together with another one, 9/068 for a record which another file connector has locked. The rule is the one between file connectors of any run unit (Sharing Mode, HRLHLHCPRO01U019; table of OPEN, HRLHLHPDFA07).

- Micro Focus only. Programs of other dialects take no lock. They only look, before each OPEN, whether changes of a Micro Focus run are still kept beside the file.
- Two files of one run unit follow the same rule. They are found in a list in memory, not by locks on the disk.
- Users read [the guide](../docs/using/input/README.md) and [the execution notes](../docs/dialects/compatibility/execution.md).
- Cases: [cases/files-between-runs.tsv](cases/files-between-runs.tsv).

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-runtime/src/one_path.rs` | `OnePath`: who may open a path (the table), marks, joining other runs. `Lease`, `Held`, `Elsewhere` |
| `crates/cobaltite-runtime/src/run_lock.rs` | `RunLock`: a lock of the operating system on an empty file beside the data; `replace`, which puts a new data file in place |
| `crates/cobaltite-runtime/src/run_records.rs` | `RunRecords`: gate, who is there, locks of records, and the changes (`Header`, `Entry`) in one side file |
| `crates/cobaltite-runtime/src/record_locks.rs` | `Table` of record locks inside a run, and the doubts (UFI034 to UFI036) |
| `crates/cobaltite-runtime/src/keyed.rs` | Relative and indexed files in memory: `Store` (records shared by the SELECTs of a run), `Ledger` (what this run knows of the side file) |
| `crates/cobaltite-runtime/src/files.rs` | Record sequential and line sequential files: reading and replacing under the gate |
| `crates/cobaltite-runtime/src/connection.rs` | `open_at`: the order of an OPEN |
| `crates/cobaltite-java/src/CobolFile.java`, `KeyedFile.java` | The same in Java (`RunLock`, `RunRecords`, `Ledger`), with the same names and the same bytes on the disk |

`run` and compiled programs use the Rust runtime, translated programs the Java one. A run of any of the three can stand beside a run of any other, so a change of a file name, a byte or the order of steps is made in both, in one commit.

## Data and states

### Files beside the data

All names are made from the resolved path of the data (`beside`): symbolic links and `..` lead to one lock, hard links do not.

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
- `cobrec2\n`: also the description of the records (kind, longest record, keys), two states of the data file (length and FNV-1a checksum), and then one entry for each WRITE, REWRITE or DELETE (kind, number, length, record, checksum).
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
- **`fcntl` locks of the open file (OFD) in Rust.** Java has only `fcntl` locks, which do not see those of `flock`. OFD locks belong to the open file and not to the process.
- **Java keeps one channel for each path** (`TAKEN`, `JOINED`) and never opens a lock file a second time: closing any descriptor of a file frees all `fcntl` locks of the process on it.
- **Shared relative and indexed files keep changes as entries, not in the data file.** Each run has its own copy in memory; two that wrote it at CLOSE would lose each other's changes.
- **The state of the data file is written before the file is replaced**, and `begin_again` cuts the entries before it writes the header. In both cases the other order would let the next OPEN apply entries twice.
- **All gates of a run are taken in the order of the bytes of their paths** (`Held::turns`). Two runs that have a file open by two hard links would otherwise wait for each other.
- **The gate of OPEN has a limit, the gate of the records has none.** Without the first a run still never opens beside one it may not be with, as the mark is made before the look; two that come at the same moment can both fail. Without the second a statement could work on half a change.
- **A run that cannot have the locks goes on with a warning** when nobody else can lose something by it, and is refused when it would replace records beside another run. A program that has the file for itself does not have to end for that.
- **A reader is not told that no lock can be had.** It undoes nothing of what others write. A later OPEN that writes is still told.
- **Every dialect looks for changes beside the file.** Otherwise it would read old records with status 00.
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
| Two runs that describe the records differently, SORT USING or GIVING beside I-O, EXTERNAL programs that differ | OPEN, or the CALL that brings the differing program | none (not yet) |
| Changes beside the file: of a later version, for a program that cannot apply them, of another description, not matching the data file, damaged, not readable for this user | OPEN; if they get damaged while the file is open, the next statement | none |
| The side file with changes that are not in the data file was removed by something else, and the run becomes a user again | OPEN | none |
| The same, another run has made a new one, and the run that changed records is no user | CLOSE: status 30 and a warning, the data file stays | none |
| I-O beside another run when the record locks cannot be had | OPEN | none |

## Known limits

- Two hard links to one relative or indexed file are two files between runs: neither keeps the other away, CLOSE gives the changed name a new file, and each name lacks the changes made by the other. The table of OPEN (HRLHLHPDFA07) is of the file, so this is a defect.
- More than 128 runs with the same doubt on one record: the statement fails with status 30.
- Two runs that wait for each other's records hang, as the manual says of RETRYLOCK.
- Programs that are not ours read the state before the last CLOSE while a relative or indexed file is shared.
- UNIX systems without OFD locks, other than Linux, Android and those of Apple, have the lock for the file but none for records.
- File systems of a network have not been tested.
- On Windows, Java does not tell files apart (`fileKey` is null there), so a CLOSE of a run that is no user finds a removed side file only by the `x`, or by the state of the data file.
