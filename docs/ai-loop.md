# The AI loop: a rehearsal on a sample project

An AI developing COBOL uses `cobaltite` as its feedback: it edits, then reads `check --json` and
`lint --json` for what is wrong, `format` for the layout, `run --json` and `test --json` for the
outcome, coverage for what the run executed, and `analyze` for the graph of the database. This
page is the rehearsal of that loop on a made-up project, Harbor Books, through one round of
changes. The project, its generator and the drill are in [tools/ai-loop](../tools/ai-loop/README.md),
and the numbers below are of [tools/ai-loop/report/report.json](../tools/ai-loop/report/report.json),
run on main 076a6e8ea with the debug build.

**Conclusion.** Every operation of the loop works end to end on the sample: after each change the
AI gets exit codes, JSON which parses, diagnostics whose IDs, positions and COPY chains are
complete, coverage whose positions carry the COPY chain (interpreted, compiled, and by JaCoCo in
Java, mapped back to the COBOL lines by `cobaltite coverage jacoco`), and a graph whose
incremental upper layer writes only the units which changed (1 of 24 for a program, 7 for a
copybook, 2 when a program is deleted and 2 when one is added). The compiled program counts
exactly what the interpreter counts, decisions included. The DataItem vertices of the graph carry
`offset` and `length` which agree with `cobaltite layout` for every item in every phase, and the
JaCoCo report of the batch run in Java, mapped by `coverage jacoco`, agrees with `run --coverage`
on every statement, procedure and branch it lists (267 statements, 10 procedures and 54 branches
in the generated project, none different); it leaves out one executed paragraph, which the
rehearsal found (the last row below). A phase of the loop takes 24 to 44 seconds with the debug
build, while the build machine was busy with other sessions; without the Java runs (12 to 29
seconds of a phase), 11 to 15. The rehearsal found these defects:

