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
  file, hash and session; others are kept.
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
- `cobaltite coverage jacoco <report.xml> <classes> [-o <file>] [options] <sources>` reads the XML
  report of JaCoCo (`java -jar jacococli.jar report <exec> --classfiles <classes> --xml <report.xml>`)
  and the SMAPs of the classes, and adds to the file (`cobaltite-coverage.json` if no `-o`) the
  procedures, statements and branches of the programs, with the ids, positions and hash of `run`. The
  sources and options are those given to `cobaltite java`.
- A place is executed if JaCoCo covered an instruction on one of its lines of Java, and not if its
  lines have instructions and none was covered.
- A statement whose own place has Java code is executed as that place is.
- `UNTIL`, `VARYING`, `AFTER`, `WHEN` and a file of `SORT` have a place of their own in the SMAP, that
  which the messages of errors name. The statement was executed if one of its phrases or a statement in it
  was, and was not if none of them was and the phrase comes first. It is left out where only the test of
  `TEST AFTER` tells of it and was not executed, and where a copybook has the lines and other loops or
  programs copy it too: a place does not name the copy.
- Probes in one block of the IR are executed together, and so are those of a block which goes on to one
  which only it goes to. Such a group is executed if one of its places, which is in no other group, is,
  or if a statement counted only in it was executed; it is not if control only comes to it from groups
  which were not executed, or if a statement counted in it was not.
- A procedure whose group is still not known, as one which begins with `PERFORM VARYING`, whose first
  block only sets its variable, was entered if a statement of it was executed.
- JaCoCo tells whether, not how often: each count is 1 or 0. What none of these tells is left out: a
  statement without Java code, as a `CONTINUE` or the `STOP RUN` at the end of a method, and an edge
  such as the `false` of an `IF` without `ELSE`, after a test which was executed. Conditions (C2) and
  MC/DC are not in the report of JaCoCo; the file has no decisions.

Tests: `java_classes_carry_the_cobol_lines` and `jacoco_report_maps_to_the_cobol` (the same program in
the interpreter and in Java with the agent of JaCoCo, statement by statement), and
`jacoco_report_maps_phrases_to_their_statements` and
`jacoco_report_tells_nothing_false_of_loops_in_copybooks`, in
apps/cobaltite-cli/tests/coverage.rs. The last three need JaCoCo's `jacocoagent.jar` and `jacococli.jar`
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
column from 1, and `copy` the `COPY` statements which brought the text in, the outermost first. A
statement of a copybook has the copybook as its file.

The counts of a run are added to those of the same program in the file: the same id, file and hash. A
program whose source changed has another hash, and is kept beside the old one. Each count is added to that of the same id and place, also
where one of the files lacks some, as one of `coverage jacoco` does.

A file does not tell the format of its ids: counts of an older version with other ids stay beside the new ones, so start a new
file. Other ids have:

- methods ([names of programs](../ai/graph-export/README.md#names-of-programs), format 19);
- the statements in and after a `SEARCH` with `AT END`: `WHEN` had the numbers before `AT END`;
- the statements in and after a statement which has both a phrase and its `NOT` phrase, where they are written in this order:
  - `CALL` and `INVOKE`: `ON EXCEPTION` before `NOT ON EXCEPTION`;
  - every other statement: the `NOT` phrase first, as `NOT AT END` before `AT END` in `READ`, or `NOT ON OVERFLOW` before `ON OVERFLOW` in `STRING`;
- the statements of a declarative section before its first paragraph: `USE` is now the first;
- the statements of a section before its first paragraph: `statement:SHOP/MAIN#1` without the `/` before `#`;
- the statements of a paragraph after the second copy of one copybook in it.

The ids of the graph are the same in both versions.

Tests: `ids_are_those_of_the_graph` and `counts_are_added_by_their_statements` in apps/cobaltite-cli/tests/coverage.rs, and
`ids_of_coverage_are_those_of_the_graph` in apps/cobaltite-cli/tests/three_ways.rs, with the programs of all tests.
