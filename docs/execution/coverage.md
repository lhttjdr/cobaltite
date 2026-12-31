# Coverage

English · [简体中文](../zh/execution/coverage.md) · [日本語](../ja/execution/coverage.md)

Statement, branch, condition and MC/DC coverage of runs, and its reports.

Related: [mfunit](mfunit.md) · [json](../using/json.md) · [ai-loop](../ai/ai-loop.md) · [all docs](../README.md)

`cobaltite run --coverage[=<file>]` counts which statements, procedures and branches a run executed, and
adds the counts to the file (`cobaltite-coverage.json` if no name is given), as the agent of JaCoCo does
with `append=true` (or `COBALTITE_COVERAGE`): statements (C0), branches (C1), conditions (C2) and MC/DC,
in the interpreter and in compiled programs, with reports (text, LCOV, JaCoCo XML, Cobertura, HTML) and
merges; in Java, JaCoCo counts, and `cobaltite coverage jacoco` maps its report to the COBOL lines.

## What is counted

- Each statement, also one which executes nothing, as `CONTINUE`, and also one never reached: a count of 0.
- Each section and paragraph, each time control enters it, by falling through, `PERFORM` or `GO TO`.
- Each edge of a branch, also where the source has no phrase for it, as the `false` of an `IF` without
  `ELSE`. The cases are named as the edges of the CFG export (docs/ai/graph-export/README.md, "Control flow"):

| Statement | Cases |
| --- | --- |
| `IF` | `true`, `false` |
| `EVALUATE` | `when:<n>` from 1 for each `WHEN`; `when:other`, for `WHEN OTHER` or, without it, when nothing matched |
| `PERFORM` with `UNTIL`, `VARYING` (each condition) or `TIMES` | `loop`, `loop-exit` |
| `READ`, `RETURN` and the others with `AT END` | `at-end`, `not-at-end` |
| `READ`, `WRITE`, `REWRITE`, `DELETE`, `START` with `INVALID KEY` | `invalid-key`, `not-invalid-key` |
| `ON SIZE ERROR` | `size-error`, `not-size-error` |
| `ON OVERFLOW` of `STRING` and `UNSTRING` | `overflow`, `not-overflow` |
| `ON EXCEPTION` of `CALL`, `ACCEPT`, `DISPLAY`, `XML` and `JSON` | `exception`, `not-exception` |
| `GO TO ... DEPENDING ON` | `go-to:<n>` from 1, `go-to:other` |

A statement with such phrases counts its branches only if it has one of them: a `READ` without `AT END`
and `NOT AT END` has no branch.

`SEARCH` and `SEARCH ALL` count no branches and no conditions: the statements of `AT END` and `WHEN` tell where control went. A
program with `SEARCH ALL` runs with `--coverage` as without it, also a compiled one. Here the `DISPLAY` of `WHEN` has a count of 1, that of `AT END` 0:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. cities.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 CITIES VALUE "LISBON MADRID ROME   ".
   02 CITY PIC X(7) OCCURS 3 ASCENDING KEY IS CITY INDEXED BY I.
PROCEDURE DIVISION.
    SEARCH ALL CITY
        AT END DISPLAY "not found"
        WHEN CITY(I) = "MADRID" DISPLAY "found"
    END-SEARCH
    STOP RUN.