| What | Who | Status |
|---|---|---|
| `run --json` and `test --json` gave no `copy` for the lowering errors in a copybook (`run.program.not-executable`) | json output | fixed here: `cobaltite-ir` gives them the COPY chain by the line of the copybook (6dd5fcab0) |
| `tools/arcadedb.sh` started ArcadeDB 26.12.1 without `arcadedb.server.restoreImportAllowLocalUrls`, so importing a `file://` URL failed with HTTP 403 | analyze (8a) | fixed here in `tools/arcadedb.sh` (1fa4e5ca1); the two ignored ArcadeDB tests of `graph.rs` pass with it |
| The base layer had no `Copybook` vertices and no `COPIES` edges, though docs/graph-export.md lists both | analyze (8a) | fixed in main (batch 140): 10 `Copybook` vertices and 28 `COPIES` edges |
| The edges of files and tables were labelled `READs` and `WRITEs`, not `READS` and `WRITES` as the doc says | analyze (8a) | fixed in main (batch 140) |
| A call of the MFUnit routine `MFU_ASSERT_FAIL_Z` made a `Program` with no `source` and `analysed: false` | analyze (8a) | fixed in main (batch 140): a `Routine` vertex, `kind: "unit-test"` |
| `analyze --base` recomputed every unit of a folder which copies a copybook when a program was added to or deleted from the folder (8 unchanged units each time), as the key hashed every file of the folders it looks in for copybooks | analyze (8a) | fixed in main (batch 140): only the units which changed |
| `format --project .` was refused: `--project is only for check, lint, run, ir, sql, java, compile, export, find and analyze` | formatter (8f) | fixed in main (batch 138); the drill formats with `--project .` |
| The new rule `lint.sql.unchecked` (from batch 133) reported 7 warnings on the SQL programs | sample | fixed here: the SQL programs have `WHENEVER SQLERROR GO TO SQL-ERROR` (be35cece8) |
| The JaCoCo report of Java named `Ord002.java` and the like, not the COBOL files: JaCoCo does not read the SMAP (JSR-45) which the classes carry | coverage (ea) | fixed in main (batch 143): `cobaltite coverage jacoco` maps JaCoCo's XML report back to the COBOL lines through the SMAPs; JaCoCo's own report still names the Java files |
| In Java, a COMP-3 item never set (no `VALUE`), which a called program sets by `MOVE` or `COMPUTE`, ended the test case with `0x2020202020 is not a packed number`; the interpreter and compiled programs ran it | Java (ea) | fixed in main (batch 141); the sample still gives its packed items `VALUE 0` and `INITIALIZE`s its records (d636f018d) |
| `cobaltite coverage jacoco` leaves out an executed paragraph whose entry block has no place with Java code of its own, as a paragraph starting with `PERFORM VARYING` (the reset of the loop variable is placed at the `VARYING` phrase, not at the statement) | coverage/Java (52) | open, in [todo.md](todo.md#ai-loop-rehearsal-2026-12-20): `paragraph:ORD005//CHECK-ONE` (count 10 in `run --coverage`) is missing from the mapped file, while its statements are there |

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
| `src/sql/` | SQL001 to SQL005, Pro*COBOL with `EXEC SQL INCLUDE SQLCA` and `WHENEVER SQLERROR GO TO SQL-ERROR`: `SELECT INTO`, `UPDATE`, `INSERT`, a cursor with `DECLARE`, `OPEN`, `FETCH` and `CLOSE`, and an audit insert |
| `src/tests/` | TESTMATH (4 cases), TESTFMT (3), TESTORD (3): MFUnit entry points which call the batch programs |
| `copy/` | ORDHEAD, ORDLINE, CUSREC, CONST, ERRS, LKAREA (the parameters of the CALLs), MSGFMT and TAXRATE (templates with `COPY REPLACING ==:PFX:==` and `==:P:==`), FOOTER (a paragraph which ORD001 copies into its procedure division) |
| `input/ORD001.toml` | the files of the run and the answers of the SQL: one for each `SELECT`, rows for each `OPEN` |
| `data/orders.dat` | 6 orders, 80 columns each; 5 are accepted and one has a state which is not served |

`cobaltite run --json` of the generated project gives `end: "returned"`, exit 0, the output
(`ORDERS 006 REJECTED 001` and the cursor lines), one info without a position (`run.rules.assumed`,
`run.byte-order`, as docs/json.md says), and the SQL summary: `"sql": {"executed": 51, "codes":
[{"sqlcode": 0, "count": 46}, {"sqlcode": 1403, "count": 5}], "last_error": null}`. The five 1403
are the end of each cursor.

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
   (`JAVA_TOOL_OPTIONS=-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=...,classdumpdir=...`),
   `java -jar org.jacoco.cli-0.8.16-nodeps.jar report` on the classes which ran, and
   `cobaltite coverage jacoco <report.xml> <classes> -o <file> --project . <suite> <its callees>`,
   which maps JaCoCo's report back to the COBOL lines
8. the batch in Java: `cobaltite java --project . --classes -o <dir>` of the 21 programs which are
   not test suites; the program runs in Java with the agent of JaCoCo, the description of the
   input without its `[files]` (`COBALTITE_INPUT`) and the files by the environment variables
   which Micro Focus reads, `dd_ORDERIN` and `dd_REPORTOUT`; then `org.jacoco.cli report` and
   `cobaltite coverage jacoco <report.xml> <dir> -o <file> --project . <the 21 programs>`, and
   the mapped counts are compared with those of `run --coverage` for the same program and input
9. `cobaltite analyze --project . -o <dir>`, and `analyze --base <previous>/manifest.json` when
   there is a previous phase
10. `cobaltite layout --dialect MF --format fixed -I copy --preprocess --sql oracle <sources>`
    (layout takes no `--project`), and the `offset` and `length` of the DataItem vertices of the
    graph are compared with the offsets and lengths which layout shows, item by item
11. ArcadeDB: in the first phase `tools/arcadedb.sh`, `IMPORT DATABASE`, `schema.sql` and ten
    queries; in the other phases `apply.sql` of the upper layer, then the queries which show it

For each step it records the exit code, the time, whether the JSON parses, the diagnostics by ID,
severity and position, whether every position has `file`, `line`, `column` and `copy` (the
graph leaves an empty `copy` out), how many diagnostics are in a copybook and how many of those
have a non-empty COPY chain, the coverage counts (of `run`, of the compiled program and of the
mapped Java runs), the layout items which differ, the graph's vertices and edges, the units
which the upper layer wrote, and the rows of the queries.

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

### Times

Debug build on the EC2 build machine (c7a.32xlarge), in seconds; the first run of a command also
reads the binary from disk.

| Step | Time |
|---|---|
| `check --json` | 1.65 to 2.23 |
| `lint --json` | 1.71 to 2.24 |
| `format --project . --check` | 0.74 to 0.94 |
| `format --project .` (in place) | 0.75 to 0.84 |
| `run --json` with `COBALTITE_COVERAGE` | 0.76 to 0.95 |
| `coverage report`, each format | 0.006 |
| `test --json`, one suite | 0.56 to 0.74 |
| `compile --coverage` (all 24 programs, with clang) | 1.93 to 2.31 (0.77 when it refuses) |
| the compiled program, with `COBALTITE_COVERAGE` | 0.008 to 0.009 |
| `test --java --json` with the agent of JaCoCo, one suite | 3.68 to 6.22 |
| `org.jacoco.cli report`, one suite | 0.81 to 1.12 |
| `coverage jacoco`, one suite | 0.65 to 0.84 |
| `java --classes` (the 21 programs of the batch, javac) | 2.81 to 4.33 (0.71 when the copybook is broken) |
| the batch run in Java with `COBALTITE_INPUT` | 0.43 to 0.58 |
| `org.jacoco.cli report` of the batch | 0.41 to 0.49 |
| `coverage jacoco` of the batch | 0.74 to 0.90 |
| `analyze` (the whole project: 24 units, 3488 lines) | 0.59 to 0.74 |
| `analyze --base` (the upper layer from the previous phase) | 0.60 to 0.71 |
| `layout` (24 programs, 448 items) | 0.53 to 0.58 |
| `IMPORT DATABASE` (the base) | 0.27 |
| `schema.sql` (165 statements) | 0.75 |
| `apply.sql` of an upper layer | 0.15 to 2.83 |
| one ArcadeDB query | 0.001 to 0.002 |
| a phase | 24.4 to 43.8 |
| all seven phases | 245.8 |

The run was while the build machine was busy with other sessions (load average 60); the times are
about a quarter more than those of the run on main b1cb59001, which are in the table of that run's
report in git history. ArcadeDB's start is 0.06 s when its container already runs with the
setting. The `apply.sql` times follow the size of the upper layer: 90 statements for one program
(0.15 s), 458 for a deletion (0.84 s), and 1666 to 1805 for six or seven units (1.3 to 2.8 s).

### Diagnostics: positions, IDs and COPY chains

- In the mistake phase `check --json` gives 15 diagnostics and exit 1: 6 `check.data.picture`, 6
  `check.layout.length` and 3 `check.names.undefined`. 12 of them are in `copy/ORDLINE.cpy` and
  all 12 have `copy`: the COPY statements of each program which copies it, such as `ORD001.cbl`
  line and column. All 15 positions have a relative file, line and column from 1, and every ID is
  `check.<group>.<name>`.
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
24 programs, 384 statements, 96 branches, 54 decisions (with the conditions and the MC/DC vectors
of C2) and 11 procedures. All 545 positions have `file`, `line`, `column` and `copy`; the 6
statements of `copy/FOOTER.cpy`, which ORD001 copies into its procedure division, all have the
COPY chain. `coverage report` writes text, LCOV, JaCoCo XML and Cobertura in 6 ms each. The text
lines of the copybook are those of the copybook, as docs/coverage.md says.

#### Compiled programs

`cobaltite compile --project . --coverage --clang /usr/bin/clang --native-lib libcobaltite_native.a -o
orders <all sources>` makes one program of all 24 in 1.9 to 2.3 s. Run with `COBALTITE_INPUT=input/ORD001.toml`
and `COBALTITE_COVERAGE=destfile=...`, it writes the same report and output as `run` in 0.008 s,
and a file of coverage with the same ids, hashes and counts of statements, branches and procedures
as the interpreter's, in every phase in which it compiles (the drill compares them program by
program). It has the 54 decisions of the interpreter too, with their conditions and MC/DC vectors.
Its 545 positions all have `file`, `line`, `column` and `copy`; the 6 of `copy/FOOTER.cpy` have
the chain. When a copybook is broken, `compile` refuses with exit 1 and the
position of a statement, and writes nothing.

