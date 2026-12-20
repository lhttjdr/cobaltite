# The AI loop: a rehearsal on a sample project

An AI developing COBOL uses `cobaltite` as its feedback: it edits, then reads `check --json` and
`lint --json` for what is wrong, `format` for the layout, `run --json` and `test --json` for the
outcome, coverage for what the run executed, and `analyze` for the graph of the database. This
page is the rehearsal of that loop on a made-up project, Harbor Books, through one round of
changes. The project, its generator and the drill are in [tools/ai-loop](../tools/ai-loop/README.md),
and the numbers below are of [tools/ai-loop/report/report.json](../tools/ai-loop/report/report.json),
run on main 1076befb3 with the debug build.

**Conclusion.** Every operation of the loop works end to end on the sample: after each change the
AI gets exit codes, JSON which parses, diagnostics whose IDs, positions and COPY chains are
complete, coverage whose positions carry the COPY chain, and a graph whose incremental upper layer
writes only the units which changed (1 of 24 for a program, 7 of 24 for a copybook, 6 of 24 for
the copybook with a mistake). A phase of the loop takes about 8.6 to 12.4 seconds with the debug
build, most of it in `check` and `lint` (about 1.7 to 2.0 seconds each). The rehearsal found these
defects:

| What | Who | Status |
|---|---|---|
| `run --json` and `test --json` gave no `copy` for the lowering errors in a copybook (`run.program.not-executable`) | json output | fixed here: `cobaltite-ir` gives them the COPY chain by the line of the copybook (6dd5fcab0) |
| `tools/arcadedb.sh` started ArcadeDB 26.12.1 without `arcadedb.server.restoreImportAllowLocalUrls`, so importing a `file://` URL failed with HTTP 403 | analyze (8a) | fixed here in `tools/arcadedb.sh` (1fa4e5ca1); the two ignored ArcadeDB tests of `graph.rs` pass with it |
| The base layer has no `Copybook` vertices and no `COPIES` edges, though docs/graph-export.md lists both | analyze (8a) | open, in [todo.md](todo.md#ai-loop-rehearsal-2026-12-20) |
| The edges of files and tables are labelled `READs` and `WRITEs`, not `READS` and `WRITES` as the doc says; a call of the built-in MFUnit routine `MFU_ASSERT_FAIL_Z` makes a `Program` with no `source` and `analysed: false` | analyze (8a) | open, in todo |
| `format --project .` is refused: `--project is only for check, lint, run, ir, sql, java, compile, export, find and analyze` | formatter (8f) | open, in todo |
| The new rule `lint.sql.unchecked` (from batch 133) reported 7 warnings on the SQL programs | sample | fixed here: the SQL programs have `WHENEVER SQLERROR GO TO SQL-ERROR` (be35cece8) |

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
3. `cobaltite format --check <sources>`, then `format` if anything would change, then `--check` again
4. `cobaltite run --json --project . --input input/ORD001.toml <sources>` with
   `COBALTITE_COVERAGE=destfile=...,append=false,sessionid=...`, then `cobaltite coverage report`
   in text, LCOV, JaCoCo XML and Cobertura
5. `cobaltite test --json --project . -report:noprintfile <suite> <the programs it calls>` for each
   of the three suites
6. `cobaltite analyze --project . -o <dir>`, and `analyze --base <previous ./manifest.json>` when
   there is a previous phase
7. ArcadeDB: in the first phase `tools/arcadedb.sh`, `IMPORT DATABASE`, `schema.sql` and nine
   queries; in the other phases `apply.sql` of the upper layer, then the queries which show it

For each step it records the exit code, the time, whether the JSON parses, the diagnostics by ID,
severity and position, whether every position has `file`, `line`, `column` and `copy`, how many
diagnostics are in a copybook and how many of those have a non-empty COPY chain, the coverage
counts, the graph's vertices and edges, the units which the upper layer wrote, and the rows of the
queries.

### The phases

| Phase | The change (written as the AI writes it, laid out by `format`) | check | lint | format | run | test | analyze |
|---|---|---|---|---|---|---|---|
| initial | as generated | 0 | 0 | would change 24, formats them | 0 | 3 suites pass | 0 |
| change-program | ORD010: free freight from 300.00 on | 0 | 0 | 0 | 0 | pass | 0 |
| change-copybook | ORDHEAD: new `05 ORD-PRIORITY` after ORD-CLASS | 0 | 0 | 0 | 0 | pass | 0 |
| delete-program | ORD009 deleted; ORD003 no longer calls it; TESTORD expects 75.00 | 0 | 0 | 0 | 0 | pass | 0 |
| add-program | new ORD012 SURCHARGE (priority R pays 5.00 more); ORD001 reads the priority and calls it; order 2 is rush (the report of order 2 goes from $71.75 to $76.75) | 0 | 0 | would change 2 (ORD001, ORD012), formats them | 0 | pass | 0 |
| mistake-in-copybook | ORDLINE: `PIC 9(3` without its period | 1 | 1 | 0 | 1, `not-run` | TESTMATH pass, TESTFMT pass, TESTORD 36 | 0 |
| fixed | ORDLINE back to `PIC 9(3).` | 0 | 0 | 0 | 0 | pass | 0 |

`format --check` lists what the AI did not lay out (24 files at first, 2 in add-program); `format`
changes it, and the next `--check` is 0, which shows idempotence too.

### Times

Debug build on the EC2 build machine (c7a.32xlarge), in seconds; the first run of a command also
reads the binary from disk.

| Step | Time |
|---|---|
| `check --json` | 1.68 to 1.95 |
| `lint --json` | 1.67 to 2.03 |
| `format --check` | 0.73 to 0.76 |
| `format` (in place) | 0.74 to 0.75 |
| `run --json` with `COBALTITE_COVERAGE` | 0.76 to 0.77 |
| `coverage report`, each format | 0.006 |
| `test --json`, one suite | 0.56 to 0.62 |
| `analyze` (the whole project: 24 units, 3428 lines) | 0.63 to 0.67 |
| `analyze --base` (the upper layer from the previous phase) | 0.60 to 0.63 |
| `IMPORT DATABASE` (the base, with `schema.sql`) | 0.27 + 0.84 |
| `apply.sql` of an upper layer | 0.15 to 3.03 |
| one ArcadeDB query | 0.001 to 0.007 |
| a phase | 8.6 to 12.4 |
| all seven phases | 74.4 |

ArcadeDB's start is 0.07 s when its container already runs with the setting, and 4.4 s when the
container has to start. The `apply.sql` times follow the size of the upper layer: 90 statements
for one program (0.15 s) to 2164 for the deletion, whose upper layer has 10 units (3.0 s).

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
24 programs, 382 statements, 96 branches, 54 decisions (with the conditions and the MC/DC vectors
of C2) and 11 procedures. All 543 positions have `file`, `line`, `column` and `copy`; the 6
statements of `copy/FOOTER.cpy`, which ORD001 copies into its procedure division, all have the
COPY chain. `coverage report` writes text, LCOV, JaCoCo XML and Cobertura in 6 ms each. The text
lines of the copybook are those of the copybook, as docs/coverage.md says.

Not exercised here: `compile --coverage`, and coverage of Java programs (not in main yet).

### The graph and ArcadeDB

`analyze` of the generated project writes 24 units and 3428 lines: 25 Program (24 of them the
programs of the project and one `MFU_ASSERT_FAIL_Z`, the built-in routine of mfunit.cpy, with no
source and `analysed: false`), 11 Paragraph, 382 Statement, 157 BasicBlock, 448 DataItem, 2
FileDescription, 2 File, 5 Table and 13 Column vertices; 393 CONTAINS, 157 HAS_BLOCK, 172
FLOWS_TO, 5 PERFORMS, 197 DEFINES, 253 HAS_PART, 1 REDEFINES, 1 OVERLAPS, 2 ASSIGNED_TO, 2
HAS_RECORD, 508 USES, 480 REACHES, 8 READs, 10 WRITEs, 30 CALLS and 164 PASSES edges, 2383 in
all. Every vertex with a position has `file`, `line`, `column` and `copy`; the 208 vertices of
the copybooks all have the COPY chain; no edge names a vertex which is not there; vertices come
before edges.

There is no `Copybook` vertex and no `COPIES` edge, although docs/graph-export.md lists both: a
query for the copybooks of ORD001 returns nothing. The labels of the file and table edges are
`READs` and `WRITEs` with a lower-case `s`, which the doc writes as `READS` and `WRITES`.

The base layer goes into ArcadeDB 26.12.1 with `IMPORT DATABASE orders_drill
file:///import/orders_drill.ndjson` on the server endpoint (0.27 s for 1.1 MB), when the server
was started with `-Darcadedb.server.restoreImportAllowLocalUrls=true`, which `tools/arcadedb.sh`
now sets. Without the setting the server refuses the `file://` URL (HTTP 403,
`RestoreImportUrlNotAllowedException`); the two ignored tests of graph.rs pass with it. `schema.sql`
(160 statements) takes 0.84 s. The nine base queries answer in 0.001 to 0.007 s each:

| Query | Answer |
|---|---|
| number of programs | 25 |
| programs called by ORD001 | ORD002, ORD003, ORD004, ORD005, ORD006, ORD008, ORD011, SQL001, SQL003, SQL004, SQL005 |
| units which call UTIL002 | `src/batch/ORD008.cbl`, `src/tests/TESTMATH.cbl` |
| statements which read CUSTOMER | 1 |
| copybooks of ORD001 | none (no `COPIES` edges) |
| blocks of ORD001 with the case `at-end` | 1 |
| statements which use LINE-AMOUNT of ORD003 | `statement:ORD003//#2` |
| tables | AUDIT_LOG, CUSTOMER, ORDER_HEADER, ORDER_LINE, STOCK |
| programs without a source | `program:MFU_ASSERT_FAIL_Z` |

### The incremental layer: what recomputes

`analyze --base <previous>/manifest.json` measures each phase from the previous phase. Each
upper layer lists its units in `changes.json`, and writes `units/<unit>.jsonl` only for those it
changed or added; the drill checked that both are the same. Its `apply.sql` ran on the base
database, after the previous phase's upper layer, and the queries show each change there.

| Phase | `changed` | `added` | `removed` | Why | `analyze --base` |
|---|---|---|---|---|---|
| change-program | ORD010 | | | the edit | 0.60 s, 1 unit written |
| change-copybook | ORD001, ORD002, ORD003, ORD004, ORD008, ORD011, TESTORD | | | the 7 units which copy ORDHEAD | 0.63 s, 7 units |
| delete-program | ORD001 to ORD008, ORD011, TESTORD | | ORD009 | ORD003 and TESTORD changed; the other 8 copy copybooks from `src/batch`, whose listing changed | 0.61 s, 10 units |
| add-program | ORD001 to ORD008, ORD011 | ORD012 | | ORD001 changed; the other 8 as before, from `src/batch` | 0.61 s, 10 units |
| mistake-in-copybook | ORD001, ORD002, ORD003, ORD005, ORD008, TESTORD | | | the 6 units which copy ORDLINE | 0.61 s, 6 units |
| fixed | ORD001, ORD002, ORD003, ORD005, ORD008, TESTORD | | | the same 6 | 0.61 s, 6 units |

So a changed program recomputes 1 of 24 units and a changed copybook the units which copy it. A
program added to or deleted from `src/batch` also recomputes every unit of that folder which
copies a copybook, because the key of a unit hashes the listing of the folders it looks in for
copybooks, and that listing has every file of the folder, not only copybooks. In add-program that
is 8 units which did not change (for example ORD005); if the listing kept only the copybook
extensions, they would stay as they are. The manifest of an upper layer lists all units of the
project, those of the base included, while `units/` holds only the units written.

The ArcadeDB upper layers worked the same way: after `apply.sql`, the IF of ORD010 read `300.00`,
ORD001 had `data:ORD001/ORD-HEADER.ORD-PRIORITY`, the program count was 24 without ORD009, and
`program:ORD012` was there after it was added.

### What the test runner wants as sources

`cobaltite test` takes the suite first and the programs it calls after it. Passing the other
suites as well fails with exit 42: `not supported: MFUT_MoneyText in TESTFMT, which is not the
first program, the test suite; no page tells whether the runner looks in other programs`. An AI
which runs all tests gives each suite its own callees.

## To run it again

```sh
python3 tools/ai-loop/gen.py --check
python3 tools/ai-loop/drill.py --binary target/debug/cobaltite --work /tmp/ai-loop-drill --report tools/ai-loop/report
```

The drill needs Python 3, and Docker with sudo for ArcadeDB (`--no-arcadedb` leaves that out).
