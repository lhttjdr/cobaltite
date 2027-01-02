# The three ways compared

## 1. Purpose and limits

A COBOL program can run with `cobaltite run`, compiled with `cobaltite compile`, and as Java with `cobaltite java`. The test `three_ways` runs the programs of the repository in all three and compares what can be seen. It needs no expected results: `run` is what the other two are compared with, so an error which all three share is not found here. The case tables of the areas are for that. The cases of the comparison itself: [three-ways.tsv](cases/three-ways.tsv).

It takes all dialects which the tests name. It leaves to other tests:

- NIST: `apps/cobaltite-cli/tests/nist.rs` compares its reports.
- Programs with EXEC SQL, CICS or DL/I, which need a description of the input: `compile.rs`, `cics.rs`, `sql.rs` of cobaltite-java.
- What an option of a command changes, other than the dialect.

## 2. Parts

| File in `apps/cobaltite-cli/tests/` | What it has |
| --- | --- |
| `three_ways.rs` | The test, the choice of programs, the worker processes, the check of the tables |
| `three_ways/corpus.rs` | Finds the programs in the text of the tests |
| `three_ways/ways.rs` | Runs one program in the three ways, in process and with the real commands |
| `three_ways/selection.rs` | Which programs `COBALTITE_THREE_WAYS` names |
| `three_ways/results.rs`, `three_ways/results.tsv` | What `run` did with each program when the list was made (section 5) |
| `three_ways/generated.rs` | Statements times kinds of operands, from a fixed seed; and the statements which read a number, with one that was never set, or has letters, spaces or LOW-VALUES; and the probe for places and bytes ([checks-of-operations.md](checks-of-operations.md), section 7) |
| `three_ways/not_yet.tsv` | What compiled programs and Java refuse and `run` does, with the reason |
| `three_ways/messages.tsv` | Messages whose words are not the same where all else is, with the reason; a way with ` (not MF)` behind it has its line only for programs of other dialects than Micro Focus; `(none)` in the column of the way's part means the way says nothing there |
| `three_ways/differences.tsv` | Programs which do not do the same, with the cause |

## 3. Data

- A program is its sources (the first one is started) and a dialect. Where the first one is called by another one, one which nobody calls is put before it: `run` starts the first source, and Java has a `main` only for a program which no other one calls (`the_program_which_nobody_calls_starts`). Its id is `<file>::<test>#<hash>`, the hash being of the dialect and the sources: a changed program is a new one, and a moved line is not.
- Many programs of the tests are one line, and Micro Focus refuses a line of free format with more than 256 bytes (HRLHLHINTR01U008). The ways get those programs with their lines parted at spaces outside literals (`short_lines::parted`), so a position in a message is that of the parted text. The id and the key in `results.tsv` stay those of the text in the test. Programs of tests with `hrlhlhintr01u008` in their name, which are about the length, are not parted; in the other dialects nothing is.
- An outcome has what differs for each way, the refusals of each way, and why the program was left out, if it was. What differs is one of: `status`, `out`, `errors`, `files` or several of them (`java status+out`), `panics`, `no end`, `not made`, `not made in time`, `java takes what run refuses`; and of `run` itself `run panics`, `run no end`, `run not the same twice`. A `java` whose note says that no class has a main is a refusal of Java: its classes are compiled, nothing is started, and `not_yet.tsv` has the words (`a_class_which_cannot_start_is_not_yet` of three_ways.rs).
- A line of `not_yet.tsv` has the way, a part of the message, the reason. It can have the number of its programs, which a run of all programs then checks; no line has it, as each new test would change it.
- A line of `differences.tsv` has what differs, an id, the cause; the id can end with `*`. It is for just that difference: one which comes later, such as a panic, is a new one.

## 4. Steps

