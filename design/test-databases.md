# Databases of the Oracle tests

## Purpose and limits

The suites of tests which need an Oracle database each get pluggable databases (PDB) of their own, for the time of one run. So no suite meets the tables of another, and several runs use one pair of services at once.

- For the tests only. Programs of users connect where their description says.
- One machine: the services are containers on the machine of the run.
- Not for other databases of tests (ODBC, MQ), nor for programs run by hand, which use FREEPDB1.

How to call the scripts is in [docs/using/input/databases.md](../docs/using/input/databases.md) and at the head of each script. The cases are in [cases/test-databases.tsv](cases/test-databases.tsv).

## Parts

| File | What it does |
| --- | --- |
| `tools/oracle-db.sh` | Starts the container of a character set, or uses the one which runs; makes the users of the tests in FREEPDB1; gives its connect string |
| `tools/oracle-pdb.sh` | `create` and `drop`: the PDBs of one run in one container; `lost`: drops those of runs which are gone; `users`: the users of the tests |
| `tools/oracle-test.sh` | One run: starts the containers, makes the PDBs, runs the four suites one after another, drops the PDBs |
| `tools/oracle-pdb-test.sh` | Tests the two scripts above with a container which runs, and a `cargo` which tests nothing |

The tests themselves know nothing of this: they read COBALTITE_ORACLE and COBALTITE_ORACLE_JA16SJIS. The split full merge test shares out the tests of `tests/oracle.rs` over machines; each share is a suite with PDBs of its own, made by `tools/oracle-pdb.sh` too. The machine with the first share also runs `tools/oracle-pdb-test.sh` for both containers, beside the suites.

| Suite | Container in AL32UTF8 | Container in JA16SJIS |
| --- | --- | --- |
| `plsql` | yes | yes |
| `oracle` | yes | yes |
| `sjis` | no | yes |
| `settings` | yes | no |

## Data and states

**Name.** `CBL_R<pid>_<start>_<suite>`, in capitals: the process of the run and its start in clock ticks since the machine started (field 22 of `/proc/<pid>/stat`), both in hexadecimal. The two together are one process and no other, also when a process id is used again.

**Whose it is.** A PDB belongs to a run which lives if a process with that id and that start exists. Otherwise it is lost. Nothing else is recorded, so nothing can be out of date. A PDB whose name has another form is no run's and stays.

**What is in it.** A copy of PDB$SEED with a tablespace USERS, and what `users` makes:

- COBALTITE, with the roles of the container's own user (DB_DEVELOPER_ROLE in AL32UTF8; CONNECT, RESOURCE and the CREATE rights in JA16SJIS), and CREATE ANY DIRECTORY;
- SCOTT, without tables: the test of the samples makes them from the guide;
- CBL_PLAIN, which can only log on and make packages: its schema gets objects which hide those of SYS;
- the directory object CBL_LOB_DIR on a folder of the container, which the tests only read.

**Locks**, both `flock`, on the machine of the containers:

| File | Held by | While |
| --- | --- | --- |
| `/tmp/<container>.lock` | `oracle-db.sh` | the container is built, started and set up |
| `/tmp/cobaltite-oracle-pdb-<container>.lock` | `create`, `drop`, `lost` | PDBs are made or dropped; not while tests run, and not while `create` waits for places |
| the same | `oracle-db.sh` | it sets PROCESSES: from before the lost PDBs are dropped until the instance takes a CONNECT again |

`oracle-db.sh` takes the second while it holds the first, only when it sets PROCESSES, so that no run makes a PDB between the look at the PDBs and the stop of the instance; `lost <container> held` leaves the lock to its caller. Nobody takes the first while holding the second, and `create` holds the lock of one container only. The files are opened to read: Linux lets nobody open a file of another user in `/tmp` to write, and all users of the machine need the same lock.

## Steps

`create`:

