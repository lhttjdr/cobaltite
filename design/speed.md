# Speed measured in the task

## 1. Purpose and limits

`tools/dev/speed.sh <worktree> [<base>]` tells whether the last commit of a task made the main operations slower, by counting instructions: it builds the commit and its base on a machine of the pool and compares the instructions which valgrind (Callgrind) counts for check, analyze, a program with `run`, a compiled program and a Java program. It is a maintainer's tool of the work ledger; what a maintainer reads is the header of `tools/dev/speed.sh` and the docstring of `tools/dev/speed.py`.

- Dialects: the measured sources are Micro Focus only (`--dialect MF`; check uses fixed format, the loop programs free format). Nothing is measured for another dialect.
- No manual page decides any number here; the rows, the two bounds and the settings are ours, chosen because a slowdown which a task brings must be seen before its delivery.
- Wall time counts only as a limit: the remote run on the pool machine (the two builds and the rows) is cut at 600 s (step 5, SPD-045); the comparison itself is instruction counts. It leaves to others: memory, the cost of one test, the starting and ending of pool machines (`tools/dev/pool-run.sh` and the PM do that), the corpus of programs of `three_ways`.

Cases: [cases/speed.tsv](cases/speed.tsv).

Interfaces changed: none. A new tool, its unit test and the `=speed` line of `tools/dev/tests-for.tsv`; no crate, guide page, JSON format or compatibility row changes.

## 2. Parts