```

```console
$ cobaltite run --free-format --coverage cities.cbl
found
```

Tests: `branches_and_statements` and `branches_of_files` in crates/cobaltite-interp/tests/coverage.rs, a
program for each kind of branch with the counts it must give; `counts_of_runs_are_added` in
apps/cobaltite-cli/tests/coverage.rs, for the file; `search_all_is_counted` and `the_example_of_search_all_runs` there, for `SEARCH`.

## Conditions (C2) and MC/DC

Each decision, the condition of a counted branch, keeps for each evaluation the vector of what its simple
conditions gave: true, false, or not evaluated, as short-circuit evaluation left it. From the vectors:

- C2: how often each simple condition was true, false and not evaluated;
- MC/DC: whether two vectors show that the condition alone changes the outcome. It is evaluated in both
  and differs, the outcome differs, and every other condition is the same or not evaluated in one of the
  two (unique cause, allowing for short circuit).

The simple conditions are those as written:

- each relation, class, sign and switch condition, and each condition-name;
- each object of an abbreviated relation: `A = 1 OR 3` is two;
- each value of a condition-name with several values or `THRU`, counted under it (`within`); MC/DC is of
  the condition-name;
- each subject and object of `EVALUATE`, also with `ALSO`.

JaCoCo counts only the branches of bytecode, so C2 and MC/DC go further than it. Tests:
`conditions_and_mcdc` and `evaluate_also` in apps/cobaltite-cli/tests/coverage.rs.


## The agent: COBALTITE_COVERAGE

As the agent of JaCoCo, an environment variable turns counting on for every `cobaltite run` of a
script, without `--coverage`, and the processes which a program starts inherit it:

    COBALTITE_COVERAGE=destfile=<file>,append=<true|false>,sessionid=<name>

`destfile` is `cobaltite-coverage.json` if not given; `%p` in it is the process id and `%t` the time
in milliseconds, for one file for each process. `append` is `true` if not given: `false` makes the
file again. `sessionid` puts the counts under a session: counts of sessions are kept apart, and
`--session` of the report shows those of one. Without `=`, the variable is the file.

## Merging and reporting

- `cobaltite coverage merge -o <out> <files>` adds up files of coverage: of the same program, id,
  file, hash and session, with text copied in by the same statements ([the file](#the-file)); others are kept.
- `cobaltite coverage report [--format text|lcov|jacoco|cobertura|html] [-o <path>] [--session <name>]
  <files>` writes a report (the file `cobaltite-coverage.json` if none is given):
  - `text`, the default: lines, branches and functions of each file;
  - `lcov`: `SF`, `FN`/`FNDA`, `BRDA`, `DA`, `LF`/`LH`, `BRF`/`BRH`, `end_of_record`, for VS Code and
    other editors which show LCOV;
  - `jacoco`: the XML of JaCoCo (`report.dtd`), with `line nr mi ci mb cb` and counters;
  - `cobertura`: the XML of Cobertura (`coverage-04.dtd`), with `condition-coverage`;
  - `html`: `index.html` and a page for each file, directory: the source with its lines marked
    `hit`, `miss` or `na` (no statement), and the branches at the end of the line.

A line is covered when a statement on it was executed. A branch of a statement which was never
executed is shown as not taken (`-` in LCOV). Functions are the sections and paragraphs. Lines of a
copybook are reported under the copybook. Tests: `agent_sessions_merge_and_reports` in
apps/cobaltite-cli/tests/coverage.rs.

A file which is not from coverage is never written over by any of these, nor by `run` or a compiled program:
[files written over](../using/written-files.md).

## Compiled programs

`cobaltite compile --coverage` puts the counts of statements, procedures and branches into the compiled
program, as `--coverage` of gcc, with conditions (C2) and MC/DC too. When the program
runs with `COBALTITE_COVERAGE` set (`destfile`, `append`, `sessionid`, `%p` and `%t` as for `run`), the
runtime writes the same JSON file, with the same ids, positions and hash, and adds it to the file as
`run --coverage` does. `cobaltite coverage merge` and `report` take the files of `run` and of compiled
programs alike. Tests: `compiled_program_counts_into_the_same_file` in
apps/cobaltite-cli/tests/coverage.rs.

## Java

JaCoCo counts the Java translation; `cobaltite coverage jacoco` maps its report back to the COBOL, into
the same file as `run --coverage` writes.

- `cobaltite java --classes -o <folder>` compiles the translated Java with javac and adds to each class
  an SMAP of JSR-45 (`SourceDebugExtension`): each line of COBOL with the lines of Java written for it,
  for debuggers, and in the vendor section `cobaltite` the place `file:line:column` of the statement of
  each line of Java. `cobaltite test --java` adds it to the classes of the suite too.
- JaCoCo (0.8.16) does not read the SMAP: its reports name the Java files and lines.
- `cobaltite coverage jacoco <report.xml> <classes> [--record <file>] [-o <file>] [options] <sources>` reads the XML
  report of JaCoCo (`java -jar jacococli.jar report <exec> --classfiles <classes> --xml <report.xml>`)
  and the SMAPs of the classes, and adds to the file (`cobaltite-coverage.json` if no `-o`) the
  procedures, statements and branches of the programs, with the ids, positions and hash of `run`. The
  sources and options are those given to `cobaltite java`.
- JaCoCo tells whether, not how often: each count is 1 or 0. Conditions (C2) and MC/DC are not in its report; the file has no decisions.

### Run it with a record

**A line which JaCoCo does not cover may have been executed.** `STOP RUN`, `GOBACK` in a called program and a run-time error leave the
translated program by an exception, and JaCoCo does not cover the lines which an exception leaves: the `PERFORM` or `CALL` in which the run
ended, and what comes directly before it. The Java runtime writes these lines down, if you ask it to:

1. Give the run the property `-Dcobaltite.record=<file>` beside the agent of JaCoCo. Each run is added to the file, as JaCoCo adds to its own.
2. Give the file to the command: `coverage jacoco … --record <file>`.
3. Leave the `.java` files beside the classes, as `cobaltite java --classes` writes them.

Without the record only what is covered is told; **all else is not known**, and is not in the file.

Who is affected:

- Scripts which call `coverage jacoco` without `--record`: the file has no counts of 0 any more. Add the property and the option.
- Who reads percentages of such a file: they are of what is known. `run --coverage` counts everything exactly.
- Programs are not affected: without the property the runtime does nothing.

This program ends in the second `PERFORM`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. ends.
PROCEDURE DIVISION.
MAIN.
    PERFORM SAVES.
    PERFORM LEAVES.
    DISPLAY "never".
SAVES.
    DISPLAY "saved".
LEAVES.
    DISPLAY "bye".
    STOP RUN.
UNUSED.
    DISPLAY "unused".
```

