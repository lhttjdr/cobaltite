# Speed measured in the task

## 1. Purpose and limits

`tools/dev/speed.sh <worktree> [<base>]` tells whether the last commit of a task made the main operations slower, by counting instructions: it builds the commit and its base on a machine of the pool and compares the instructions which valgrind (Callgrind) counts for check, analyze, a program with `run`, a compiled program and a Java program. It is a maintainer's tool of the work ledger; what a maintainer reads is the header of `tools/dev/speed.sh` and the docstring of `tools/dev/speed.py`.

- Dialects: the measured sources are Micro Focus only (`--dialect MF`; check uses fixed format, the loop programs free format). Nothing is measured for another dialect.
- No manual page decides any number here; the rows, the two bounds and the settings are ours, chosen because a slowdown which a task brings must be seen before its delivery.
- It leaves to others: wall-clock time and memory, the cost of one test, the starting and ending of pool machines (`tools/dev/pool-run.sh` and the PM do that), the corpus of programs of `three_ways`.

Cases: [cases/speed.tsv](cases/speed.tsv).

Interfaces changed: none. A new tool, its unit test and the `=speed` line of `tools/dev/tests-for.tsv`; no crate, guide page, JSON format or compatibility row changes.

## 2. Parts

| File | What it is |
| --- | --- |
| `tools/dev/speed.sh` | The command: checks the worktree, settles the base and the log file, builds both sides on a pool machine through `pool-run.sh`, runs `speed.py` there, writes the log and maps the exit status |
| `tools/dev/speed.py` | The rules and the measurement: the `=speed` paths and the base (`--needed`), whether a log stands (`--log`), the 12 rows and their commands, Callgrind counts, the bound, the output lines, function attribution |
| `tools/dev/speed_test.py` | Unit tests of `speed.py` (paths, base, log, bounds, profile) and of `speed.sh`'s checks and log (with a stub `pool-run.sh`); run by `tools/dev/precheck.sh` |
| `tools/dev/tests-for.tsv` | Its line `=speed` names the beginnings of the sources which can make check, analyze, a program or Java slower, and with `-` the beginnings of file names which no row reaches |
| `tools/dev/tests-for.py` | `Sources` skips lines starting with `=`; when a changed file is a `=speed` path, the plan names `tools/dev/speed.sh <worktree>`; it also takes the changed rows of a `*_cases.json` for the test of its table |
| `tools/dev/precheck.sh` | Runs `speed_test.py` with the other script tests of the rules step |
| `.claude/ledger/gate.py`: `speed_open` | On a unit hand-over, a branch whose change touches a `=speed` path needs `selfcheck/T####-logs/speed.log` which stands for it; it is read at the ledger path in the main checkout, not in a task branch |
| `tools/dev/pool-run.sh` | Sends the worktree to a machine of the pool and runs the command there (only used by `speed.sh`) |

## 3. Data and states

The 12 rows, in the order `rows()` gives them:

| Way | Name | Program | Command (in a fresh folder under a temporary folder) |
| --- | --- | --- | --- |
| `check` | `BIG` | `big(1200)`: 500 names `N0..N499`, 1200 blocks of MOVE, IF with ADD, DISPLAY | `cobaltite check --dialect MF --format FIXED p.cbl` |
| `check` | `MIXED` | `mixed(60)`: 60 groups with REDEFINES, COMP-3, COMP and a table, 60 paragraphs of arithmetic, conditions, STRING, INSPECT, EVALUATE, PERFORM | same |
| `analyze` | `both` | `src/big.cbl` = `big(300)`, `src/mixed.cbl` = `mixed(25)`, `cobaltite.toml` with `[project] name = "p"`, `sources = ["src"]`, `[source] format = "fixed"`, `dialect = "mf"` | `cobaltite analyze --compress none --project . -o out` |
| `run`, `compiled`, `java` | `MOVES` | moves of table items, COMP-5, COMP-3 and a reference-modified move | `cobaltite run --dialect MF --format FREE p.cbl`; compiled and Java below |
| `run`, `compiled`, `java` | `MEMORY` | `CBL_ALLOC_MEM` and a LINKAGE table over the pointer, last element never set (unknown bytes) | same |
| `run`, `compiled`, `java` | `WORK` | arithmetic, conditions, STRING, INSPECT, SEARCH of a table, EVALUATE, a paragraph, CALL to a contained program | same |

