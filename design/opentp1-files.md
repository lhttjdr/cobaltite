# Files of a run with OpenTP1

How `cobaltite run` keeps the files of an OpenTP1 run right between its processes and beside other runs. What a user sees is in [the guide](../docs/using/input/README.md#opentp1); the cases are in [opentp1-files-between-runs.tsv](cases/opentp1-files-between-runs.tsv), [mf-record-locks-between-processes.tsv](cases/mf-record-locks-between-processes.tsv) and, for the lock itself, [mf-run-locks.tsv](cases/mf-run-locks.tsv).

## Purpose and limits

- DAM files and TAM tables, by CBLDCDAM and CBLDCTAM, and the files of COBOL which client and service programs open.
- `cobaltite run`, and compiled programs for the single-process base (S1) of [opentp1.md](opentp1.md#compiled-programs-the-single-process-base-s1): a description with no `dam`/`tam` file starts compiled, but no host file is opened or changed in S1; a description with a `[[opentp1.dam]]` or `[[opentp1.tam]]` entry is refused before a compiled program starts (S2). Java refuses every `[opentp1]`.

## Parts

| Part | What |
| --- | --- |
| `crates/cobaltite-description/src/opentp1/data.rs` | `Files`: tables, changes and locks of one run; `Call::has_file`: other runs; `Change`: a commit |
| `crates/cobaltite-runtime/src/one_path.rs` | `Apart`: the lock on a file which is not opened by COBOL; `Holder::unit`: which process opened a file |
| `crates/cobaltite-runtime/src/record_locks.rs` | `enter_run_unit`, and the run unit of each lock |
| `crates/cobaltite-runtime/src/run_lock.rs` | `RunLock`: the lock of the operating system on an empty file beside the data, for files of COBOL too |
| `crates/cobaltite-interp/src/opentp1.rs`, `files.rs` | changes the run unit around a service program; `not_open_elsewhere` before an OPEN |

## Data and states

- **DAM and TAM.** A table is in memory from the start of the run, a DAM block is read at each READ. Changes wait in `changed_blocks` and `changed_records` for the commit; blocks of a file which is not recoverable go to it at once.
- **Between runs**, for each file: not used; read (shared `<name>.cobaltite-lock`, with the mark `<name>.cobaltite-reads`); updated (the same lock, alone). It only gets stronger, and ends with the run.
- **Files of COBOL.** All processes of a run are on one thread, so the lists of open files and of locks in the runtime have those of all processes. Each entry has the number of its run unit: 0 for the run itself, then the service groups.

## Steps

1. At the start every table and DAM file is checked. A table which cannot be right while another run has it is left for step 2.
2. The first call which uses the data of a file takes the lock, then reads the table again if the file has something else, or counts the blocks of a DAM file. A block number is checked only after that. STAT counts the blocks without a lock. The first call which locks for updates makes the lock one for this run alone, and then reads the table or counts the blocks again. Both come before anything is changed. READ, REWT and WRIT of a DAM file take the lock as soon as the block numbers are read, so before 01606 for a block behind the end, 01600 outside a transaction, 01604, 01605, 01641, and 01611 of WRIT: beside a run which updates such a call is refused and has no status code. Only the codes before that come first: 01603, 01609, 01606 for a range which is none, and 01611 of READ and REWT. For OPEN of a whole DAM file and for a TAM table all codes of the arguments come first.
3. A commit prepares all files: opens those changed in place and notes the old bytes; writes `.new` for a table which loses records, and makes a copy of the old one, `.old`, which gets that name once it is whole. Both have the permissions of the table before a record is in them. Then it changes them one by one. After a failure it goes back in the other order.
4. At a normal end the open transaction is committed first, and the locks go after that.

## Decisions

- **Refuse, and give no status code**: 01602 and 01736 tell of a lock inside one OpenTP1 system; no page has two systems with one file. The lock is for the whole file, so a status would come where OpenTP1 gives none.
- **No waiting** but for about 0.2 s, in which others look at the lock: so two runs which take two files in opposite orders cannot hang.
- **A lock is given back by a call**, not by closing its file alone. On Linux it belongs to the open file, and a process which another thread of the program starts has that file too until its own program is loaded: the lock would last as long, and the last CLOSE would leave its mark behind.
- **Until the end of the run**, not of the transaction: the table in memory stays right without reading it at each transaction.
- **A copy of the old table on the disk**, made before anything is changed: a full disk cannot keep it from being put back. A hard link would change with the table if the run were killed and a later commit wrote in place.
- **Each process is a run unit** (PCBL0114, (9)). UNLOCK, COMMIT and ROLLBACK are told for the locks of the run unit (HRLHLHPDFC0A, HRLHLHPDF808, HRLHLHPDFB06), so they leave those of other processes.

## Refusals

- Any use beside a run which updates, and an update beside a run which reads: at the call, in `Call::has_file`.
- A READ which waits for a lock of another process: at the READ. The text of the runtime names a file of the run unit; the interpreter puts the process in its place (`told_of_lock`), where the lock found last belongs to one. The runtime itself names another run.
- The points UFI028, UFI033, UFI034, UFI035 and UFI037 as inside a run unit; UFI036 only inside one process.

## Known limits

- Programs of other dialects which open such a file in another run take no lock.
- Hard links are two files between runs, as the lock goes by the name.
- Where no lock can be made beside the data the run goes on; an update gives a warning.
- Where the system cannot change a lock without giving it back (not Linux or macOS), another run can come between the first READ and the first update; the update finds what it wrote, and what was read before is old.
- No locks for records with SORT USING.