1. Every `tests/*.rs` of all crates is read as Rust. Each test is followed with the values which its text gives: literals, `format!`, functions and constants of the file, closures, loops over lists. A text with a PROGRAM-ID which leaves the file as an argument is a program; a list of them is one program with several sources. The dialects are those named on the way, and IBM where there is none. The `.cbl` files in folders of tests come next to them, with the dialect of their `.args`. The same sources in the same dialect run once.
2. Up to 16 workers (`COBALTITE_TEST_JOBS` sets another number, up to that of the processors) load the grammars once. A worker has one program at a time, whichever way it runs, and stays on one processor with all it starts, so 16 programs run at once in all, and other work on the machine goes on. It reads a program as the commands do, forks for `run`, compiles with `clang -O0`, translates to Java, compiles that in a JVM which stays, and starts a JVM for the program, so that its exit status is the real one. Each way has a folder of its own, and the same standard input.
3. The output, the messages, the exit status and the files of the folder are compared: the messages by lines, the others byte for byte. Where something differs, `run` is started again; a program which is not the same twice is a difference of `run`.
4. What differs, and what stopped a worker or took more than 20 seconds there, is run with the three real commands, and those decide, also whether a way refuses. A few programs go there always, so that a worker which does something else than the commands is seen.
5. The generated programs: each snippet is only read first, to know which ways take it. Snippets which the same ways take are put together, 20 in a source. Those of a source with a difference, or which does not come to its end, or which a way refuses that takes each of them, run alone.
6. The tables are checked: a refusal, message or difference without a line fails the test. So does a line of `differences.tsv` whose program ran and does not differ so, and in a run of all programs each line which nothing needs and each wrong number in `not_yet.tsv`.
7. The numbers of programs run, refused and not compared are written to `target/tmp/three-ways-summary.txt`, with the names of those of each kind which is lost. The test shows the numbers and the path, also when it passes and without `--nocapture`.

By default one program in 100 runs, chosen by the hash of its id. That takes about 45 seconds on a machine with 32 cores, 16 programs at once; all programs take about 10 minutes. `COBALTITE_GOLDEN=full` runs all.

**`COBALTITE_THREE_WAYS=<name>,…` runs only what it names**, for work on a change. The folders before a name can be left out:

| Name | Programs |
| --- | --- |
| `compile.rs`, `giving-part-type-mf.cbl`, `call_cases.txt` | those of the file |
| `compile.rs::locks_in_compiled_programs` | those of the test; with `*` at the end, of all tests which begin so |
| `compile.rs::locks_in_compiled_programs#38e79c9d` | that one, as the messages of the test name it |
| `generated::MF accept*` | generated ones |
| `NUM-024` | the case of a table in `design/cases`: its program in a file of cases, which is each `.txt` beside the tests that has one, and those of the tests which its row names |
| any other text | those whose name or source has it |

- A name for which there is no program fails, before anything runs. A test without a program, and a case which needs options, files or a description of the input, is only told, unless nothing else is selected.
- With `COBALTITE_GOLDEN=full` a selection fails, so a full test is never a part.
- Lines of `differences.tsv` are judged for the selected programs only, those of the other two tables not at all.
- The programs of the case tables run only when they are selected, as their own tests run them in the three ways. What that test knows is no finding and needs no line in `not_yet.tsv` or `differences.tsv`:
  - a way which the case marks (`java no`), and the words of messages;
  - `status stops` with words behind `--- told` and nothing behind `--- out`, where `run` too ends with an error and shows nothing: `compile` or `java` can refuse then what `run` finds when it starts, with another status. If `run` shows something, or a way executes the program, that is still wrong;
  - `java stops` and `compiled stops`: the other status, output, messages and files of that way, as `run` can write a file behind the place where it stops; with `run stops` those of both others. A refusal, a panic, no end, or another output with the same status is still wrong; but where the case has `status stops` too, both ends have one status, and another output is that of a way which stops earlier. The own test of the case compares what is shown before the stop with the beginning of `--- out` (`not_yet/mod.rs`), or with `--- java out` in the cases of the library routines. It compares files only in `directive_cases.txt`, those which the case names behind `--- wrote`: other files of a way which stops are compared by nobody.

  A case which says `yes` and differs is wrong. So is one which says that `run` executes its program, where `run` refuses it, or shows nothing and ends with an error although the case has an output or the status 0: nothing would be compared.