#### Java

`cobaltite test --java` of each suite runs with the agent of JaCoCo 0.8.16, from Maven Central with
the SHA-1 of the repository checked (agent `4325ec32eef129534b61041814d25ec88e3023ce`, command line
`00718402b9bf534b3c8dceb66408b3c568907e64`), under the Eclipse Public License 2.0:

    JAVA_TOOL_OPTIONS="-javaagent:org.jacoco.agent-0.8.16-runtime.jar=destfile=out/TESTMATH.exec,append=true,classdumpdir=out/TESTMATH-classes" \
      cobaltite test --java --json --project . -report:noprintfile src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl
    java -jar org.jacoco.cli-0.8.16-nodeps.jar report out/TESTMATH.exec --classfiles out/TESTMATH-classes \
      --sourcefiles . --xml out/TESTMATH.xml
    cobaltite coverage jacoco out/TESTMATH.xml out/TESTMATH-classes -o out/TESTMATH-mapped.json \
      --project . src/tests/TESTMATH.cbl src/common/UTIL001.cbl src/common/UTIL002.cbl

- The three suites pass in Java as they do in the interpreter, 4, 3 and 3 test cases, in 3.7 to 6.2 s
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
  hash. For the three suites it gives 3, 4 and 5 programs, 42, 39 and 106 statements (30, 27 and
  92 executed), 0, 0 and 1 procedure and 12, 13 and 19 branches, in 0.65 to 0.84 s each; all 54,
  52 and 126 positions have `file`, `line`, `column` and `copy`. A count is 1 or 0, as JaCoCo
  tells whether, not how often, and the file has no decisions.
