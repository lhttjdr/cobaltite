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
| `three_ways/generated.rs` | Statements times kinds of operands, from a fixed seed |
| `three_ways/not_yet.tsv` | What compiled programs and Java refuse and `run` does, with the reason |
| `three_ways/messages.tsv` | Messages whose words are not the same where all else is, with the reason |
| `three_ways/differences.tsv` | Programs which do not do the same, with the cause |

## 3. Data

- A program is its sources (the first one is started) and a dialect. Its id is `<file>::<test>#<hash>`, the hash being of the dialect and the sources: a changed program is a new one, and a moved line is not.
- An outcome has what differs for each way, the refusals of each way, and why the program was left out, if it was.
- A line of `not_yet.tsv` has the way, a part of the message, the reason. A line of `differences.tsv` has the start of a difference (`java`, `compiled`, `java errors`), an id, the cause; the id can end with `*`.

## 4. Steps

1. Every `tests/*.rs` of all crates is read as Rust. Each test is followed with the values which its text gives: literals, `format!`, functions and constants of the file, closures, loops over lists. A text with a PROGRAM-ID which leaves the file as an argument is a program; a list of them is one program with several sources. The dialects are those named on the way, and IBM where there is none. The `.cbl` files in folders of tests come next to them, with the dialect of their `.args`. The same sources in the same dialect run once.
2. Up to 16 workers (`COBALTITE_TEST_JOBS` sets another number, up to that of the processors) load the grammars once. A worker has one program at a time, whichever way it runs, and stays on one processor with all it starts, so 16 programs run at once in all, and other work on the machine goes on. It reads a program as the commands do, forks for `run`, compiles with `clang -O0`, translates to Java, compiles that in a JVM which stays, and starts a JVM for the program, so that its exit status is the real one. Each way has a folder of its own, and the same standard input.
3. The output, the messages, the exit status and the files of the folder are compared byte for byte. Where something differs, `run` is started again; a program which is not the same twice is left out.
4. What differs, and what stopped a worker, is run with the three real commands, and those decide. A few programs go there always, so that a worker which does something else than the commands is seen.
5. The generated programs: each snippet is only read first, to know which ways take it. Snippets which the same ways take are put together, 20 in a source, and only those of a source with a difference run alone.
6. The tables are checked: a refusal, message or difference without a line fails the test. In a run of all programs a line which nothing needs fails too.

By default one program in 100 runs, chosen by the hash of its id. `COBALTITE_GOLDEN=full` runs all, `COBALTITE_THREE_WAYS=<text>,…` those whose id or source has one of the texts.

## 5. Decisions

- Programs are found in the text of the tests, not registered: a list would lack the programs of the next test.
- Workers, not the commands: the grammars take about three quarters of the time of a command.
- The note on rules which are only assumed is not compared: `cobaltite java` tells it when it translates, not when the program runs.
- A difference is never in `not_yet.tsv`. `differences.tsv` is a list of defects, but for the lines which say that it is none.
- A cause which begins with `sometimes: ` is for two processes whose order nobody decides; such a line stays when nothing differs.

## 6. Refusals

None of its own. A program which `run` refuses before it starts is only asked whether Java takes it: that is a difference.

## 7. Known limits

- Programs whose file is a pipe to a command: the command runs beside the program, so what they show can differ from one run to the next. They run, but a difference fails nothing. The tests of pipes have their expected results.
- A test whose programs come from what the text does not tell (a file read at run time, a value from another crate) gives none.
- Versions of a dialect whose storage rules are not known are left out, and counted in the output of the test.
- Linux only, as the workers fork.
