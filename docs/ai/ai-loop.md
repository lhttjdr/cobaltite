# The AI loop: a rehearsal on a sample project

How an AI agent uses `cobaltite` as its feedback while it changes COBOL, rehearsed on a sample project.

Related: [json](../using/json.md) · [graph-export](graph-export/README.md) · [lint](../using/lint.md) · [formatter](../using/formatter.md) · [coverage](../execution/coverage.md) · [all docs](../README.md)

An AI developing COBOL uses `cobaltite` as its feedback: it edits, then reads `check --json` and
`lint --json` for what is wrong, `format` for the layout, `run --json` and `test --json` for the
outcome, coverage for what the run executed, and `analyze` for the graph of the database. This
page is the rehearsal of that loop on a made-up project, Harbor Books, through one round of
changes. The project, its generator and the drill are in [tools/ai-loop](../../tools/ai-loop/README.md),
and the numbers below are of [tools/ai-loop/report/report.json](../../tools/ai-loop/report/report.json),
run on main b98159257 with the debug build.

Before a run, `check --json --for run,compile,java` tells everything which these commands refuse, each with its code and
place, without executing anything: the agent fixes them together, not one after each run. An object `for` says
for each command whether the list is complete. Without `--for`, `check` only analyses, and what cannot be executed does not
change its exit code. See [What run, compile and java refuse](../using/json.md#what-run-compile-and-java-refuse).

![The AI loop and the incremental index](ai-loop.svg)

The loop: the agent edits the project, reads the exit code and JSON of each command, and queries the graph. `analyze --base` writes only the units whose key differs from the base, and lists them in `changes.json`; the key is explained in [Units, keys and the manifest](graph-export/units.md#units-keys-and-the-manifest).

**Conclusion.** Every operation of the loop works end to end on the sample: after each change the
AI gets exit codes, JSON which parses, diagnostics whose IDs, positions and COPY chains are
complete, coverage whose positions carry the COPY chain (interpreted, compiled, and by JaCoCo in
Java, mapped back to the COBOL lines by `cobaltite coverage jacoco`), and a graph whose
incremental upper layer writes only the units which changed (1 of 24 for a program, 7 for a
copybook, 2 when a program is deleted and 2 when one is added). The compiled program counts
exactly what the interpreter counts, decisions included. The DataItem vertices of the graph carry
`offset` and `length` which agree with `cobaltite layout` for every item in every phase, and the
JaCoCo report of the batch run in Java, mapped by `coverage jacoco`, agrees with `run --coverage`
on every statement, procedure and branch it lists (242 statements, 11 procedures and 56 branches
in the generated project, none different). For the graph, counted in format 9: in every phase `analyze
--level control` is the full graph without the REACHES edges (3499 lines to 3013, the 486
REACHES), `--level summary` is the full graph cut down to its interface and skeleton (234
lines), and the literal `EXECUTE IMMEDIATE` of SQL005 has its WRITES and READS edges to
`table:AUDIT_LOG` and `column:AUDIT_LOG.SEQ_NO`. `analyze --program <name>` writes the full
graph of one program's unit — the unit's lines, the shared vertices it uses and the links made
within it — equal to that part of the full graph and with nothing of another unit, also in every
phase. The JSON documents of `check`, `lint`, `run` and `test` parse in every phase and have
every field docs/using/json.md gives them (IDs, severity, kind, text, position and COPY chain, the
run's end, return code, failure and SQL summary, the test cases and their summary); their sizes
are recorded: 670 bytes for `check --json`, 669 for `lint --json`, 1327 for `run --json`,
1002, 888 and 910 for the three suites of `test --json` in the generated project, and 4630,
4629, 15521 and 8867 for the suite with the broken copybook. A phase of the loop takes 15.1 to 16.9
seconds with the debug build (8.6 in the phase with the broken copybook); without the Java runs
(10.5 to 12.2 seconds of a phase), 4 to 5. The rehearsal found these defects, all fixed:

| What | Who | Status |
|---|---|---|
| `run --json` and `test --json` gave no `copy` for the lowering errors in a copybook (`run.program.not-executable`) | json output | fixed here: `cobaltite-ir` gives them the COPY chain by the line of the copybook (6dd5fcab0) |
| `tools/arcadedb.sh` started ArcadeDB 26.12.1 without `arcadedb.server.restoreImportAllowLocalUrls`, so importing a `file://` URL failed with HTTP 403 | analyze (8a) | fixed here in `tools/arcadedb.sh` (1fa4e5ca1); the two ignored ArcadeDB tests of `graph.rs` pass with it |
| The base layer had no `Copybook` vertices and no `COPIES` edges, though docs/ai/graph-export/README.md lists both | analyze (8a) | fixed in main (batch 140): 10 `Copybook` vertices and 28 `COPIES` edges |
| The edges of files and tables were labelled `READs` and `WRITEs`, not `READS` and `WRITES` as the doc says | analyze (8a) | fixed in main (batch 140) |
| A call of the MFUnit routine `MFU_ASSERT_FAIL_Z` made a `Program` with no `source` and `analysed: false` | analyze (8a) | fixed in main (batch 140): a `Routine` vertex, `kind: "unit-test"` |
| `analyze --base` recomputed every unit of a folder which copies a copybook when a program was added to or deleted from the folder (8 unchanged units each time), as the key hashed every file of the folders it looks in for copybooks | analyze (8a) | fixed in main (batch 140): only the units which changed |
| `format --project .` was refused: `--project is only for check, lint, run, ir, sql, java, compile, export, find and analyze` | formatter (8f) | fixed in main (batch 138); the drill formats with `--project .` |
| The new rule `lint.sql.unchecked` (from batch 133) reported 7 warnings on the SQL programs | sample | fixed here: the SQL programs have `WHENEVER SQLERROR GO TO SQL-ERROR` (be35cece8) |
| The JaCoCo report of Java named `Ord002.java` and the like, not the COBOL files: JaCoCo does not read the SMAP (JSR-45) which the classes carry | coverage (ea) | fixed in main (batch 143): `cobaltite coverage jacoco` maps JaCoCo's XML report back to the COBOL lines through the SMAPs; JaCoCo's own report still names the Java files |
| In Java, a COMP-3 item never set (no `VALUE`), which a called program sets by `MOVE` or `COMPUTE`, ended the test case with `0x2020202020 is not a packed number`; the interpreter and compiled programs ran it | Java (ea) | fixed in main (batch 141); the sample still gives its packed items `VALUE 0` and `INITIALIZE`s its records (d636f018d) |
| `cobaltite coverage jacoco` left out an executed paragraph whose entry block has no place with Java code of its own, as a paragraph starting with `PERFORM VARYING` (the reset of the loop variable is placed at the `VARYING` phrase, not at the statement) | coverage/Java (52) | fixed in main (batch 151): such a procedure takes the statements of its procedure; `paragraph:ORD005//CHECK-ONE` is in the mapped file, 11 of 11 procedures |

## The sample project

Harbor Books is a Micro Focus order batch: 24 programs, 9 copybooks, 6 orders in a line-sequential
input file, 3 MFUnit suites with 10 test cases, and an input description with the answers of the
SQL. Nothing is from a vendor. `cobaltite.toml` sets the dialect MF, fixed format, the Pro*COBOL
precompiler, the copybook folder, and two `[lint]` rules off (the style of implicit scope endings
and unreferenced items of the shared parameter copybook).

| Where | What |
|---|---|
| `src/batch/` | ORD001, the main program: reads `data/orders.dat`, validates (ORD002, ORD007), prices (ORD003, ORD009), totals (ORD008, ORD010, UTIL002), discounts (ORD004, UTIL001), checks stock (ORD005, SQL002), writes the customer, order, lines and audit trail through Pro*COBOL (SQL001, SQL003, SQL004, SQL005), and the report (ORD011, ORD006, UTIL003, UTIL004) |
| `src/common/` | UTIL001 to UTIL005: discount, tax, money text, reason text, check digit |
| `src/sql/` | SQL001 to SQL005, Pro*COBOL with `EXEC SQL INCLUDE SQLCA` and `WHENEVER SQLERROR GO TO SQL-ERROR`: `SELECT INTO`, `UPDATE`, `INSERT`, a cursor with `DECLARE`, `OPEN`, `FETCH` and `CLOSE`, an audit insert, and its purge with a literal `EXECUTE IMMEDIATE` |
| `src/tests/` | TESTMATH (4 cases), TESTFMT (3), TESTORD (3): MFUnit entry points which call the batch programs |
| `copy/` | ORDHEAD, ORDLINE, CUSREC, CONST, ERRS, LKAREA (the parameters of the CALLs), MSGFMT and TAXRATE (templates with `COPY REPLACING ==:PFX:==` and `==:P:==`), FOOTER (a paragraph which ORD001 copies into its procedure division) |
| `input/ORD001.toml` | the files of the run and the answers of the SQL: one for each `SELECT`, rows for each `OPEN` |
| `data/orders.dat` | 6 orders, 80 columns each; 5 are accepted and one has a state which is not served |

`cobaltite run --json` of the generated project gives `end: "returned"`, exit 0, the output
(`ORDERS 006 REJECTED 001` and the cursor lines), one info without a position (`run.rules.assumed`,
`run.byte-order`, as docs/using/json.md says), and the SQL summary: `"sql": {"executed": 57, "codes":
[{"sqlcode": 0, "count": 52}, {"sqlcode": 1403, "count": 5}], "last_error": null}`. The five 1403
are the end of each cursor; the literal `EXECUTE IMMEDIATE` of SQL005 runs once for each order.

## The drill

`tools/ai-loop/drill.py` generates the project, then runs seven phases. Each phase makes one
change as an AI would, then runs, in order:

1. `cobaltite check --json --project . <sources>`
2. `cobaltite lint --json --project . <sources>`
3. `cobaltite format --project . --check <sources>`, then `format` if anything would change, then `--check` again
4. `cobaltite run --json --project . --input input/ORD001.toml <sources>` with
   `COBALTITE_COVERAGE=destfile=...,append=false,sessionid=...`, then `cobaltite coverage report`
   in text, LCOV, JaCoCo XML and Cobertura
5. `cobaltite test --json --project . -report:noprintfile <suite> <the programs it calls>` for each
   of the three suites
6. `cobaltite compile --project . --coverage` of all programs, then the program with
   `COBALTITE_INPUT=input/ORD001.toml` and `COBALTITE_COVERAGE`: its counts are compared with those
   of `run`
7. `cobaltite test --java --json` of each suite with the agent of JaCoCo
   (`JAVA_TOOL_OPTIONS=-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=...,classdumpdir=... -Dcobaltite.record=...`),
   `java -jar org.jacoco.cli-0.8.16-nodeps.jar report` on the classes which ran, and
   `cobaltite coverage jacoco <report.xml> <classes> --record <file> -o <file> --project . <suite> <its callees>`,
   which maps JaCoCo's report back to the COBOL lines
8. the batch in Java: `cobaltite java --project . --classes -o <dir>` of the 21 programs which are
   not test suites; the program runs in Java with the agent of JaCoCo, the description of the
   input without its `[files]` and with `other-files = "environment"` (`COBALTITE_INPUT`) and the
   files by the environment variables which Micro Focus reads, `dd_ORDERIN` and `dd_REPORTOUT`; then `org.jacoco.cli report` and
   `cobaltite coverage jacoco <report.xml> <dir> --record <file> -o <file> --project . <the 21 programs>`, and
   the mapped counts are compared with those of `run --coverage` for the same program and input
9. `cobaltite analyze --project . -o <dir>` (`graph.ndjson.gz`, the unit files
   `units/<unit>.cgu.gz`), and `analyze --base <previous>/manifest.json --apply-sql` when there
   is a previous phase, which writes `upsert.jsonl.gz`, `delete.jsonl` and `apply.sql`
10. `cobaltite analyze --project . --level control` and `--level summary`, compared line by line
    with the full graph: control is the full graph without the reaching definitions (REACHES;
    since format 12 also the Definitions vertices and DEFINES_INTO), summary is the
    full graph filtered to the programs, routines, copybooks, files, file descriptions, tables,
    columns, sections, paragraphs and CALL and EXEC CICS statements, with CONTAINS, COPIES,
    DEFINES to file descriptions, ASSIGNED_TO, STARTS, CALLS and RUNS (the APOC id `e1` of an
    edge differs between the levels, so lines are compared by the id property of the edge). The
    literal `EXECUTE IMMEDIATE` of SQL005 is looked up in the full graph: it must have no
    `sql-dynamic` and a WRITES edge to a table and a READS edge to a column
11. `cobaltite analyze --project . --program ORD001` and `--program TESTMATH` (docs/ai/graph-export/README.md,
    Drill down to one program), each compared with the full graph: the lines of the unit are the
    full graph's own, the shared vertices are those its edges use, the links are those made
    within it (`TESTMATH`'s four `CALLS` to `routine:MFU_ASSERT_FAIL_Z`, none for `ORD001`,
    whose calls go to other units), no vertex or edge of another unit is there, and no `found:
    false` or `not_found`; the manifest names the program and its one unit
12. `cobaltite layout --dialect MF --format fixed -I copy --preprocess --sql oracle <sources>`
    (layout takes no `--project`), and the `offset` and `length` of the DataItem vertices of the
    graph are compared with the offsets and lengths which layout shows, item by item
13. ArcadeDB: in the first phase `tools/arcadedb.sh`, `IMPORT DATABASE` of the gzip graph
    `graph.ndjson.gz`, `schema.sql` and ten queries; in the other phases `apply.sql` of the
    upper layer, then the queries which show it

For each step it records the exit code, the time, whether the JSON parses, the diagnostics by ID,
severity and position, whether every position has `file`, `line`, `column` and `copy` (the
graph leaves an empty `copy` out), how many diagnostics are in a copybook and how many of those
have a non-empty COPY chain, the coverage counts (of `run`, of the compiled program and of the
mapped Java runs), the layout items which differ, the graph's vertices and edges, whether the
control and summary levels are the full graph filtered so, the edges of the literal dynamic SQL,
the `--program` graphs against the full graph, the bytes and fields of each JSON document, the
units which the upper layer wrote, and the rows of the queries.

### The phases

| Phase | The change (written as the AI writes it, laid out by `format`) | check | lint | format | run | test | compiled | Java | analyze |
|---|---|---|---|---|---|---|---|---|---|
| initial | as generated | 0 | 0 | would change 24, formats them | 0 | 3 suites pass | 0, same counts | 3 suites pass | 0 |
| change-program | ORD010: free freight from 300.00 on | 0 | 0 | 0 | 0 | pass | 0, same | pass | 0 |
| change-copybook | ORDHEAD: new `05 ORD-PRIORITY` after ORD-CLASS | 0 | 0 | 0 | 0 | pass | 0, same | pass | 0 |
| delete-program | ORD009 deleted; ORD003 no longer calls it; TESTORD expects 75.00 | 0 | 0 | 0 | 0 | pass | 0, same | pass | 0 |
| add-program | new ORD012 SURCHARGE (priority R pays 5.00 more); ORD001 reads the priority and calls it; order 2 is rush (the report of order 2 goes from $71.75 to $76.75) | 0 | 0 | would change 2 (ORD001, ORD012), formats them | 0 | pass | 0, same | pass | 0 |
| mistake-in-copybook | ORDLINE: `PIC 9(3` without its period | 1 | 1 | 0 | 1, `not-run` | TESTMATH pass, TESTFMT pass, TESTORD 36 | compile 1 | TESTMATH, TESTFMT pass, TESTORD 36 | 0 |
| fixed | ORDLINE back to `PIC 9(3).` | 0 | 0 | 0 | 0 | pass | 0, same | pass | 0 |

`format --check` lists what the AI did not lay out (24 files at first, 2 in add-program); `format`
changes it, and the next `--check` is 0, which shows idempotence too.

In every phase the layout check matches every item: 448 of 448 in the generated project, 455
after the change of the copybook, 444 after the deletion, 458 after the addition, and 452 and 458
in the broken copybook and after the fix. In the broken copybook 30 items have no place: layout
shows `?` for them and the graph has no `offset`, with `unknown: ["layout"]`. In every phase
but the broken one the batch translated to Java runs with the same output as `run` (the same
hash, 204 bytes) and the mapped counts have no difference; in the broken phase `java --classes`
refuses with exit 1, as `compile` does.

In every phase the two levels are the full graph as they should be: control has the full graph's
lines less the REACHES edges (3499 lines to 3013 in the generated project, the 486 REACHES; 3434
to 2957 after the deletion) and summary the full graph cut down to 234 lines (in the generated
project: 24 Program, 1 Routine, 10 Copybook, 2 FileDescription, 2 File, 5 Table, 13 Column, 11
Paragraph and 41 CALL statements, with 52 CONTAINS, 28 COPIES, 2 ASSIGNED_TO, 2 DEFINES and 41
CALLS). In format 30 it has 240 lines: 11 Copybook, with `<builtin>/oracle/SQLCA.cpy`, and 33 COPIES,
5 of them of `EXEC SQL INCLUDE SQLCA`. The literal `EXECUTE IMMEDIATE` of SQL005, `statement:SQL005//#6`, has `WRITES
table:AUDIT_LOG` and `READS column:AUDIT_LOG.SEQ_NO` in every phase, and no `sql-dynamic`.

In every phase `analyze --program` gives what the full graph has for that program's unit and
nothing of another unit: `--program ORD001` 662 lines (654 of `src/batch/ORD001.cbl` and the 8
shared vertices its COPY and ASSIGN edges use; 699 and 707 lines after ORD012 is added), and
`--program TESTMATH` 168 lines (162 of its unit, its copybook, `routine:MFU_ASSERT_FAIL_Z`
and its four `CALLS` to it). `--program NOSUCH` ends with exit 3 (`program Some("NOSUCH") is not
in the project`) and `--program ORD001 --level summary` with exit 2 (`analyze --program writes
the full graph`).

The JSON documents parse in every phase and have every field: `check --json` and `lint --json`
670 and 669 bytes in the generated project (4630 and 4629 when the copybook is broken, 15
diagnostics whose IDs, severities, kinds, texts, positions and COPY chains are all there),
`run --json` 1327 (15521 in the broken phase: `end` `not-run`, 61 diagnostics), `test --json`
1002, 888 and 910 for TESTMATH, TESTFMT and TESTORD (8867 for TESTORD's 36 diagnostics; 887
after ORD009 is deleted), and the summary of each equals the counts of its diagnostics and
outcomes. The fields checked are those of docs/using/json.md: for a diagnostic `severity`, `kind`,
`id`, `text` and `position` with `file` and `copy` (and `line` and `column` where there is a
place), the code of the rule with `name`, `group` and `source` for a finding of `lint`; for
`run` `end`, `return_code`, `failure` and `sql` (`executed`, `codes` adding up to it,
`last_error` with its position); for `test` each case's `name`, `outcome`, `return_code`,
`messages`, `error`, `millis`, `output` and `errors`, and `summary`.

### Times

Debug build on the EC2 build machine (c7a.32xlarge), in seconds; the first run of a command also
reads the binary from disk.

| Step | Time |
|---|---|
| `check --json` | 1.54 to 1.91 |
| `lint --json` | 1.57 to 1.89 |
| `format --project . --check` | 0.65 to 0.66 |
| `format --project .` (in place) | 0.65 to 0.66 |
| `run --json` with `COBALTITE_COVERAGE` | 0.68 to 0.70 |
| `coverage report`, each format | 0.006 |
| `test --json`, one suite | 0.50 to 0.55 |
| `compile --coverage` (all 24 programs, with clang) | 1.83 to 1.92 (0.68 when it refuses) |
| the compiled program, with `COBALTITE_COVERAGE` | 0.008 to 0.009 |
| `test --java --json` with the agent of JaCoCo, one suite | 2.0 to 3.7 |
| `org.jacoco.cli report`, one suite | 0.20 to 0.42 |
| `coverage jacoco`, one suite | 0.17 to 0.27 |
| `java --classes` (the 21 programs of the batch, javac) | 0.93 to 1.38 (0.28 when the copybook is broken) |
| the batch run in Java with `COBALTITE_INPUT` | 0.58 to 0.60 |
| `org.jacoco.cli report` of the batch | 0.49 to 0.54 |
| `coverage jacoco` of the batch | 0.40 to 0.41 |
| `analyze` (the whole project: 24 units, 3499 lines) | 0.54 to 0.56 |
| `analyze --base` (measured from the previous phase's full analysis) | 0.54 to 0.55 |
| `analyze --level control` | 0.55 |
| `analyze --level summary` | 0.53 to 0.55 |
| `analyze --program` (one program) | 0.52 to 0.56 |
| `layout` (24 programs, 448 items) | 0.46 to 0.47 |
| `IMPORT DATABASE` (the base, `graph.ndjson.gz`) | 0.25 |
| `schema.sql` (165 statements) | 0.71 |
| `apply.sql` of an upper layer | 0.15 to 2.33 |
| one ArcadeDB query | 0.001 to 0.002 |
| a phase | 15.1 to 16.9 (8.6 when the copybook is broken) |
| all seven phases | 103 |

ArcadeDB's start is 0.08 s when its container already runs with the setting. The `apply.sql`
times follow the size of the upper layer: 90 statements for one program (0.15 s), 458 for a
deletion (0.61 s), and 1666 to 1805 for six or seven units (1.1 to 2.3 s).

### Diagnostics: positions, IDs and COPY chains

- In the mistake phase `check --json` gives 15 diagnostics and exit 1: 6 `check.data.picture`, 6
  `check.layout.length` and 3 `check.names.undefined`. 12 of them are in `copy/ORDLINE.cpy` and
  all 12 have `copy`: the COPY statements of each program which copies it, such as `ORD001.cbl`
  line and column. All 15 positions have a relative file, line and column from 1, and every ID is
  `check.<group>.<name>`.
- `check --json --for run` in the same phase gives 7 errors: `LINE-PRICE` not defined in 4 programs, and the entry which is not understood, told for the 3 others. The 61 refusals which only follow from them are counted in `withheld`.
- `lint --json` gives the same 15 with the same IDs and positions (the errors of `check` come with
  `lint`), exit 1; `command` is `"lint"`.
- `run --json` gives `end: "not-run"`, exit 1, and 61 diagnostics of `run.program.not-executable`:
  the lowering errors of each program which copies the broken copybook. Before the fix of
  `cobaltite-ir`, the 12 of these which are in `copy/ORDLINE.cpy` had no `copy`; now all 12 have
  the chain, and the 49 in the programs have `copy: []`. The same error appears once for each
  program which copies the copybook.
- `test --json` of TESTORD gives exit 36 and a document with 36 diagnostics and no cases; the 6 in
  `copy/ORDLINE.cpy` have the chain. TESTMATH and TESTFMT, which do not copy ORDLINE, still pass.
- In the other phases `check` and `lint` give no diagnostics: the project is clean.

### Coverage

`COBALTITE_COVERAGE` on the `run --json` of the main program writes the file of the run, which has
24 programs, 385 statements, 96 branches, 54 decisions (with the conditions and the MC/DC vectors
of C2) and 11 procedures. All 546 positions have `file`, `line`, `column` and `copy`; the 6
statements of `copy/FOOTER.cpy`, which ORD001 copies into its procedure division, all have the
COPY chain. `coverage report` writes text, LCOV, JaCoCo XML and Cobertura in 6 ms each. The text
lines of the copybook are those of the copybook, as docs/execution/coverage.md says.

#### Compiled programs

`cobaltite compile --project . --coverage --clang /usr/bin/clang --native-lib libcobaltite_native.a -o
orders <all sources>` makes one program of all 24 in 1.8 to 1.9 s. Run with `COBALTITE_INPUT=input/ORD001.toml`
and `COBALTITE_COVERAGE=destfile=...`, it writes the same report and output as `run` in 0.008 s,
and a file of coverage with the same ids, hashes and counts of statements, branches and procedures
as the interpreter's, in every phase in which it compiles (the drill compares them program by
program). It has the 54 decisions of the interpreter too, with their conditions and MC/DC vectors.
Its 546 positions all have `file`, `line`, `column` and `copy`; the 6 of `copy/FOOTER.cpy` have
the chain. When a copybook is broken, `compile` refuses with exit 1 and the
position of a statement, and writes nothing.

#### Java

`cobaltite test --java` of each suite runs with the agent of JaCoCo 0.8.16, from Maven Central with
the SHA-1 of the repository checked (agent `4325ec32eef129534b61041814d25ec88e3023ce`, command line
`00718402b9bf534b3c8dceb66408b3c568907e64`), under the Eclipse Public License 2.0:

    JAVA_TOOL_OPTIONS="-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=out/TESTMATH.exec,append=true,classdumpdir=out/TESTMATH-classes -Dcobaltite.record=out/TESTMATH.record" \
      cobaltite test --java --json --project . -report:noprintfile src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl
    java -jar org.jacoco.cli-0.8.16-nodeps.jar report out/TESTMATH.exec --classfiles out/TESTMATH-classes \
      --sourcefiles . --xml out/TESTMATH.xml
    cobaltite coverage jacoco out/TESTMATH.xml out/TESTMATH-classes --record out/TESTMATH.record -o out/TESTMATH-mapped.json \
      --project . src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl

- The three suites pass in Java as they do in the interpreter, 4, 3 and 3 test cases, in 2.0 to 3.7 s
  a suite (javac and one JVM for each test case).
- `classdumpdir` keeps the classes as they ran: `test --java` compiles them in a folder which it
  removes at its end, and JaCoCo and `coverage jacoco` need the same class files. Each suite has
  its own report, as the suites share the names of the classes of the runtime.
- JaCoCo's own report counts lines and branches of the Java classes (`Util001.java` and the like,
  for example UTIL001 14 of 18 lines and 2 of 3 branches, ORD007 42 of 43 lines): it does not
  read the SMAP of JSR-45 (`*S COBOL`, `+ 1 src/common/UTIL001.cbl`) which `test --java` and
  `java --classes` put into each class.
- `cobaltite coverage jacoco` reads that XML report and the SMAPs of the classes in the folder,
  and writes the coverage file as `run --coverage` writes it, with the COBOL ids, positions and
  hash. For the three suites it gives 3, 4 and 5 programs, 28, 26 and 92 statements (all executed:
  28, 26 and 92), 0, 0 and 1 procedure and 4, 3 and 8 branches, in 0.17 to 0.27 s each; all 32,
  29 and 101 positions have `file`, `line`, `column` and `copy`. What is not covered in a suite is
  not known (its classes keep no `.java` text, docs/execution/coverage.md), so the file lists only
  what was executed. A count is 1 or 0, as JaCoCo tells whether, not how often, and the file has
  no decisions.
- The batch, run in Java with the same input as `run`, gives the same output (204 bytes, the same
  hash) and the same report file. `cobaltite java --project . --classes` translates its 21
  programs in 0.93 to 1.38 s; the Java run takes 0.58 to 0.60 s, `org.jacoco.cli report` 0.49 to
  0.54 s, and `coverage jacoco` 0.40 to 0.41 s. The mapped file has 21 programs, 242 statements
  (213 executed), 11 procedures and 56 branches (the literal `EXECUTE IMMEDIATE` of SQL005 is one
  of the statements); its 309 positions all have `file`, `line`, `column` and `copy`, and
  the 5 in `copy/FOOTER.cpy` have the chain.
  - The run uses the description of the input without `[files]` and with `other-files = "environment"`:
    the SQL answers are read from `COBALTITE_INPUT`, and the files come from the environment
    variables which Micro Focus reads for the names after ASSIGN, `dd_ORDERIN` and `dd_REPORTOUT`.
- Against `run --coverage` of the same program and input (JaCoCo says whether, so a count of run
  is compared as 1 if it is more than 0), everything the mapped file lists is there with the same
  count: 242 of 242 statements, 11 of 11 procedures, 56 of 56 branches, none different, in every
  phase in which the batch runs (236 statements after the deletion of ORD009). What `run` has
  and the mapped file has not is not known:
  - 34 statements without Java code of their own (such as `CONTINUE` and `GOBACK`), left out as
    docs/execution/coverage.md says;
  - 3 edges without Java code, and 14 edges with Java code (`loop-exit`, `WHEN`, the `false` edge
    of an `IF` without `ELSE` after a test which ran): no line of Java tells whether they were taken;
  - 2 statements and 1 edge in a paragraph which an exception left;
  - The mapped file has no decisions: JaCoCo has no C2 or MC/DC.
- The sample's packed items have `VALUE 0`, put in for the defect of Java in the table above. Since
  batch 141 the reproduction of the defect (a packed item without `VALUE` which a called program
  sets) passes in Java as in the interpreter; the sample was not run without the workaround.

### The graph and ArcadeDB

`analyze` of the generated project, counted in format 9, writes 24 binary units, `units/<unit>.cgu.gz`, and a
gzip `graph.ndjson.gz` of 3499 lines (the manifest names it). Its vertices are 24 Program, 1 Routine (`routine:MFU_ASSERT_FAIL_Z`, `kind: "unit-test"`), 10
Copybook (the 9 of `copy/` and `<builtin>/mfunit/mfunit.cpy`, `builtin: true`), 11 Paragraph, 385
Statement, 158 BasicBlock, 448 DataItem, 2 FileDescription, 2 File, 5 Table and 13 Column; its edges
are 396 CONTAINS, 28 COPIES, 158 HAS_BLOCK, 174 FLOWS_TO, 5 PERFORMS, 197 DEFINES, 253 HAS_PART, 1
REDEFINES, 1 OVERLAPS, 2 ASSIGNED_TO, 2 HAS_RECORD, 512 USES, 486 REACHES, 9 READS, 11 WRITES, 41
CALLS and 164 PASSES, 2440 in all. Every vertex with a position has `file`, `line` and `column`,
and `copy` when it has COPY statements (an empty list is left out); the 208 vertices of
the copybooks all have the chain; no edge names a vertex which is not there; vertices come before
edges.

Each DataItem vertex also has `offset`, the bytes from the start of its level 01 or 77 item, and
`length`, the bytes of one occurrence (format 7 on). The drill compares them with `cobaltite layout`
in every phase, item by item: the same numbers for every item (448 of 448 in the generated
project), `offset_varies` where layout shows `~`, `assumed: ["layout"]` where it shows `!`,
and neither where it shows `?` (in the broken copybook, 30 items; the graph has
`unknown: ["layout"]` there).

The base layer goes into ArcadeDB 26.12.1 with `IMPORT DATABASE orders_drill
file:///import/orders_drill.ndjson.gz` on the server endpoint (0.25 s), when the server
was started with `-Darcadedb.server.restoreImportAllowLocalUrls=true`, which `tools/arcadedb.sh`
now sets. Without the setting the server refuses the `file://` URL (HTTP 403,
`RestoreImportUrlNotAllowedException`); the two ignored tests of graph.rs pass with it. `schema.sql`
(165 statements) takes 0.71 s. The ten base queries answer in 0.001 to 0.002 s each:

| Query | Answer |
|---|---|
| number of programs | 24 |
| programs called by ORD001 | ORD002, ORD003, ORD004, ORD005, ORD006, ORD008, ORD011, SQL001, SQL003, SQL004, SQL005 |
| units which call UTIL002 | `src/batch/ORD008.cbl`, `src/tests/TESTMATH.cbl` |
| statements which read CUSTOMER | 1 |
| copybooks of ORD001 | `copy/CONST.cpy`, `ERRS.cpy`, `FOOTER.cpy`, `LKAREA.cpy`, `ORDHEAD.cpy`, `ORDLINE.cpy` |
| blocks of ORD001 with the case `at-end` | 1 |
| statements which use LINE-AMOUNT of ORD003 | `statement:ORD003//#2` |
| tables | AUDIT_LOG, CUSTOMER, ORDER_HEADER, ORDER_LINE, STOCK |
| programs without a source | none |
| routines of the run-time system | `routine:MFU_ASSERT_FAIL_Z`, `unit-test` |

### The incremental layer: what recomputes

`analyze --base <previous>/manifest.json --apply-sql` measures each phase from the previous
phase. Each upper layer lists its units in `changes.json`, and writes `units/<unit>.cgu.gz` only
for those it changed or added; the drill checked that both are the same. Its `upsert.jsonl.gz` and
`delete.jsonl` are turned into `apply.sql` by `--apply-sql`; it ran on the base database, after
the previous phase's upper layer, and the queries show each change there.

| Phase | `changed` | `added` | `removed` | Why | `analyze --base` |
|---|---|---|---|---|---|
| change-program | ORD010 | | | the edit | 0.54 s, 1 unit written |
| change-copybook | ORD001, ORD002, ORD003, ORD004, ORD008, ORD011, TESTORD | | | the 7 units which copy ORDHEAD | 0.55 s, 7 units |
| delete-program | ORD003, TESTORD | | ORD009 | the edits of ORD003 and TESTORD | 0.54 s, 2 units |
| add-program | ORD001 | ORD012 | | the edit of ORD001, and the new program | 0.54 s, 2 units |
| mistake-in-copybook | ORD001, ORD002, ORD003, ORD005, ORD008, TESTORD | | | the 6 units which copy ORDLINE | 0.54 s, 6 units |
| fixed | ORD001, ORD002, ORD003, ORD005, ORD008, TESTORD | | | the same 6 | 0.55 s, 6 units |

So a changed program recomputes only itself, a changed copybook the units which copy it, and a
program added or deleted only the units which changed with it: the 8 other units of `src/batch`,
which the earlier rehearsal recomputed because the listing of the folder changed, stay as they
are. The manifest of an upper layer lists all units of the project, those of the base included,
while `units/` holds only the units written.

The ArcadeDB upper layers worked the same way: after `apply.sql`, the IF of ORD010 read `300.00`,
ORD001 had `data:ORD001/ORD-HEADER.ORD-PRIORITY`, the program count was 23 without ORD009, and
`program:ORD012` was there after it was added, with 24 programs again.

### What the test runner wants as sources

`cobaltite test` takes the suite first and the programs it calls after it. Passing the other
suites as well fails with exit 42: `not supported: MFUT_MoneyText in TESTFMT, which is not the
first program, the test suite; no page tells whether the runner looks in other programs`. An AI
which runs all tests gives each suite its own callees.

## Is reparsing the bottleneck? (2026-12-22)

**No. On programs of real size the parse after an edit is already incremental and is a small part of a cycle; the CFG/DFD graph is the bottleneck, then the semantic model, and in the command-per-process loop the start-up.** A red-green tree is not worth building now; the user decided on 2026-12-22 not to build one for now. The grammars that `check` and `lint` built twice in each process with `--project` are built once now (2026-12-22, item 2 below). The REACHES of the graph, which grew far faster than the program, were the first thing to fix when this was measured; they are fixed (2026-12-22, item 1 below).

How it was measured:

- `tools/ai-loop/measure.py` on the build machine (c7a.32xlarge, 128 CPUs), release build of main 32e6d1643 plus the tools; numbers in [tools/ai-loop/report/measure.md](../../tools/ai-loop/report/measure.md).
- Programs: made-up Pro\*COBOL repositories for Micro Focus from `parse_speed write-corpus` (each program with `EXEC SQL`, cursors, CALLs, and shared copybooks copied with `REPLACING`): 64 programs of 3,000 lines, 8 of 10,000 and 2 of 30,000; and the Harbor Books sample (24 programs of 30 lines on average).
- Inside one process that stays up (as the language server does), `loop_phases`, an example of cobaltite-backend: each file is opened, then changed five times by each edit (a statement added; a whole paragraph replaced; a data item added), then a copybook of data which most of the files copy gets a new item after its first level-05 item (ORDHEAD in the sample, REC00 or REC03 in the repositories; measured again on 2026-12-22 with one round of the other edits and no graph). After each change it times each phase; the table gives medians. The 30,000-line program had two rounds and its graph only when opened. All edited programs stayed valid.
- The commands as an agent runs them, each a process: the shortest of three runs, peak RSS by `/usr/bin/time`.

One cycle after an edit, in a process that stays up (ms, medians; for the 30,000-line program of 2 samples, and its cold parse and graph 1 run):

| Program | Lex + COPY | Parse with what was kept | Cold parse | Units reused | Semantic model | Graph unit (CFG/DFD) |
|---|---|---|---|---|---|---|
| Sample, 30 lines | 1.5 | 2.3 | 3.4 | 85–100% | 0.8 | 0.6 |
| 3,000 lines | 39 | 98 | 305 | 97–98% | 83 | 323 |
| 10,000 lines | 89 | 239 | 960 | 99.0–99.4% | 367 | 8,812 |
| 30,000 lines | 238 | 731 | 2,930 | 99.7–99.8% | 1,857 | 509,149 (opened) |

- The parse with what `cobaltite_core::kept` kept is a quarter of a cold parse at every size. It includes reading the stream again, a third to 40% of it (the lex column); the rest is the parse of what the edit reaches and the tree made again. A statement, a paragraph or a data item gave the same, and so did a new item in a shared copybook (86, 259 and 822 ms, 99.7–100% of the units reused). In the sample the paragraph edit changes only the programs with two paragraphs or more.
- A red-green tree could only cut that rest: 59 ms of a 500 ms cycle (parse, model and graph) at 3,000 lines, 150 ms of 9.4 s at 10,000. Without the graph, the model (83, 367, 1,857 ms) still takes longer than that rest (59, 150, 490 ms) at every size.
- The graph unit grows faster than the square of the program: 0.32 s, 8.8 s and 8.5 minutes (one run), an exponent of about 2.8 from 3,000 to 10,000 lines and 3.7 from 10,000 to 30,000. At 10,000 lines it has 564,000 lines, and 57% of all CPU samples of a run (perf, in the report) are in `cobaltite_graph::data::reaches`, the reaching definitions behind the REACHES edges: dense bit sets over all definitions for every node, a worklist in no particular order, and a kill set made by comparing every pair of definitions.
- The model grows faster than the program as well (83, 367, 1,857 ms) and is made again in full for each change.
- 16 threads, each changing files of its own as 16 agents would, take the same time per cycle as one thread (3,000 lines: 90 against 98 ms).

The commands, each a process (seconds; peak RSS):

| Command | Sample | 3,000 lines | 10,000 lines | 30,000 lines |
|---|---|---|---|---|
| `check --json --project .` of one program | 0.71 | 1.08, 92 MB | 2.07, 100 MB | 5.55, 206 MB |
| the same without `--project` (options) | | 0.74, 79 MB | 1.74, 85 MB | 5.22, 191 MB |
| `lint --json --project .` of one program | | 1.13 | 2.21 | 6.00 |
| `check --json --project .` of all programs | 1.77, 1.6 GB | 4.09, 4.5 GB (64 programs) | 2.49, 685 MB (8) | 5.72, 444 MB (2) |
| `check --json --for run` of one program | 0.55 (1.0 times) | 2.95 (2.0) | 4.39 (1.9) | 12.7 (2.1) |
| `check --json --for run,compile,java` of one program | 0.60 (1.1) | 2.39 (1.7) | 5.88 (2.6) | 20.2 (3.3) |
| `check --json --for run` of all programs | 0.57 (1.0) | 7.52 (2.5) (64) | 5.58 (2.1) (8) | 14.4 (2.3) (2) |
| `check --json --for run,compile,java` of all programs | 0.65 (1.2) | 9.64 (3.2) (64) | 8.09 (3.1) (8) | 20.9 (3.3) (2) |
| `analyze` of the project | | 8.2, 1.5 GB | 16.9, 5.3 GB | 533, 12.3 GB |
| `analyze --base` after one program changed | | 1.76, 238 MB | 12.8, 738 MB | 529, 5.1 GB |
| `run --json` of the batch | 0.53 | | | |
| `test --json` of one suite | 0.39 | | | |
| 32 agents, each `check` of one program at once (slowest) | | 1.36 | 2.29 | 5.75 |

- Each process links the built-in grammars; their texts are parsed when Cobaltite is built ([performance.md](../execution/performance.md)). The times above are from a build which parsed them in each process, 0.31 s and 68 MB, and twice for `check` and `lint` with `--project`: that is the 0.34 s between the first two rows, a third of a check of a 3,000-line program, and the 4.5 GB of a check of 64 programs on 64 threads.
- The four rows with `--for` have in parentheses how many times as long as a plain `check --json --project .` of the same files they take. Both were measured by turns while other builds and tests ran on the machine, so the ratio says more than the seconds.
- `--for run` takes at most about 2.5 times as long as a plain check, all three commands at most about 3.3 times, for one program and for a whole project. The files are read on threads as in a plain check, once for all commands, and analysed and lowered there, once for `run` and `compile` and once for `java`. After an edit, a whole project can be checked this way.
- `analyze --base` already recomputes only the changed unit; what it costs is that unit's graph.
- Agents in parallel do not slow each other down on this machine.
- The memory of a parse at real size fits: see [performance.md](../execution/performance.md#memory-at-real-size-2026-12-22).

What to do, in this order:

1. Done (2026-12-22): the REACHES of the graph. Their computation no longer grows with the cube of the program, and format 12 writes each set of reaching writes once instead of an edge for every write and read: `analyze` of eight 10,000-line programs takes 4.1 s and 1.8 GB instead of 10.0 s and 5.1 GB, of two 30,000-line programs 14.0 s and 1.5 GB instead of 42.2 s and 10.2 GB ([performance.md](../execution/performance.md#size-and-time-of-format-12-2026-12-22)).
2. Done (2026-12-22): one set of grammars for all threads of `check` and `lint` with `--project`, built once: a check of one 3,000-line program takes 0.74 s and 80 MB instead of 1.09 s and 92 MB, of 64 programs on 64 threads 1.3 GB instead of 4.5 GB ([performance.md](../execution/performance.md#grammars-built-once-for-check-and-lint-2026-12-22)).
3. The semantic model made again only for what changed, if it is still slower than the parse after 1.
4. No red-green tree for now: the part of the parse it could shorten is 12% of a cycle at 3,000 lines and under 2% at 10,000, and less than the model at every size. Measure again with `measure.py` after 1 and 3.

## The programs of the tests (2026-12-23)

`analyze` on the programs which the tests of the interpreter and of the Java run time build with
`format!` from fragments had no crash, no error and no output on standard error. It found ids which
were one for several programs of a class; those are fixed.

- What was run: 8,920 different programs from 44 test programs of `cobaltite-interp` and
  `cobaltite-java`, put into 170 projects by test, format and dialect (those the parser had, or each
  of `mf`, `gc` and `ibm`), 26,424 units analyzed by the debug build, which checks for overflow.
- Fixed: the factory, the object and the `CLASS-OBJECT` of a class had the empty name, and so had
  every method named by a literal (`METHOD-ID. "started".`), so all of them were `program:ACCOUNT/`
  or `program:ACCOUNT//`, with their statements and data; overloaded methods were one vertex too.
  They are now `ACCOUNT/CLASS-OBJECT/started()` and `SHOWS/OBJECT/show(V:S9(9):BINARY)`, with the
  signature in the name of each method ([Names of programs](graph-export/README.md#names-of-programs),
  format 13); the coverage file of `run` has the same ids now. Pinned by
  `apps/cobaltite-cli/tests/analyze_sources.rs`.
- Fixed later: two programs with one PROGRAM-ID in two files of a project had the same ids;
  they now have the unit after the name, `T@src/t.cbl` ([Names of programs](graph-export/README.md#names-of-programs)).
- The classes of Micro Focus with `CLASS-OBJECT` have no programs in the projects of `gc` and
  `ibm`, whose syntax does not have it; that is the dialect, not a defect.

To repeat it, from the root of the repository:

```sh
tools/analyze-test-sources.sh [<folder>]
```

- It runs the tests of both crates with `COBALTITE_DUMP_SOURCES=<folder>/dump`. With it the parser
  writes every text which it parses without a file to `<test>/<format>[-<dialect>]/<hash>.cbl`.
- It then makes a project of each folder for each dialect and runs `analyze` on it; a run which
  fails is repeated program by program.
- `<folder>/report.txt` lists runs that failed or panicked (a project even when each of its programs
  passes alone), manifest errors, any output on standard error, vertex ids which one unit has twice,
  and program ids with an empty name. The script exits with 1 if there is any.
- `<folder>` defaults to `$CARGO_TARGET_DIR/test-sources`. The programs are not committed.

## To run it again

```sh
python3 tools/ai-loop/gen.py --check
cargo build --locked -p cobaltite-cli -p cobaltite-native
python3 tools/ai-loop/drill.py --binary target/debug/cobaltite --jacoco <folder of the JaCoCo jars> \
  --work /tmp/ai-loop-drill --report tools/ai-loop/report
```

The drill needs Python 3; Docker with sudo for ArcadeDB (`--no-arcadedb` leaves that out); clang
and `libcobaltite_native.a` beside the binary for `compile --coverage` (`--clang`, `--native-lib`);
javac and java, and `--jacoco` with `org.jacoco.agent-<v>-runtime.jar` and
`org.jacoco.cli-<v>-nodeps.jar`, for Java coverage. A step whose tool is missing is recorded as
skipped.
