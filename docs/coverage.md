# Coverage

English · [简体中文](zh/coverage.md) · [日本語](ja/coverage.md)

`cobaltite run --coverage[=<file>]` counts which statements, procedures and branches a run executed, and
adds the counts to the file (`cobaltite-coverage.json` if no name is given), as the agent of JaCoCo does
with `append=true` (or `COBALTITE_COVERAGE`). For now this is the interpreter, with statements (C0), branches (C1), conditions (C2)
and MC/DC, by `--coverage` or `COBALTITE_COVERAGE`, with reports (text, LCOV, JaCoCo XML, Cobertura, HTML) and merges. Compiled programs and Java are still to come
([todo.md](todo.md#coverage-and-debugging)).

## What is counted

- Each statement, also one which executes nothing, as `CONTINUE`, and also one never reached: a count of 0.
- Each section and paragraph, each time control enters it, by falling through, `PERFORM` or `GO TO`.
- Each edge of a branch, also where the source has no phrase for it, as the `false` of an `IF` without
  `ELSE`. The cases are named as the edges of the CFG export (docs/graph-export.md, "Control flow"):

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

Tests: `branches_and_statements` and `branches_of_files` in crates/cobaltite-interp/tests/coverage.rs, a
program for each kind of branch with the counts it must give; `counts_of_runs_are_added` in
apps/cobaltite-cli/tests/coverage.rs, for the file.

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

## Compiled programs

`cobaltite compile --coverage` puts the counts of statements, procedures and branches into the compiled
program, as `--coverage` of gcc; C2 and MC/DC of compiled programs are still to come. When the program
runs with `COBALTITE_COVERAGE` set (`destfile`, `append`, `sessionid`, `%p` and `%t` as for `run`), the
runtime writes the same JSON file, with the same ids, positions and hash, and adds it to the file as
`run --coverage` does. `cobaltite coverage merge` and `report` take the files of `run` and of compiled
programs alike. Tests: `compiled_program_counts_into_the_same_file` in
apps/cobaltite-cli/tests/coverage.rs.

## Java

`cobaltite java --classes -o <folder>` compiles the translated Java with javac and adds to each class an
SMAP of JSR-45 (`SourceDebugExtension`) which maps its lines to the lines of COBOL. JaCoCo counts the
lines of Java itself; with the SMAP its reports name the COBOL files and lines. `cobaltite test --java`
adds the SMAP to the classes of the suite too. Tests: `java_classes_carry_the_cobol_lines` in
apps/cobaltite-cli/tests/coverage.rs.

## Dumping while a program runs

In `cobaltite run`, a program which runs long gives its counts while it runs, as the agent of JaCoCo does with
`output=tcpserver`: `COBALTITE_COVERAGE=destfile=...,output=tcpserver[,address=host:port]` makes it
listen, on `127.0.0.1:6300` if no address is given. `cobaltite coverage dump [--reset] [--address
host:port] [-o <file>]` asks it for the counts over that socket and writes them to
`cobaltite-coverage-dump.json`, or to the file of `-o`; with `--reset` the program counts again from 0,
so that each step of a test is measured alone. The file at the end of the run has what was counted
after the last reset. Test: `dump_and_reset_while_running` in apps/cobaltite-cli/tests/coverage.rs.
## The file

JSON, with the ids and positions of the JSON output and the CFG/DFD export (docs/graph-export.md, "Ids"
and "Positions"):

- `programs`: for each program, `id` (`program:SHOP`, `program:OUTER/INNER`), `file` and `hash`, the
  SHA-256 of its text after `COPY` and `REPLACE`;
- `procedures`: `id` (`section:SHOP/MAIN`, `paragraph:SHOP/MAIN/FIRST-PARA`, `paragraph:SHOP//PARA` in no
  section), `position` and `count`;
- `statements`: `id` (`statement:SHOP/MAIN/FIRST-PARA#1`, from 1 in each paragraph, nested statements in
  the order of the text), `kind`, `position` and `count`;
- `branches`: `statement`, `case`, `position` and `count`;
- `decisions`: `statement`, `position`, `conditions` (each with `position`, `within`, `true`, `false`,
  `not_evaluated` and `mcdc`) and `vectors` (`values` as `TF-`, `outcome` and `count`), added up vector by
  vector.

A position is `{file, line, column, copy}`: the file relative to the current folder with `/`, the line and
column from 1, and `copy` the `COPY` statements which brought the text in, the outermost first. A
statement of a copybook has the copybook as its file.

The counts of a run are added to those of the same program in the file: the same id, file and hash. A
program whose source changed has another hash, and is kept beside the old one.
