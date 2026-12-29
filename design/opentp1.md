# Hitachi OpenTP1

## Purpose and limits

A program that calls OpenTP1 (`CALL 'CBLDCRPC' USING ...`) runs without an OpenTP1 system: the description of the input says what is around the process, and the run does what the pages of the calls state.

- The page of each call is the specification: OpenTP1 Version 7 プログラム作成リファレンス COBOL言語編 3000-3-D55-A0 (`PCBL…`). Rules of transactions and locks are in the guide 3000-3-D51-A0 (`PROG…`), operands of the system definition in 3000-3-D52 (`DEFI…`), the commands in 3000-3-D53 (`OPER…`), MCF on TCP/IP in 3000-3-D70-50 (`TCPI…`).
- Every program and request code of the manual is in a list, executed or refused with its page. Nothing is unknown to the run.
- Only `cobaltite run` executes it. A compiled or translated program does not start with `[opentp1]` in its description.
- Without `[opentp1]` a call of these names is a call as any other. A program which `[[calls]]` of the description answers is not one of OpenTP1.
- Users read [the guide](../docs/using/input/README.md#opentp1) and [the points](../docs/unspecified-behaviour.md) `UTP001` to `UTP034`.
- Cases: [cases/opentp1.tsv](cases/opentp1.tsv).

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-description/src/opentp1.rs` | `OpenTp1` (the description), `PROGRAMS` and `REQUESTS` (every program and request code), `execute`, `Session` (one process), `Occupied`, RPC, `CBLDCTRN`, locks, message log, user journal |
| `…/opentp1/data.rs` | `CBLDCDAM` and `CBLDCTAM`: `FileServices` (description), `Files` (blocks, records, locks, changes), `Change` (the commit of one file) |
| `…/opentp1/mcf.rs` | `CBLDCMCF` on TCP/IP: `Mcf` (description), `McfSession`, `Serving` |
| `…/opentp1/tx.rs` | `TXBEGIN` and the other calls of TX |
| `…/opentp1/xatmi.rs` | `TPCALL`, `TPSVCSTART`, `TPRETURN`, and the services of XATMI |
| `crates/cobaltite-interp/src/opentp1.rs` | What needs the machine: processes (`Server`), executing service programs, the checks before the run, the end of the run |
| `crates/cobaltite-interp/src/files.rs` | OPEN of a file which another process of the run has open, or which is a DAM file or TAM table |
| `crates/cobaltite-rules/unspecified/opentp1.toml` | The points `UTP…` |
| `crates/cobaltite-native/src/described.rs`, `crates/cobaltite-java/src/CobolDescription.java` | The refusal of `[opentp1]` |

`cobaltite-description` does not know the machine. `execute` reads and sets the arguments through the trait `Arguments` and gives a `Next`; what needs a program to be executed is done by the interpreter, which then ends the call (`answered`, `xatmi::answered`, `main_loop_ended`).

## Data and states

### The process, `Session`

A run is one process. What its main program is follows from the description:

| Description | The run is | Its main loop |
| --- | --- | --- |
| Neither `requests` nor `mcf-messages` | A SUP, or a client | refused |
| `requests` | The process of an SPP | `CBLDCRSV('MAINLOOP')` executes the service programs of the requests |
| `mcf-messages` | The process of an MHP | `CBLDCMCF('MAINLOOP')` executes the service programs of the messages |

`requests` and `mcf-messages` together are refused, as one process is an SPP or an MHP (PCBL0029, PCBL0081).

| State | Set by | Then |
| --- | --- | --- |
| `NotOpened` | Start | Calls whose page has a status code for it give that; the others are UTP001 |
| `NotOpened`, but `open_called` | `CBLDCRPC('OPEN    ')` which failed | It was called: OPEN gives 00302, CLOSE 00000, everything else is UTP001 |
| `Opened` | OPEN with 00000 | |
| `Closed` | CLOSE with 00000 | Every call is UTP002, whatever its request code |

`main_loop`, `completed` (COMPLETE), `tx.used` and `trn_used` (TX and `CBLDCTRN` exclude each other) are set once and stay.

### Service groups

Each service group with a program is one more process, a `Server`: a `Machine` of its own, with its own storage, `EXTERNAL` records and files (PCBL0114 (9)). It is made at the first call and kept to the end of the run, so that storage stays from one service to the next (PCBL0030). Its main program is not executed, and a message says so. The DAM files and TAM tables are one for all processes.

There is one process for a group (`parallel_count` is 1 where nothing sets it, DEFI0133). `Occupied` says what keeps it:

- `chain`: a chained RPC (C = 4), until a synchronous CALL (C = 0) or the end of the transaction (PROG0043);
- `held`: a transaction, until it ends (PROG0062): after RPC without an answer, after a service with more than one branch of its own, or after a service that used DAM or TAM where its client is not known to be linked with it (PROG0063; `all-linked` says that it is).

A CALL which would need a second process is refused before the service is executed.

### Transactions

A transaction has a number of the run, `transaction`; each branch has a `branch_id`. `branch` says that this process is not the root.

- `CBLDCTRN` and TX share these fields, so that RPC, locks and files join a transaction of either.
- A service joins the transaction of its client unless 32 is added to data name C, or its group has `atomic-update = false`. While it is executed, the locks of the transaction are moved to its session, and back afterwards. The locks of a client which it does not join are `foreign`: it contends with them.
- `rollback_only` is set by the status codes of `ROLLS_BACK` (PCBL0114 (8)), by U-ROLL or TXROLLBACK of a branch, and by failures of XATMI. The commit of the root then gives 00902 or TX-ROLLBACK.
- `rollback_only` is what the branch itself did or was told: TXINFORM shows it. `others_roll_back` says that another branch made the transaction only roll back, which no page tells this one: `serve` sets it for a branch that begins later, `served` for one between that branch and the root. TXINFORM then is `UTP033`. The next CALL of a chained RPC is the same branch and keeps both.
- `is_mhp` says that a call comes from an MHP: from its service program, or from the main program of a run with `mcf-messages`. Of TX and TPCALL nothing is executed there. Each gives its status for a wrong context, but TXOPEN (`UTP025`) and TXBEGIN outside a transaction (`UTP032`). Where a level accepts `UTP032`, `in_mhp` has the transaction which TXBEGIN began, and the calls of TX in it are those of an SPP.
- `under_mhp` says whether the service program of an SPP is executed for the service program of an MHP, called by it or by another SPP below it: `called_by` sets it at each service. A main program of an MHP does not count, which can begin a transaction itself (PROG0112). There BEGIN, U-ROLL, TXBEGIN and TXROLLBACK are refused where they would do something (`UTP034`); a call which has a status in every SPP gives it.
- An MHP is the root of a transaction of its own for each message (`serve_mhp`; PROG0112).

### DAM files and TAM tables

A DAM file is a file of the host with its blocks one after another. A TAM table is one with its records one after another.

| `Files` has | Meaning |
| --- | --- |
| `blocks` | How many blocks each DAM file has. The blocks themselves stay on the disk |
| `tables` | The committed records of each TAM table, in the order of the file, with an index by key |
| `changed_blocks`, `changed_records` | What transactions changed and did not commit, with the owner. `None` is a deleted record |
| `locks` | By file, block, table or record: owners, and whether for update |
| `done`, `counts` | What an owner did last with a block (tables 4-1 and 4-3 of PROG0143 and PROG0147), and how many blocks count against `dam_update_block` |
| `opened` | Descriptors, with the transaction which opened a recoverable file |

To whom a lock belongs (`Owner`):

| Owner | For |
| --- | --- |
| Process | DAM files which are not recoverable |
| Branch | Recoverable DAM files (PROG0146) |
| Transaction | TAM tables (PROG0155), and DAM files with `dam-transaction-access = "global"` |

### MCF

`McfSession` has the state of `CBLDCMCF('OPEN    ')` and `('CLOSE   ')`, the messages that wait for the commit (`outgoing`), the temporary memory of each logical terminal (`temps`), and `Serving` for the message that is executed now.

| `Serving` | Set by | Effect |
| --- | --- | --- |
| `received` | RECEIVE of the first segment | The calls that need a message are possible |
| `at_end` | 71001 was given | The next RECEIVE gives 72000 |
| `committed` | COMMIT or `ROLLBACK('RTN ')` | No RECEIVE in this service any more |
| `replied` | REPLY | A response application without it is rolled back at its end |
| `temp_before` | Start of the service | `ROLLBACK('RTN ')` brings it back |

## Steps

### Before the run

1. The description is read and checked as a whole (`OpenTp1::read`): names, values, groups with one `atomic-update`, requests for one group.
2. The files are looked at (`Files::new`): they are there, no two entries have one file, the sizes fit, no key is there twice.
3. `refused_call` looks at the programs: EBCDIC data; service programs that are missing, with which the run starts, or that have the wrong parameters; EXEC SQL, EXEC CICS, EXEC DLI and the communication module with a service in another process; a CALL by a literal of a program of which nothing is executed.

If a step fails, nothing is executed.

### One call (`execute`)

The order matters: each step refuses or gives a status before a later one changes something.

1. The first parameter, with room for request and status code: else UTP004, UTP005.
2. After CLOSE: UTP002.
3. `CBLDCDAM` and `CBLDCTAM` go to `data::execute`: their request code is in the second parameter.
4. A request code which is none gives the status code of the page for that (`wrong_code`).
5. A request code of the list that is refused stops the run, with its page.
6. The number of parameters: UTP004.
7. A call which only the main program can make, from a service program: UTP007.
8. OPEN was not called: the status code of the page, or UTP001.
9. The call itself, whose items are checked before anything is set.

The calls of X/Open have no request code; `xopen` makes the same checks by the number of their areas.

### A CALL of a service

1. `rpc_call` checks the items, finds the service in the description and decides whether it joins the transaction. An answer or status of the description ends the call there.
2. For a program, `serve_elsewhere` refuses the group of the run itself and a process that is kept (`Occupied::keeps_from`).
3. `swap_world` gives the machine of the group what the run has only once: input, output, description, terminal, the list of servers, the user files. Which files the waiting processes have open goes along, so that an OPEN sees them.
4. `Session::serve` sets the branch, moves the locks, and `serve` lays out the four data areas (PCBL0030): input, its length, answer, its length. The answer is not set; a read of it before the program sets it is UTP010.
5. The program is executed until it comes back. STOP RUN is UTP006. A failure inside ends the whole run with its own position, not with a status code for the client.
6. `Session::served` refuses a transaction left open (UTP011) and gives locks and `rollback_only` back to the client. The world is swapped back.
7. `answered` sets answer, length and status; `Occupied::after` notes what keeps the process.

### The end of a transaction (`end_transaction`, `Files::ended`)

1. With EXEC SQL in the run it is refused before (`sql_keeps`), and the first change of a file is refused already at its call (`can_be_committed`).
2. If it commits and is not `rollback_only`, `Files::commit` writes the files.
3. Changes, locks, counts and files opened in the transaction go, whether it was written or not.
4. Locks of `CBLDCLCK` and chained RPCs end; the service groups that were kept are free.
5. The chained calls (C-COMMIT, TX-CHAINED) begin the next transaction.

`Files::commit` changes all files or none (PCBL0140, PCBL0144):

1. For each file a `Change` is prepared: `Parts` (blocks, changed and added records, with the bytes that are there now), or `Whole` for a table from which records were deleted (the new content is written beside the file). Every file is opened for writing here. If one cannot be, nothing is changed.
2. All changes are applied. If one fails, those before it, and what it did itself, are taken back: old bytes, old length, old file.
3. Only then the records in memory change.
4. A commit which fails ends the run. The message says that nothing was written, or which file could not be taken back.

### The end of the run

A transaction which is open at the end is committed (PROG0060), or rolled back if it can only be that. If the run fails, nothing is written.

### A message of an MHP

1. `serve_mhp` begins the transaction, `start_service` notes application, message and temporary memory.
2. The program is executed without parameters (PCBL0031).
3. `end_service`: a response application without REPLY is rolled back (PROG0104). The messages of SEND and REPLY go to the messages of the run only with a commit. The temporary memory of a continuation query response is deleted if the MHP ends without REPLY or its transaction rolls back at the end.

## Decisions

- **The description instead of a system.** What only the system knows (attribute of the transaction, operands, services that are not programs of the run) is asked for in `[opentp1]`. Where the program needs it and it is not told, the call is refused and names the key. Defaults are only those the manual states (`dam_update_block` 8, `jnl_max_datasize` 32000, `parallel_count` 1).
- **A rule without a status code is a point `UTP…`.** The pages state rules without telling what happens if they are broken. No source may be measured for OpenTP1, so every level refuses. Three have a recorded choice: UTP018, the order of a hash table, as the order of the keys finds each record once (PROG0153), and UTP032 and UTP034, calls which one page forbids where another allows them and tells what they do: they are executed as in an SPP.
- **A process is a machine of its own, not a thread.** Services run one after another, since the client waits for them. So a lock that another process has can never become free while a call waits for it: a call that waits (WAIT, or a DAM or TAM access that waits) is refused, one that does not gets its status code.
- **DAM blocks stay on the disk, TAM records are in memory.** A TAM call searches by key and order; a DAM call names its block. No other reason is recorded.
- **The commit prepares every file first.** A read-only file is the common failure, and it is found before anything has changed. There is no journal: a run that is killed between two files leaves the first one changed.
- **RPC without an answer is executed at once.** The page does not tell when the service runs. The process stays kept until the transaction ends, as its client cannot know that it is free (PROG0062).
- **The message log and the user journal go to the messages of the run**, at once. No rollback takes a journal record back, and nothing that a run executes reads the journal file (PCBL0063).
- **A program that fails in a service ends the run**, not with 00311 or 00317 for the client: the failure is one of the interpreter or of the program, and the developer has to see it.

## Refusals

| What | Where | Code |
| --- | --- | --- |
| `[opentp1]` with a compiled or translated program | Before the run | "not supported" |
| Mistakes in the description, files that do not fit | Reading, `Files::new` | input error |
| A program of which nothing is executed | Before the run by a literal, at the call by an identifier | its page |
| A refused request code | At the call | its page |
| Asynchronous RPC (C = 2), a group with a domain (256), more than 1 MB | `rpc_call` | "not supported" |
| A service that needs a second process of its group, or the group of the run itself | `serve_elsewhere` | "not supported" |
| End of a transaction, and a change that waits for one, with EXEC SQL in the run | `sql_keeps`, `can_be_committed` | "not supported" |
| `RETURNING` of a call | Before the call | UCA040 |
| A rule of a page without a status code | Where it is broken | `UTP001` to `UTP034` |
| SELECT of a DAM file or TAM table | OPEN | "not supported" |

At a refused call nothing of that call is done. What was done before it stays, but a transaction that is open then is not written.

## Known limits

- Compiled and translated programs: not yet. The machine of a service group exists only in the interpreter.
- Asynchronous RPC, conversational services, block access of DAM, IST, the timers and connections of MCF, protocols other than TCP/IP: not executed, listed in `PROGRAMS` and `REQUESTS`.
- Times are not observed: `TXSETTIMEOUT` keeps its value for `TXINFORM` only, and no lock times out.
- The level of a point is that of the first program of the run, not of the program that calls (row UNS-017 of [unspecified behaviour](unspecified-behaviour.md)).
- `ROLLBACK` of MCF with `RTRY` and `NRTN`: not executed, as the message would have to be scheduled again.

## To change something

- A request code that becomes executed: `REQUESTS`, the number of parameters in `execute`, the part itself, the list in the guide, and the test that drives every refused code.
- A new key of the description: `OpenTp1::read` or `FileServices::entry`, the guide in three languages, `the_description…`.
- A new state of a process: `Session`, and ask what `serve`, `served`, `end_transaction`, `mcf::commit`, `mcf::rollback` and `mcf::end_service` do with it. The last three end a transaction by themselves and do not go through `end_transaction`.