1. Take the lock. Drop the lost PDBs.
2. Compare the free places (MAX_PDBS less the PDBs there) with those the run needs. If too few: release the lock, wait 10 seconds, begin again. After COBALTITE_ORACLE_PDB_WAIT minutes: name the PDBs which are there and fail.
3. For each suite: CREATE PLUGGABLE DATABASE from the seed, OPEN, `users`, ALTER SYSTEM REGISTER. Release the lock.
4. Wait until each takes a CONNECT through the listener, and print `<suite> <connect string>`.

Before each database and in each round of waiting `create` asks whether its run lives, and ends if not; at SIGTERM it ends after the statement which runs. A failure in the middle ends `create` with 1. What was made stays until the run calls `drop`, or until the next `create` finds its process gone.

`oracle-test.sh` sets its EXIT trap before it calls `create` for the two containers at once. The trap ends a `create` which still runs, waits for it, and drops the PDBs of the run, whether the databases were made, a suite failed or a signal came. A failed suite does not stop the others; the exit is 1 at the end. After `kill -9` no trap runs, and the next run cleans up.

## Decisions

- **A PDB for each suite, not for each case.** Making one takes 8 seconds, and there are thousands of cases. Within a suite the tests keep to their own tables, as `tests/oracle.rs` checks.
- **From PDB$SEED, not from a template.** A clone of a prepared PDB took as long (5 seconds to create, 3 to open), and the template would take a place and need care of its own.
- **Not from FREEPDB1.** It has what earlier runs and people left there.
- **All PDBs of a run in a container or none.** Two runs which each have half of theirs would wait for each other.
- **The process in the name, not a lock file or a table.** The kernel knows which processes live; a descriptor held for the run would be inherited by the compile server which cargo starts, and outlive the run.
- **12 tests at once in a suite, 6 programs at once in a test.** The two multiply, and most of `tests/oracle.rs` starts a `javac` and a `java` for each program: with one thread for each core and 16 programs, a run had some 100 `javac` at once. Suites which run side by side share the 12.
- **PROCESSES is not raised while a run has PDBs there or a user of the tests is connected**, as that starts the instance again. `oracle-db.sh` fails with the names instead, also of a PDB which is not open. Those of lost runs it drops first.
- **A container of one run has a port which Docker chooses.** The one which stays, or that of another run, may have 1521.

## Refusals

| Where | Message |
| --- | --- |
| `oracle-pdb.sh create` | `<container> has no place for <n> databases, only for <m> (MAX_PDBS); there are: …` |
| `oracle-pdb.sh create`, `drop` | `there is no process <pid>` |
| `oracle-pdb.sh create` | `the run <pid> has ended: no databases for it` |
| `oracle-test.sh` | `COBALTITE_ORACLE_SUITES: there is no suite <name>`; `COBALTITE_ORACLE_SUITES names no suite` |
| `oracle-db.sh` | `PROCESSES of <container> is <n>, not <m>, and it cannot start again while tests use …` |
| `oracle-db.sh`, `oracle-pdb.sh` | `the lock <file> cannot be read` |
| `oracle-db.sh` | `<container> has no port` |
| `oracle-db.sh` | `the databases of lost runs in <container> were not dropped` |

## Known limits

- The first PDB on a machine whose disk is a new copy of an image takes 34 seconds in AL32UTF8 and 130 in JA16SJIS, as PDB$SEED is read from the image's store then.
- A run which gets SIGTERM ends after the suite which runs, as bash waits for `cargo` first.
- Whether the process of a run lives is asked on the machine of the containers. A run on another machine needs a process there which stands for it: not yet, as port 1521 is closed between the machines of the pool.
- `oracle-db.sh` sees a run on FREEPDB1 only while it has a session there. A run which uses FREEPDB1 between two of its programs does not stop the instance from starting again.
- TDB-22, TDB-33, TDB-34 and TDB-38 set PROCESSES or the owner of a lock, so `oracle-pdb-test.sh` has them only for the slot merge, and that is started by hand: the full merge test runs the script for the slot task.