```sh
cobaltite java --free-format --classes -o classes ends.cbl
java -Dcobaltite.record=ends.record -javaagent:jacocoagent.jar=destfile=ends.exec -cp classes Ends
java -jar jacococli.jar report ends.exec --classfiles classes --xml ends.xml
cobaltite coverage jacoco ends.xml classes --record ends.record -o ends.json --free-format ends.cbl
```

The last command tells what it does not know, on the standard error:

```text
ENDS: not known: 1 statement. An exception left their paragraph.
```

| | `run --coverage` | With `--record` | Without it |
| --- | --- | --- | --- |
| `PERFORM SAVES` | 1 | 1 | 1 |
| `PERFORM LEAVES` | 1 | 1 | not known |
| `DISPLAY "never"` | 0 | not known | not known |
| `UNUSED` and its `DISPLAY` | 0 | 0 | not known |

Without `--record ends.record` it says:

```text
ENDS: not known: 3 statements, 1 section or paragraph. The report does not tell what an exception left. Run it with -Dcobaltite.record=<file> beside the agent of JaCoCo, and give --record <file>.
```

### What is told

| | 1 | 0 |
| --- | --- | --- |
| statement | a line of it is covered or in the record, or one of a phrase of it (`UNTIL`, `VARYING`, `WHEN`, a file of `SORT`), or a statement in it was executed | none is, and no exception left its paragraph |
| edge of `IF` and `EVALUATE` | a statement behind it was executed, or no other edge can have been taken | the first statement behind it was not executed, or the `IF` or `EVALUATE` was not |
| edge of another statement | a statement behind it was executed; not with `TEST AFTER` | the statement was not executed |
| paragraph | a statement in it was executed | its first statement was not |
| section | a statement before its first paragraph was executed, or a `PERFORM` or `GO TO` of the section | nothing in it was |

All else is not known:

- the other lines of a paragraph which an exception left, as `DISPLAY "never"` above;
- a statement without Java code, as `CONTINUE`, or a `STOP RUN` at the end of the program;
- the `false` of an `IF` without `ELSE` when the `true` was taken too, and the edges of a `READ` or a loop which show no line of their own;
- a copybook which several programs copy, or one program several times: a line does not name the copy;
- a paragraph with an `ENTRY` statement, and a section of which only a paragraph was performed;
- in a suite of `cobaltite test --java`, all which is not covered: the command keeps no `.java` files, and `classdumpdir` of the agent only classes.