- The batch, run in Java with the same input as `run`, gives the same output (204 bytes, the same
  hash) and the same report file. `cobaltite java --project . --classes` translates its 21
  programs in 2.8 to 4.3 s; the Java run takes 0.43 to 0.58 s, `org.jacoco.cli report` 0.41 to
  0.49 s, and `coverage jacoco` 0.74 to 0.90 s. The mapped file has 21 programs, 267 statements
  (230 executed), 10 procedures and 54 branches; its 331 positions all have `file`, `line`,
  `column` and `copy`, and the 6 in `copy/FOOTER.cpy` have the chain.
  - The run needs the description of the input without `[files]`, which a program in Java
    refuses: the SQL answers are read from `COBALTITE_INPUT`, and the files come from the
    environment variables which Micro Focus reads for the names after ASSIGN, `dd_ORDERIN` and
    `dd_REPORTOUT`.
- Against `run --coverage` of the same program and input (JaCoCo says whether, so a count of run
  is compared as 1 if it is more than 0), everything the mapped file lists is there with the same
  count: 267 of 267 statements, 10 of 10 procedures, 54 of 54 branches, none different, in every
  phase in which the batch runs (261 statements after the deletion of ORD009). What `run` has
  and the mapped file has not:
  - 10 statements without Java code of their own (4 `CONTINUE`, 6 `GOBACK`), left out as
    docs/coverage.md says;
  - 1 procedure, `paragraph:ORD005//CHECK-ONE` (count 10), the gap in the table above: its
    statements are mapped, but the paragraph itself is left out;
  - 10 branches with Java code, all the `false` edge of an `IF` without `ELSE` after a test which
    ran, and 10 edges without code (`loop-exit`, `WHEN` ...): left out, as docs/coverage.md says.
  - The mapped file has no decisions: JaCoCo has no C2 or MC/DC.