- A case of a table runs with the rules of its own test (`rules_of` in `three_ways/selection.rs`): addresses of 4 bytes for those of `call_cases.rs`, what RM/COBOL leaves to a user for files, and no rule file for those of `arithmetic_cases.rs` and `data_cases.rs`. One which needs a level, a release, a platform, an encoding, options or other files is only told. The test `results_of_run` (section 5) gives all programs of a dialect the same rules.
- The last line says `<n> of <m> programs, not a whole run`.

## 5. Whose result a change altered

The test `results_of_run` runs all programs only with `run` and tells each one whose result is not that of `three_ways/results.tsv`. So a change for one dialect which alters another is seen, whoever thought of it.

- **Which programs**: those of the tests, the generated ones each alone, and those of the case tables, each once for each dialect.
- **The result** is the exit status and six hexadecimal digits each for the output, the messages and the files, or `refused` with those of the messages, `panics`, `no-end`. The key is the hash in the id of the program: a changed program is a new one, and only told as new.
- **The same on each day and machine**: the clock of the program stands at 2024-12-25 13:14:15, which is also the date of compilation, and the names of folders are taken out. A program which came to no end, or only once of two times, runs once more before it is told, as that can be the load of the machine.
- **A program which is not the same twice** is told as changed and keeps its old line, as a defect can have made it so. Only a line `varies - - - <why>`, written by hand, says that it may; then it is not compared. How many do so is in the summary, and a new program which varies gets no line.
- **A program which does not run any more**, as the rules of its dialect do not load, is told as changed. The programs left out are counted by reason and dialect.
- **What is gone from the list** is told by test, with what is new there: `other texts`, `FEWER` or `LOST`. The tests of the commit which has the list are read for that, not run. All lines are in `target/tmp/run-results-by-test.txt`.
- **When**: with `COBALTITE_RUN_RESULTS=1`, which takes about 100 seconds for all programs, or for a part (`COBALTITE_THREE_WAYS`); and in the full test. `tools/dev/precheck.sh` runs it, always as a whole, where a file changed on which `run` depends: not for Java, the native back end, lint, graph and the applications.
- **Not in it**: programs with EXEC SQL, CICS or DL/I. What a change does to them only their own tests see. Nor cases of the tables which need options, files or a description of the input, nor a test whose program is not in its text: the summary of `three_ways` names these tests.

### What fails

The test itself does not, as a change can be meant. `tools/dev/precheck.py results <base>`, a step of `precheck.sh`, reads what the test wrote and fails

- unless each change is told by a commit since the one which made the list, in a line `Changed-results: <name>, …: <why, or the page of the guide>`. A name is whole: a dialect with all its versions (`MF`) or one version, a file, or a test, with or without the folders before it. **A dialect alone in a commit before the branch covers no change of the branch**: where nothing else tells a program, `precheck.sh` runs the test on the base too (some minutes more, only then), and a program which had the same result there is not of the branch. Without that run such programs count as untold.
- for a line without a reason in a commit of the branch. One of an earlier commit cannot be corrected any more, and counts.
- when the test did not come to its end, or ran a part.
- when a commit of the branch makes the list anew, as it would tell nobody then. Only with the option `--batch` is the commit of a batch taken: it changes nothing but the list and has the line `Results-of-batch: <batch>`. It is always shown. A branch takes a list back with `git checkout <base> -- <list>`; what it told before still counts.
- for a line `varies` added since the base, unless a commit of the branch tells it: `Changed-results: <key of the line>: <why>`. It is always shown, as the program is not compared any more.

`precheck.py text` fails for the last two as well, without a run.

What is told is shown with its commit. Below a dialect, and below a name which only a commit before the branch told, stand the programs: they can have changed again.

### The batch

Two branches can change together what neither does alone. So the merged tree is judged before the list is replaced, with `main` or whatever the batch was cut from as its base:

```
COBALTITE_RUN_RESULTS=1 cargo test --locked -p cobaltite-cli --test three_ways results_of_run -- --exact --nocapture > results.log 2>&1
python3 tools/dev/precheck.py results main < results.log
```

The full test has run the first command already; what it wrote for `three_ways` serves the second one, which needs no cargo. What it names is a defect of the merge, or is told in a further commit.

Branches from before this check have no lines `Changed-results:`, so what they meant comes out as untold. For a batch with such branches:

1. `precheck.py results main --old-branches` only shows the untold changes. It still fails for a run without its end or of a part, a line without a reason, and a list or a line `varies` which a branch made.
2. Read what it shows program by program, and give each change to the task which made it. One which belongs to none is a defect of the merge.
3. Tell them in one commit, by file or test and with the reason. A dialect alone (`MF`) would cover also what nobody looked at.
4. Run `precheck.py results main` without the option. It has to pass before the list is replaced.

If code is corrected after the full test, `results_of_run` runs again and is judged again, and the list comes from that run. When it passes and the full test is green, the new list, `target/tmp/run-results.tsv` of that test, is committed; `--batch` is given to a check of the tree from then on:

```
cp <target>/tmp/run-results.tsv apps/cobaltite-cli/tests/three_ways/results.tsv
git commit -m "Results of run after batch <n>" -m "Results-of-batch: <n>" -- apps/cobaltite-cli/tests/three_ways/results.tsv
```

Commits of a branch from before the list count after its merge. If two sides have made the list, either is taken and it is made anew.

## 6. Decisions

- Programs are found in the text of the tests, not registered: a list would lack the programs of the next test.
- Workers, not the commands: the grammars take about three quarters of the time of a command.
- The note on rules which are only assumed is not compared: `compile` and `cobaltite java` tell it when they translate, not when the program runs.
- A difference is never in `not_yet.tsv`. `differences.tsv` is a list of defects, but for the lines which say that it is none.
- A cause which begins with `sometimes: ` is for two processes whose order nobody decides, or for a program which shows the time; such a line stays when nothing differs.
- A panic, a signal and a stack without room are a difference in each way, also when all three have them. They are told by the words of Rust and of the JVM, as a COBOL program can end with any status.
- Only what is known before a program runs leaves it out: EXEC SQL, CICS or DL/I, and versions whose storage rules are not known. All else needs a line.
- An end of `cobaltite compile` or `cobaltite java` with the status 1 is a refusal, whatever its words, and one without a message is a difference.
- A position in a message of compiled programs or Java is that of `run` or missing. Another one is a difference.
- A process ends with the thread which started it (`PR_SET_PDEATHSIG`), and a program and what it starts have 60 seconds of a processor at most (`RLIMIT_CPU`): an interrupted run leaves no program without an end. A run holds a lock in its folder; the next run removes the folders whose lock is free.

## 7. Refusals

None of its own. A program which `run` refuses before it starts is only asked whether Java takes it: that is a difference.

## 8. Known limits

- Programs whose file is a pipe to a command: the command runs beside the program, so what they show can differ from one run to the next. They run, but only a panic, no end or a program which is not made fails for them; they are counted. The tests of pipes have their expected results.
- A test whose programs come from what the text does not tell (a file read at run time, a value from another crate) gives none. A test which goes beyond the limit of steps gives those found until then. Both are counted and named in the summary, the first together with the tests which have no COBOL program.
- A program which is not the same twice, as it shows the time, is not compared further: what else it shows is unchecked in compiled programs and Java.
- A program which has no end in `run` (`run no end`) is neither compiled nor translated to Java.
- A line of `not_yet.tsv` with few words, such as that for `SORT`, takes a new refusal with the same words without telling it. `refused.tsv` of a run has the numbers.
- A refusal which only a source of 20 snippets has is not told; its snippets are compared alone.
- Versions of a dialect whose storage rules are not known are left out, and counted.
- `results.tsv` tells that a result is another one, not what it was: the older commit has to be run for that. It has only what a program of the tests does, in the terms of `run`; what differs in another way is in `three_ways`.
- Linux only, as the workers fork.