### When a record does not count

All which is not covered is then not known. The message names the run and says what to do:

| The run | What to do |
| --- | --- |
| has no record | run it with the property. A runtime of an older cobaltite does not know it: translate the program again. Then make `jacoco.exec` and the record anew |
| was started by a `main` of your own, or by a test framework | start the program by its own class |
| was ended from outside while the program ran | let it end |
| failed more than 1024 calls deep | `-XX:MaxJavaStackTraceDepth=1000000` |
| failed with an error to which Java gave no trace | `-XX:-OmitStackTraceInFastThrow`, and leave out `-XX:-StackTraceInThrowable` |
| filled the stack or the memory of the JVM | count it with `cobaltite run --coverage` |
| was not written by JaCoCo once at its end | run it with `-javaagent` and `output=file`, without `jmx=true`, and not with classes which were instrumented before |
| has the `sessionid` of another run | give each its own, or none |
| did not measure a class, or ran another text of it | measure it, and make `jacoco.exec` and the record anew after each translation; the other classes are told |

Make the report with `--classfiles` of the same folder which you give to `coverage jacoco`: of another build JaCoCo tells everything as not
covered, and the command cannot see it.

Tests: `java_classes_carry_the_cobol_lines` and `jacoco_report_maps_to_the_cobol` (the same program in
the interpreter and in Java with the agent of JaCoCo, statement by statement), and
`jacoco_report_maps_phrases_to_their_statements` and
`jacoco_report_tells_nothing_false_of_loops_in_copybooks`, in
apps/cobaltite-cli/tests/coverage.rs, and those of apps/cobaltite-cli/tests/jacoco.rs, with this example and the programs of all tests. All but the first need JaCoCo's `jacocoagent.jar` and `jacococli.jar`
in `JACOCO_LIB` or `~/jacoco/lib`.

## Unit tests

`cobaltite test --coverage[=<file>]`, or `COBALTITE_COVERAGE`, counts the test cases of the Micro Focus
Unit Testing Framework ([mfunit.md](mfunit.md)) as `run --coverage` counts a run, each test case in a
session of its own. Coverage is Cobaltite's own here: no MFUnit page tells of it.

- Each test case runs as if in a process of its own (`-process:separate`, `-isolate:true`,
  GUID-E3D17BF8). The program, its set-up, the test case and its teardown (GUID-E6B7EBE0) are counted
  together, and the counts are added to the file when the test case ends, also when it failed or
  errored.
- The session is the name of the test case (`MFUT_One`), or `<sessionid>/<test case>` when
  `COBALTITE_COVERAGE` has a `sessionid`. `cobaltite coverage report --session MFUT_One` shows what one
  test case executed; without `--session` the report adds them all up.
- `destfile` and `append` are as for `run`. With `append=false` the file is made again at the first
  test case of the run, and the others are added to it. The name of the file has no comma, as
  `COBALTITE_COVERAGE` separates its options with commas.
- With `--compiled` the suite is compiled with the counts (as `compile --coverage`), and the runtime of
  each test case adds them to the same file, with the same ids, positions, hash and sessions as the
  interpreter. `%p` is then the process id of each test case. A test case whose process is killed by
  a signal, as a crash or a `kill`, writes no counts: the runtime writes them when the run ends, also
  after a run-time error, but a signal ends the process before that.