- The sample's packed items have `VALUE 0`, put in for the defect of Java in the table above. Since
  batch 141 the reproduction of the defect (a packed item without `VALUE` which a called program
  sets) passes in Java as in the interpreter; the sample was not run without the workaround.

### The graph and ArcadeDB

`analyze` of the generated project writes format 7: 24 binary units, `units/<unit>.cgu.gz`, and a
`graph.ndjson` of 3488 lines. Its vertices are 24 Program, 1 Routine (`routine:MFU_ASSERT_FAIL_Z`, `kind: "unit-test"`), 10
Copybook (the 9 of `copy/` and `<builtin>/mfunit/mfunit.cpy`, `builtin: true`), 11 Paragraph, 384
Statement, 157 BasicBlock, 448 DataItem, 2 FileDescription, 2 File, 5 Table and 13 Column; its edges
are 395 CONTAINS, 28 COPIES, 157 HAS_BLOCK, 172 FLOWS_TO, 5 PERFORMS, 197 DEFINES, 253 HAS_PART, 1
REDEFINES, 1 OVERLAPS, 2 ASSIGNED_TO, 2 HAS_RECORD, 510 USES, 485 REACHES, 8 READS, 10 WRITES, 41
CALLS and 164 PASSES, 2431 in all. Every vertex with a position has `file`, `line` and `column`,
and `copy` when it has COPY statements (an empty list is left out); the 208 vertices of
the copybooks all have the chain; no edge names a vertex which is not there; vertices come before
edges.

Each DataItem vertex also has `offset`, the bytes from the start of its level 01 or 77 item, and
`length`, the bytes of one occurrence (format 7). The drill compares them with `cobaltite layout`
in every phase, item by item: the same numbers for every item (448 of 448 in the generated
project), `offset_varies` where layout shows `~`, `assumed: ["layout"]` where it shows `!`,
and neither where it shows `?` (in the broken copybook, 30 items; the graph has
`unknown: ["layout"]` there).

The base layer goes into ArcadeDB 26.12.1 with `IMPORT DATABASE orders_drill
file:///import/orders_drill.ndjson` on the server endpoint (0.27 s), when the server
was started with `-Darcadedb.server.restoreImportAllowLocalUrls=true`, which `tools/arcadedb.sh`
now sets. Without the setting the server refuses the `file://` URL (HTTP 403,
`RestoreImportUrlNotAllowedException`); the two ignored tests of graph.rs pass with it. `schema.sql`
(165 statements) takes 0.75 s. The ten base queries answer in 0.001 to 0.002 s each:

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

`analyze --base <previous>/manifest.json` measures each phase from the previous phase. Each
upper layer lists its units in `changes.json`, and writes `units/<unit>.cgu.gz` only for those it
changed or added; the drill checked that both are the same. Its `apply.sql` ran on the base
database, after the previous phase's upper layer, and the queries show each change there.

| Phase | `changed` | `added` | `removed` | Why | `analyze --base` |
|---|---|---|---|---|---|
| change-program | ORD010 | | | the edit | 0.61 s, 1 unit written |
| change-copybook | ORD001, ORD002, ORD003, ORD004, ORD008, ORD011, TESTORD | | | the 7 units which copy ORDHEAD | 0.63 s, 7 units |
| delete-program | ORD003, TESTORD | | ORD009 | the edits of ORD003 and TESTORD | 0.71 s, 2 units |
| add-program | ORD001 | ORD012 | | the edit of ORD001, and the new program | 0.64 s, 2 units |
| mistake-in-copybook | ORD001, ORD002, ORD003, ORD005, ORD008, TESTORD | | | the 6 units which copy ORDLINE | 0.60 s, 6 units |
| fixed | ORD001, ORD002, ORD003, ORD005, ORD008, TESTORD | | | the same 6 | 0.60 s, 6 units |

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