- Every generated line of `big` and `mixed` is at most 72 columns (fixed format). The loop programs are free format.
- Rounds in the loop programs replace `@N@`: `MOVES` 150 (run and compiled) and 150 (Java); `MEMORY` 150 and 30; `WORK` 2000 and 2000. Java has its own count because one round of Java needs more instructions than one round of the interpreter.
- A `compiled` row first runs `cobaltite compile --dialect MF --format FREE --clang <clang> --native-lib <folder>/libcobaltite_native.a -o program p.cbl`, then `./program`.
- A `java` row first runs `cobaltite java --classes --dialect MF --format FREE -o j p.cbl`, then `java -Xint -XX:+UseSerialGC -XX:-UsePerfData -Xshare:auto -cp j <Main>`, where `Main` is the class in `j` whose name equals the program's in any case. Callgrind gets `--smc-check=all-non-file` for a Java row.
- A compile or a Java translation which ends non-zero gives the row no count and keeps the last 300 characters of its output.

A measured row is counted with `valgrind --tool=callgrind --callgrind-out-file=<profile or /dev/null>` on its command, stdin from `/dev/null`, in a folder of its own. The count is the number `N` of `Collected : N` in valgrind's stderr. The output kept for comparison is `(exit status, stdout with the row folder removed)`; stderr is not compared.

Settings:

| Setting | Meaning |
| --- | --- |
| `SPEED_ROWS` | Passed by `speed.sh` as words to `speed.py`: only rows whose way or name equals one of the words (one row's pair contains a word) are measured; empty is all rows |
| `SPEED_MACHINE` | The machine named to `pool-run.sh`; set, `POOL_THIS=1` makes `pool-run.sh` insist on it; unset, `pool-run.sh` gets `any`. `pool-run.sh` runs with `TMPDIR` removed |
| `SPEED_LOG` | The log file; empty or unset, the log is `<first worktree of git worktree list>/.claude/ledger/selfcheck/T####-logs/speed.log`, where `T####` is the task number found in the worktree's folder name or its branch name |
| `SPEED_BOUND` | The bound in percent: unset or empty is `2` (a task), `5` is the bound of a delivery. It is passed in the command sent to `pool-run.sh`, since ssh forwards no other variable |

The log file, written by `speed.sh`:

```
== speed of <tip> against <base>
# <YYYY-MM-DD HH:MM>, <subject of the tip cut to 120 characters>
<output of pool-run.sh: built in N s, rows, where, measured in N s, SPEED: ..., and its stderr>
# <seconds> s with the wait for a place, exit <exit status of pool-run.sh>
```

The first line and the `SPEED: ` line are what `log_says` reads. `speed.sh` writes the lines into `<log>.new` and moves it to `<log>`, then shows the log on stdout with lines starting `pool-run: sccache` left out.

Exit status:

| Status | Meaning |
| --- | --- |
| 0 | no row is OVER and none is missing (`SPEED: within <limit> %, <N> rows`) |
| 1 | at least one row is OVER and none is missing (`SPEED: over the <limit> % bound: <rows>`) |
| 2 | not measured: a row is missing, the log has no `SPEED: ` line, the build failed, valgrind is missing, or a misuse was refused before a run |

## 4. Steps

1. **Arguments and worktree.** `speed.sh` takes one or two arguments; otherwise it prints its header lines 2 to 10 on stderr and exits 2. It finds the top of the git worktree of `<worktree>`.
2. **The last commit only.** If `git status --porcelain -- crates apps vendor Cargo.toml Cargo.lock` has lines, it prints `speed: the last commit is measured, and these are not in it: commit first` and the first five lines, and exits 2. Uncommitted files anywhere else do not stop it.
3. **The base.** `tip` is `HEAD`. With `<base>`, it must be a commit which is an ancestor of the tip and not the tip; without, `speed.py --needed HEAD` gives the nearest commit of `main` or a branch `batch<digits>` which the tip has as a proper merge-base (the one with the fewest commits to the tip; a delivery which already contains the tip leaves `main`). A base which is not an ancestor or is the tip exits 2 with the messages of section 6.
4. **The log file.** Unless `SPEED_LOG` is given, a task number `T####` must be in the worktree's folder name or branch name; else `speed: no task in the name of <name>: SPEED_LOG=<file>` and exit 2. The folder of the log is made.
5. **On the pool machine.** One call of `pool-run.sh` sends the worktree and runs the remote script. It adds two detached worktrees, `$HOME/t/speed/old` at the base and `$HOME/t/speed/new` at the tip, and builds both in parallel with `CARGO_TARGET_DIR=$HOME/t/speed/out-old` and `out-new`: `cargo build --locked -p cobaltite-cli -p cobaltite-native`. `cobaltite` and `libcobaltite_native.a` are copied to `$HOME/t/speed/bin/old` and `bin/new`; the two folders and the two binary folders have the same path length (the length alone moves a compiled row by about 5 %). A build which fails prints `SPEED: not measured, old|new (<commit>) does not build:`, its `^error` lines with 5 after (at most 30 lines), and ends with exit status 2. valgrind is installed if the machine lacks it (also `~/vg/usr/bin/valgrind` is accepted, with `VALGRIND_LIB`).
6. **The measurement.** The remote command runs `speed.py <old folder> <new folder> $ROWS` with `SPEED_BOUND` set from the caller. `speed.py` reads the bound, then requires valgrind, then measures the selected rows with at most `max(2, cores // 3)` row-sides at once, each in a fresh folder.
7. **Judging a row.** `percent = 100 * (new / old - 1)`. A row is `OVER` when it is more than the bound over the base (`100 * (new - old) > bound * old`, exact integers), `less` when it is more than the bound below (`100 * (new - old) < -bound * old`), otherwise neither; `less` is never a failure. A new side with no count is `NOT MEASURED` and goes into the missing list; an old side with no count prints `the base does not do it` and is not a failure. The lines are printed as the rows finish.
8. **Where a row grew.** For the first at most three `OVER` rows which are not `java`, the row is counted again on each side with `--callgrind-out-file=<profile>`; `callgrind_annotate --threshold=100` gives the functions, and the top ten positive differences of a function's own instructions are printed in millions. Java has none: its program is data of the JVM.
9. **The end.** `speed.py` prints `measured in <seconds> s` and one `SPEED: ` line: `not measured: ...` (status 2) when any row is missing, else `over the <bound> % bound: <title> <percent:+.1f> %, ...` (status 1) when any row is OVER, else `within <bound> %, <N> rows` (status 0, `N` is the number of selected rows). `speed.sh` writes the log, maps an exit status above 2 to 2, and exits 2 when the log has no `SPEED: ` line.
10. **Afterwards.** `speed.py --needed <commit> [<base>]` prints the base and the touched files which need a measurement; `speed.py --log <log> <commit>` says whether the log stands; `tests-for.py` names `tools/dev/speed.sh` in its plan for such a change; `gate.py speed_open` refuses the unit hand-over until a log which stands is in `selfcheck/T####-logs/speed.log`.

## 5. Decisions

- **Instruction counts, not time.** Callgrind counts the same number each time, whatever runs beside it; wall time on a shared machine does not. Ruled out: wall clock, `perf` (not always enabled on the pool).
- **Both sides built and copied at paths of one length.** The binary path length alone changes a compiled row by about 5 %, which is the whole delivery bound.
- **Java with `-Xint`, serial GC, no perf data, no shared data and `--smc-check=all-non-file`.** The count is of the code which Cobaltite wrote, not of what the JIT makes of it; the Java rounds are smaller where a round is expensive (MEMORY 30).
- **The two bounds are ours:** more than 2 % is OVER for a task, more than 5 % for a delivery (`SPEED_BOUND=5`). The comparison is exact: `100 * (new - old)` against `bound * old`, so exactly the bound is within and not `less`.
- **A missing new count is not measured (exit 2), and it wins over OVER.** A measurement which did not compare all rows says nothing about the rows which did run. A base which does not do a row (its compile or translation fails, or no count) is not a slowdown: the row is skipped as `the base does not do it`.
- **The base is where the work began:** the nearest commit of `main` or a delivery `batch<digits>`; a joined delivery leaves `main`. An explicit base overrides it.
- **`=speed` names beginnings of paths, and `-` beginnings of file names which no row reaches.** A file reached is one under one of the beginnings, whose name after the beginning (lowercase, without a leading `cobol`) does not start with a `-` name. So `crates/cobaltite-java/src/CobolSql.java` and `crates/cobaltite-ir/src/sql.rs` need no measurement: SQL statements are not in any row; sources under `tests/` of the same crates and crates outside the list need none either.
- **A log stands for a commit only when** its header names a known commit, no `=speed` path changed between that commit and the commit asked about, and its `SPEED: ` line starts with `within`. Over, not measured, no end, missing or unknown commit do not stand.
- **Output compared is the exit status and stdout** with the row folder removed; stderr is not part of `(another output)`.
- **`SPEED_BOUND` travels in the remote command**, like `BASE`, `TIP` and `ROWS`: ssh forwards no other variable, so a delivery's 5 % would not otherwise reach the measurement.
- **Log path and task number.** The log goes to the main checkout's `selfcheck/T####-logs/speed.log`, where the gate reads it; `SPEED_LOG` overrides it.

## 6. Refusals

All of these stop before anything is sent to a pool machine or written to the log, with exit status 2 (see the rows in [cases/speed.tsv](cases/speed.tsv)):

| Where | Situation | Words on stderr |
| --- | --- | --- |
| `speed.sh` | argument count not 1 or 2 | its header lines 2 to 10 (usage) |
| `speed.sh` | uncommitted changes in crates, apps, vendor, Cargo.toml or Cargo.lock | `speed: the last commit is measured, and these are not in it: commit first` and the first five lines of git status |
| `speed.sh` | base not a commit, or not an ancestor of the tip | `speed: the base <base> is no commit before <tip10>` |
| `speed.sh` | base is the tip | `speed: the base is the commit itself: name the one on which the work began` |
| `speed.sh` | no base can be found for the tip | `speed: no base is known for <tip>: name it` |
| `speed.sh` | no task number in the worktree name or branch, and no `SPEED_LOG` | `speed: no task in the name of <name>: SPEED_LOG=<file>` |

After the run, not measured (exit 2, with the log written): a row in missing (`SPEED: not measured: ...`); no `SPEED: ` line in the log; a build which failed (`SPEED: not measured, old|new (<commit>) does not build:`); no valgrind (`SPEED: not measured, there is no valgrind on this machine`); `pool-run.sh` ending with a status above 2. `speed.py --needed` prints `speed.py: no base is known for <tip>: name it` and exits 1; `speed.py --log` prints its reason and exits 1 when the log does not stand.

## 7. Known limits

- **The measurement has not yet run on a pool machine** (the single machine is busy with a delivery): the instruction counts of the 12 rows, the wall time (about 5 minutes behind the wait for a place, at most 10), the sensitivity of the Java rows to a Java runtime change under `-Xint`, the effect of path length, and the validation against known slow and fixed branches are not measured yet. Row SPD-039 stands `no-test`.
- **Five defects of the code on the branch are rows with state `defect`:** the exact bound is compared in binary floating point (SPD-012), `SPEED_BOUND` is not passed to the remote measurement (SPD-013), no valgrind exits 1 (SPD-024), an unknown base ends with git's status 128 (SPD-028), and no base ends with status 1 (SPD-029). The rows state the rule; the code follows them.
- A path which is not a git worktree, or a `SPEED_BOUND` which is not a number, is not refused by the tool itself: git's or Python's own error and status come out.
- Java rows have no function attribution: the program is data of the JVM.
- A base which does not run a row (compile or translation fails, or Callgrind prints no count) prints `the base does not do it` and is not told apart from a crash of the base; the row is counted in `<N> rows` and fails nothing.
- `analyze` writes its output into `out` of the row's fresh folder; the `check` rows print their remarks on stdout, which are part of the compared output.
- A row whose old count is 0 is not guarded against division by zero (a real run under Callgrind is never 0 instructions).