| File | What it is |
| --- | --- |
| `tools/dev/speed.sh` | The command: checks the worktree and the bound, settles the base and the log file, builds both sides on a pool machine through `pool-run.sh` under `timeout --kill-after=30 600`, runs `speed.py` there, writes the log and maps the exit status |
| `tools/dev/speed.py` | The rules and the measurement: the `=speed` paths and the base (`--needed`), whether a log stands (`--log`), the bound (`--bound`), the 12 rows and their commands, Callgrind counts, the output lines, function attribution |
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
| `SPEED_ROWS` | Passed by `speed.sh` as words to `speed.py`: only rows whose way or name equals one of the words (one row's pair contains a word) are measured; empty is all rows; words which match no row are refused as not measured (SPD-043) |
| `SPEED_MACHINE` | The machine named to `pool-run.sh`; set, `POOL_THIS=1` makes `pool-run.sh` insist on it; unset, `pool-run.sh` gets `any`. `pool-run.sh` runs with `TMPDIR` removed |
| `SPEED_LOG` | The log file; empty or unset, the log is `<first worktree of git worktree list>/.claude/ledger/selfcheck/T####-logs/speed.log`, where `T####` is the task number found in the worktree's folder name or its branch name |
| `SPEED_BOUND` | The bound in percent: unset or empty is `2` (a task), `5` is the bound of a delivery; a value is kept only when it is a finite number of at least 0, as the exact value of its text (`0`, `2`, `2.5`, `2.01`, `5`); any other value (`abc`, `nan`, `inf`, `-inf`, `-5`) is `SPEED: not measured, SPEED_BOUND <value> is no finite number >= 0` on stderr and exit 2 before the log folder and the pool call (SPD-046). It is passed in the command sent to `pool-run.sh` as `SPEED_BOUND='<value>'` (empty when unset), since ssh forwards no other variable |

The log file, written by `speed.sh`:

```
== speed of <tip> against <base>
# <YYYY-MM-DD HH:MM>, <subject of the tip cut to 120 characters>
<output of pool-run.sh: built in N s, rows, where, measured in N s, SPEED: ..., and its stderr>
# <seconds> s with the wait for a place, exit <exit status of pool-run.sh>
```

The first line and the `SPEED: ` line are what `log_says` reads; the status on the last line is that of `pool-run.sh`, 124 or 137 when `timeout` stopped the remote script (SPD-045). `speed.sh` writes the lines into `<log>.new` and moves it to `<log>`, then shows the log on stdout with lines starting `pool-run: sccache` left out.

Exit status:

| Status | Meaning |
| --- | --- |
| 0 | no row is OVER and none is missing (`SPEED: within <limit> %, <N> rows`, N at least 1) |
| 1 | at least one row is OVER and none is missing (`SPEED: over the <limit> % bound: <rows>`) |
| 2 | not measured: a row is missing, a selection matches no row, the log has no `SPEED: ` line, the build failed, valgrind is missing, the remote run was cut at 600 s, or a misuse was refused before a run |

## 4. Steps

1. **Arguments and worktree.** `speed.sh` takes one or two arguments; otherwise it prints its header lines 2 to 13 (12 lines, the leading `#` and the optional space after it removed, as the `sed` of its first command prints them) on stderr and exits 2. It finds the top of the git worktree of `<worktree>`; a path which is not a folder inside a git worktree (missing, or outside git) prints `speed: <worktree> is no worktree of git` on stderr and exits 2, before git status, before the log folder is made and before any pool call (SPD-041).
2. **The last commit only.** If `git status --porcelain -- crates apps vendor Cargo.toml Cargo.lock` has lines, it prints `speed: the last commit is measured, and these are not in it: commit first` and the first five lines, and exits 2. Uncommitted files anywhere else do not stop it.
3. **The base.** `tip` is `HEAD`. With `<base>`, it must be a commit which is an ancestor of the tip and not the tip; without, `speed.py --needed HEAD` gives the nearest commit of `main` or a branch `batch<digits>` which the tip has as a proper merge-base (the one with the fewest commits to the tip; a delivery which already contains the tip leaves `main`). A base which is not an ancestor or is the tip exits 2 with the messages of section 6. When `speed.py --needed` knows no base it exits 2 with its own message (`speed.py: no base is known for HEAD: name it` on stderr); `speed.sh` turns that status into the refusal of section 6 (`speed: no base is known for <tip10>: name it`). Any other failure of `speed.py --needed` (e.g. its `tests-for.tsv` missing, ending with Python's traceback and status 1) is not a missing base: `speed.sh` prints what it wrote on stderr, then `speed: not measured: speed.py --needed failed, status <status>`, and exits 2, before the log folder and before any pool call (SPD-047).
4. **The log file and the bound.** Unless `SPEED_LOG` is given, a task number `T####` must be in the worktree's folder name or branch name; else `speed: no task in the name of <name>: SPEED_LOG=<file>` and exit 2. Then `speed.py --bound` checks `SPEED_BOUND` with the one `bound()` function the measurement also uses: unset or empty is 2; a value which is a finite number of at least 0 (`0`, `2`, `2.5`, `2.01`, `5`) is kept; any other value (`abc`, `nan`, `inf`, `-inf`, `-5`) prints `SPEED: not measured, SPEED_BOUND <value> is no finite number >= 0` on stderr and exits 2 before the folder of the log is made and before any pool call (SPD-046). The folder of the log is made.
5. **On the pool machine.** One call of `pool-run.sh` sends the worktree and runs the remote script under `timeout --kill-after=30 600 bash -c <script>` (GNU coreutils). The 600 s cover the remote script on the machine: the valgrind install if the machine lacks it, the two builds and `speed.py` with all rows; the wait for a place in `pool-run.sh` and its transfer of the worktree are not counted (SPD-045). On TERM the EXIT trap of the script (`clean`) removes the worktrees; `timeout` ends the remote command with 124, or 137 when its `--kill-after` had to send KILL. The script adds two detached worktrees, `$HOME/t/speed/old` at the base and `$HOME/t/speed/new` at the tip, and builds both in parallel with `CARGO_TARGET_DIR=$HOME/t/speed/out-old` and `out-new`: `cargo build --locked -p cobaltite-cli -p cobaltite-native`. `cobaltite` and `libcobaltite_native.a` are copied to `$HOME/t/speed/bin/old` and `bin/new`; the two folders and the two binary folders have the same path length (the length alone moves a compiled row by about 5 %). A build which fails prints `SPEED: not measured, old|new (<commit>) does not build:`, its `^error` lines with 5 after (at most 30 lines), and ends with exit status 2. valgrind is installed if the machine lacks it (also `~/vg/usr/bin/valgrind` is accepted, with `VALGRIND_LIB`).
6. **The measurement.** The remote command runs `speed.py <old folder> <new folder> $ROWS` with `SPEED_BOUND` set from the caller (empty when unset). `speed.py` first requires valgrind (`Measured.__init__`; SPD-024), then `told()` calls `bound()` (SPD-046). `told()` selects the rows: with `SPEED_ROWS` words which match no row it measures none and returns `not measured: no row matches <words>` with status 2 (SPD-043); otherwise it measures the selected rows with at most `max(2, cores // 3)` row-sides at once, each in a fresh folder.
7. **Judging a row.** `percent = 100 * (new / old - 1)`. `bound` is the exact rational of the bound's text (`Fraction`: `2.01` is 201/100). A row is `OVER` when it is more than the bound over the base (`100 * (new - old) > bound * old`, exact), `less` when it is more than the bound below (`100 * (new - old) < -bound * old`), otherwise neither; `less` is never a failure. Exactly the bound is within and not `less`, for every accepted bound (SPD-012). A new side with no count is `NOT MEASURED` and goes into the missing list; an old side with no count prints `the base does not do it` and is not a failure. The lines are printed as the rows finish.
8. **Where a row grew.** For the first at most three `OVER` rows which are not `java`, the row is counted again on each side with `--callgrind-out-file=<profile>`; `callgrind_annotate --threshold=100` gives the functions, and the top ten positive differences of a function's own instructions are printed in millions. Java has none: its program is data of the JVM.
9. **The end.** `speed.py` prints `measured in <seconds> s` and one `SPEED: ` line: `not measured: ...` (status 2) when any row is missing or the selection matched no row, else `over the <bound> % bound: <title> <percent:+.1f> %, ...` (status 1) when any row is OVER, else `within <bound> %, <N> rows` (status 0, `N` the number of selected rows, at least 1). `speed.sh` writes the log with the status of `pool-run.sh` in its trailer; when that status is 124 or 137 it prints `speed: not measured: the measurement did not end within 600 s` on stderr and exits 2 (SPD-045); otherwise it maps a status above 2 to 2 and exits 2 when the log has no `SPEED: ` line.
10. **Afterwards.** `speed.py --bound` checks `SPEED_BOUND`; `speed.py --needed <commit> [<base>]` prints the base and the touched files which need a measurement; `speed.py --log <log> <commit>` says whether the log stands; `tests-for.py` names `tools/dev/speed.sh` in its plan for such a change; `gate.py speed_open` refuses the unit hand-over until a log which stands is in `selfcheck/T####-logs/speed.log`.

## 5. Decisions

- **Instruction counts, not time.** Callgrind counts the same number each time, whatever runs beside it; wall time on a shared machine does not. Ruled out: wall clock, `perf` (not always enabled on the pool).
- **Both sides built and copied at paths of one length.** The binary path length alone changes a compiled row by about 5 %, which is the whole delivery bound.
- **Java with `-Xint`, serial GC, no perf data, no shared data and `--smc-check=all-non-file`.** The count is of the code which Cobaltite wrote, not of what the JIT makes of it; the Java rounds are smaller where a round is expensive (MEMORY 30).
- **The two bounds are ours:** more than 2 % is OVER for a task, more than 5 % for a delivery (`SPEED_BOUND=5`). The comparison is exact: `100 * (new - old)` against `bound * old`, where `bound` is the exact rational of the bound's text, not a binary float, so exactly the bound is within and not `less` for every accepted bound (at 2.01 %, 10000 to 10201 is within and 10000 to 10202 is OVER; SPD-012).
- **A bound is a finite number of at least 0.** One reader, `number(text)` in `speed.py`, returns `Fraction(text)` (the exact value of the text) when `float(text)` is finite and not negative and `None` otherwise; `bound()` asks it for `SPEED_BOUND` and `log_says` asks it for the `<limit>` of a SPEED line. `nan`, `inf`, `-inf` and negative values are refused like a non-number (SPD-046): under `nan` or `inf` no row would be OVER or less, and a negative bound would mark rows OVER which grew not at all. Zero is kept: every growth is OVER and no growth is within.
- **A missing new count is not measured (exit 2), and it wins over OVER.** A measurement which did not compare all rows says nothing about the rows which did run. A base which does not do a row (its compile or translation fails, or no count) is not a slowdown: the row is skipped as `the base does not do it`.
- **The base is where the work began:** the nearest commit of `main` or a delivery `batch<digits>`; a joined delivery leaves `main`. An explicit base overrides it.
- **`=speed` names beginnings of paths, and `-` beginnings of file names which no row reaches.** A file reached is one under one of the beginnings, whose name after the beginning (lowercase, without a leading `cobol`) does not start with a `-` name. So `crates/cobaltite-java/src/CobolSql.java` and `crates/cobaltite-ir/src/sql.rs` need no measurement: SQL statements are not in any row; sources under `tests/` of the same crates and crates outside the list need none either.
- **A log stands for a commit only when** its header names a known commit, the commit asked about is a known commit, no `=speed` path changed between that commit and the commit asked about, and its `SPEED: ` line is `within <limit> %, <N> rows` with `<limit>` a finite number of at least 0 (read by `number()`, as the bound is) and N at least 1. Over, not measured, no end, missing, an unknown commit (in the header or asked about), 0 rows and a limit which is no finite number of at least 0 do not stand (SPD-036, SPD-042, SPD-044).
- **A selection which matches no row is not measured**, not "within 0 rows": a table of 0 rows says nothing about the code, so `told()` returns not measured (exit 2) and `log_says` refuses such a line (SPD-043, SPD-044).
- **The 10-minute limit is the remote run, not the queue.** `timeout --kill-after=30 600` around the remote script cuts the valgrind install, the two builds and the rows; the wait for a place in `pool-run.sh` is the pool's and is not counted (step 5, SPD-045). A cut run ends 124 (137 when KILL was needed), keeps what was printed and the trailer in the log, and `speed.sh` prints `speed: not measured: the measurement did not end within 600 s` on stderr and exits 2.
- **Every refusal comes before the work it guards.** The worktree path and `SPEED_BOUND` (a non-number, `nan`, `inf`, `-inf` or a negative value) are checked by `speed.sh` before a folder is made or anything is sent to the pool; inside `speed.py` valgrind is required before `told()` reads the bound; a selection of no row measures no row.
- **Output compared is the exit status and stdout** with the row folder removed; stderr is not part of `(another output)`.
- **`SPEED_BOUND` travels in the remote command**, like `BASE`, `TIP` and `ROWS` (`SPEED_BOUND='<value>'`, empty when unset; its value was checked by `--bound`): ssh forwards no other variable, so a delivery's 5 % would not otherwise reach the measurement.
- **Log path and task number.** The log goes to the main checkout's `selfcheck/T####-logs/speed.log`, where the gate reads it; `SPEED_LOG` overrides it.

## 6. Refusals

All of these stop before anything is sent to a pool machine or written to the log, with exit status 2 (see the rows in [cases/speed.tsv](cases/speed.tsv)):

| Where | Situation | Words on stderr |
| --- | --- | --- |
| `speed.sh` | argument count not 1 or 2 | its header lines 2 to 13 (12 lines, usage) |
| `speed.sh` | `<worktree>` is not a folder inside a git worktree | `speed: <worktree> is no worktree of git` |
| `speed.sh` | uncommitted changes in crates, apps, vendor, Cargo.toml or Cargo.lock | `speed: the last commit is measured, and these are not in it: commit first` and the first five lines of git status |
| `speed.sh` | base not a commit, or not an ancestor of the tip | `speed: the base <base> is no commit before <tip10>` |
| `speed.sh` | base is the tip | `speed: the base is the commit itself: name the one on which the work began` |
| `speed.sh` | no base can be found for the tip | `speed: no base is known for <tip10>: name it` |
| `speed.sh` -> `speed.py --needed` | no base can be found for `HEAD` | `speed.py --needed` prints `speed.py: no base is known for HEAD: name it` and exits 2; `speed.sh` prints the row above and exits 2 |
| `speed.sh` -> `speed.py --needed` | `speed.py --needed` fails for another reason (e.g. `tests-for.tsv` missing) | its stderr (the traceback), then `speed: not measured: speed.py --needed failed, status <status>` (SPD-047) |
| `speed.sh` | no task number in the worktree name or branch, and no `SPEED_LOG` | `speed: no task in the name of <name>: SPEED_LOG=<file>` |
| `speed.sh` -> `speed.py --bound` | `SPEED_BOUND` set and not a finite number of at least 0 (`abc`, `nan`, `inf`, `-inf`, `-5`) | `SPEED: not measured, SPEED_BOUND <value> is no finite number >= 0` |

`<tip10>` is the first 10 characters of the full hash of `HEAD`; `<base>` is the full commit hash when the argument names a commit and the argument as given when it does not; `<name>` is the basename of the argument as given; `<value>` is `SPEED_BOUND` as given.

After the run, not measured (exit 2, with the log written): a row in missing (`SPEED: not measured: ...`); a selection matching no row (`SPEED: not measured: no row matches <words>`, no row measured, `<words>` the `SPEED_ROWS` words joined by one space); no `SPEED: ` line in the log; a build which failed (`SPEED: not measured, old|new (<commit>) does not build:`); no valgrind (`SPEED: not measured, there is no valgrind on this machine` on stderr); the remote run cut at 600 s (`speed: not measured: the measurement did not end within 600 s` on stderr; pool-run status 124 or 137, recorded in the log's trailer); `pool-run.sh` ending with a status above 2. `speed.py --needed` prints `speed.py: no base is known for <commit>: name it` on stderr and exits 2 (`<commit>` the argument as given, e.g. `HEAD`), a status of its own so that `speed.sh` tells a missing base from a failure of the tool (`speed.py --needed failed, status <status>`, exit 2; SPD-047); `speed.py --bound` prints `SPEED: not measured, SPEED_BOUND <value> is no finite number >= 0` on stderr and exits 2.

`speed.py --log <log> <commit>` prints its reason on stdout and exits 1 when the log does not stand: `<path> is missing`; `<path> has no result: the measurement did not come to its end` (no header or no SPEED line); `<path> is of <commit10>, and the commit is not known changed since` (the header's commit is not in the repository); `<path>: the commit <commit> is not known` (the commit asked about is not in the repository, `<commit>` the argument as given; SPD-042); `<path> is of <commit10>, and <file> changed since` (<file> the first touched file in git diff order); `<path>: <SPEED line text>` (over, not measured, within with 0 rows, or within with a limit which is no finite number of at least 0, e.g. `within nan %, 12 rows`; SPD-044). When it stands, it prints `the log stands for it` and exits 0.

## 7. Known limits

- **The measurement has not yet run on a pool machine** (the single machine is busy with a delivery): the instruction counts of the 12 rows, the wall time (about 5 minutes behind the wait for a place; the cut at 600 s is SPD-045), the sensitivity of the Java rows to a Java runtime change under `-Xint`, the effect of path length, and the validation against known slow and fixed branches are not measured yet. Row SPD-040 stands `no-test`.
- `gate.py speed_open` on the main checkout asks `speed.needed(branch)`; for a branch which git does not know, `needed` returns no base and no files, so the gate asks for no log.
- Java rows have no function attribution: the program is data of the JVM.
- A base which does not run a row (compile or translation fails, or Callgrind prints no count) prints `the base does not do it` and is not told apart from a crash of the base; the row is counted in `<N> rows` and fails nothing.
- `analyze` writes its output into `out` of the row's fresh folder; the `check` rows print their remarks on stdout, which are part of the compared output.
- A row whose old count is 0 is not guarded against division by zero (a real run under Callgrind is never 0 instructions).