- Refused, with 32: `--coverage` or `COBALTITE_COVERAGE` with `--java`, where JaCoCo counts ([Java](#java)), and
  `output=tcpserver`, which is for `run`.

Test: `test_cases_count_coverage` in apps/cobaltite-cli/tests/unit_test.rs.

## Dumping while a program runs

In `cobaltite run`, a program which runs long gives its counts while it runs, as the agent of JaCoCo does with
`output=tcpserver`: `COBALTITE_COVERAGE=destfile=...,output=tcpserver[,address=host:port]` makes it
listen, on `127.0.0.1:6300` if no address is given. `cobaltite coverage dump [--reset] [--address
host:port] [-o <file>]` asks it for the counts over that socket and writes them to
`cobaltite-coverage-dump.json`, or to the file of `-o`; with `--reset` the program counts again from 0,
so that each step of a test is measured alone. The file at the end of the run has what was counted
after the last reset. If it cannot listen on the address, as when another program has it, the run
ends with 2 before the program starts, with a message naming the address. `coverage dump` waits at most 60 s for the answer. Tests: `dump_and_reset_while_running`
and `tcpserver_which_cannot_listen` in apps/cobaltite-cli/tests/coverage.rs.
## The file

JSON, with the ids and positions of the JSON output and the CFG/DFD export (docs/ai/graph-export/README.md, "Ids"
and "Positions"):

- `programs`: for each program, `id` (`program:SHOP`, `program:OUTER/INNER`, named as the graph names
  it, [Names of programs](../ai/graph-export/README.md#names-of-programs)), `file` and `hash`, the
  SHA-256 of its text after `COPY` and `REPLACE`; with `--project`, a program whose id another file
  of the project has too is `program:SHOP@src/shop.cbl`, as in the graph, for which every program
  file of the project is parsed for its names;
- `procedures`: `id` (`section:SHOP/MAIN`, `paragraph:SHOP/MAIN/FIRST-PARA`, `paragraph:SHOP//PARA` in no
  section), `position` and `count`;
- `statements`: `id` (`statement:SHOP/MAIN/FIRST-PARA#1`, `statement:SHOP//#1` before the first
  paragraph, `statement:SHOP/MAIN/#1` in a section before its first paragraph, from 1 in each paragraph, nested statements in
  the order of the text), `kind`, `position` and `count`. The id is that of the same statement in the graph, so the two can be joined by it;
  a statement of a copybook which a program copies several times is there once, with the id of the first copy and the counts of all;
- `branches`: `statement`, `case`, `position` and `count`;
- `decisions`: `statement`, `position`, `conditions` (each with `position`, `within`, `true`, `false`,
  `not_evaluated` and `mcdc`) and `vectors` (`values` as `TF-`, `outcome` and `count`), added up vector by
  vector.

A position is `{file, line, column, copy}`: the file relative to the current folder with `/`, the line and
column from 1, and `copy` the statements which copied the text in (`COPY`, `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE`), the outermost first. A
statement of a copybook has the copybook as its file.

The counts of a run are added to those of the same program in the file: the same id, file and hash, and text which was copied in by
the same statements. A program whose source changed has another hash, and is kept beside the old one. Each count is added to that of the same id and place, also
where one of the files lacks some, as one of `coverage jacoco` does.

A file does not tell the format of its ids and places: counts of an older version with others stay beside the new ones, so start a new
file, and compile again what is compiled with `--coverage`. A program which an older version compiled adds its counts by the rule of that version, and on
a file of now it can tell a place twice. Other ids have:

- methods ([names of programs](../ai/graph-export/README.md#names-of-programs), format 19);
- the statements in and after a `SEARCH` with `AT END`: `WHEN` had the numbers before `AT END`;
- the statements in and after a statement which has both a phrase and its `NOT` phrase, where they are written in this order:
  - `CALL` and `INVOKE`: `ON EXCEPTION` before `NOT ON EXCEPTION`;
  - every other statement: the `NOT` phrase first, as `NOT AT END` before `AT END` in `READ`, or `NOT ON OVERFLOW` before `ON OVERFLOW` in `STRING`;
- the statements of a declarative section before its first paragraph: `USE` is now the first;
- the statements of a section before its first paragraph: `statement:SHOP/MAIN#1` without the `/` before `#`;
- the statements of a paragraph after the second copy of one copybook in it.

Another `copy` has the text of `EXEC SQL INCLUDE`, of `-INC` and of `++INCLUDE`, also of a `++INCLUDE` in a comment line: an older version gave it none, or
that of a `COPY` of the same file.

The ids of the graph are the same in both versions.

Tests: `ids_are_those_of_the_graph`, `counts_are_added_by_their_statements` and `counts_of_an_older_file` in apps/cobaltite-cli/tests/coverage.rs, and
`ids_of_coverage_are_those_of_the_graph` in apps/cobaltite-cli/tests/three_ways.rs, with the programs of all tests.
