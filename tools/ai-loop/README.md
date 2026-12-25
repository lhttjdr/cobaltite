# The AI loop: sample project and rehearsal

`cobaltite` is built for an AI to develop COBOL: the loop is edit, then `check --json`,
`lint --json`, `format`, `run --json` or `test --json`, coverage, and `analyze` for the
CFG/DFD of the graph database. This folder holds the rehearsal of that loop on a made-up
project, and `gen.py` which writes the project. The conclusions are in docs/ai/ai-loop.md.

- `gen.py`: writes the Harbor Books order batch (Micro Focus COBOL, fixed format, Pro*COBOL
  with answered SQL, MFUnit tests) into `--out`, or checks with `--check` that `sample/` is
  what it writes. 24 programs, 9 copybooks, 6 orders.
- `sample/`: the project which `gen.py` writes, committed to read.
- `drill.py`: one round of an AI changing the project (a program, a copybook, a deleted
  program, an added program, a mistake in a copybook and its fix), running the tools at each
  phase and recording exit codes, times, whether the JSON parses, and the positions, IDs and
  COPY chains of the diagnostics. It also compares the `offset` and `length` of the DataItem
  vertices of the graph (format 7) with `cobaltite layout`, maps JaCoCo's report of the Java
  runs back to COBOL lines with `cobaltite coverage jacoco`, and compares the batch's mapped
  counts with those of `run --coverage`. It checks `analyze --level control` (the full graph
  without Definitions, DEFINES_INTO and REACHES) and `--level summary` (the interface and
  skeleton of the programs) against
  the full graph, and that the literal SQL of `EXECUTE IMMEDIATE` in SQL005 has its WRITES and
  READS edges to a table and a column (format 9). It writes `report.json` and `report.md` to
  `--report`.
- `report/`: the report of the last rehearsal (docs/ai/ai-loop.md reads it), and `measure.json` and
  `measure.md` of the last measurement.
- `measure.py`: where the time of the loop goes on programs of real size (made-up Pro*COBOL
  repositories for Micro Focus from `parse_speed write-corpus`, 3,000 to 30,000 lines a program,
  and this sample). It times the commands as an agent runs them, each a process, with their peak
  RSS, and runs `loop_phases` (an example of cobaltite-backend), which splits one cycle of a
  process that stays up into lexing with the copybooks, parsing with what was kept, the semantic
  model, its diagnostics and the graph unit, after a statement, a paragraph, a data item or a
  copybook is changed. The conclusions are in docs/ai/ai-loop.md, "Is reparsing the bottleneck?".
  `--redo-copybook` runs only the sample, the copybook step (one round, `--no-graph`) and a perf
  profile of the 10,000-line program again, into the `measure.json` of `--report`.

  ```sh
  cargo build --locked --release -p cobaltite-cli
  cargo build --locked --release -p cobaltite-parser --example parse_speed
  cargo build --locked --release -p cobaltite-backend --example loop_phases
  T=target/release
  python3 tools/ai-loop/measure.py --binary $T/cobaltite --parse-speed $T/examples/parse_speed \
    --phases $T/examples/loop_phases --work /tmp/ai-loop-measure --report tools/ai-loop/report
  ```
- `lsp_latency.py`: the latency of the language server per edit on the same made-up repositories
  (1,000, 3,000, 10,000 and 30,000 lines). It drives `cobaltite-lsp` on standard input and output
  (`didOpen`, then three edits each at the start, middle and end (`--rounds`, default 3) as
  `didChange`, each timed until its `publishDiagnostics`; typing: eight edits `--gap` ms apart (default 150), the latency of the last and how many before it were analyzed anyway; `documentSymbol`, `definition`, `hover`, `completion`; peak memory), and
  runs `lsp_phases` (an example of cobaltite-lsp) on the same versions of the text to split each
  edit into parse, semantic model, names, index entry and call check. It writes
  `lsp-latency.json` and `lsp-latency.md` to `--report`. The conclusions are in
  docs/execution/performance.md, "Language server: latency per edit" and "the wait before an analysis" (reports `report/lsp-pause-{before,after}.md`). Linux only (it reads `/proc`).
  `--work` is removed first: only a folder made by an earlier run (with `.lsp-latency-work`) or
  an empty one; any other folder is refused.

  ```sh
  cargo build --locked --release -p cobaltite-lsp --bin cobaltite-lsp --example lsp_phases
  cargo build --locked --release -p cobaltite-parser --example parse_speed
  T=target/release
  python3 tools/ai-loop/lsp_latency.py --lsp $T/cobaltite-lsp --phases $T/examples/lsp_phases \
    --parse-speed $T/examples/parse_speed --work /tmp/lsp-latency --report tools/ai-loop/report
  ```

On the build machine (Linux, with Docker for ArcadeDB):

```sh
python3 tools/ai-loop/gen.py --check
cargo build --locked -p cobaltite-cli -p cobaltite-native
python3 tools/ai-loop/drill.py --binary target/debug/cobaltite --jacoco ~/jacoco \
  --work /tmp/ai-loop-drill --report tools/ai-loop/report
```

- `compile --coverage` needs clang (`--clang`, else the one on the PATH) and the runtime library
  beside the binary (`--native-lib`, else `libcobaltite_native.a` there).
- Java coverage needs javac, java and a folder (`--jacoco`) with the JaCoCo agent and command line from
  Maven Central, checked against the `.sha1` beside them; the batch is translated with
  `cobaltite java --classes` and run in Java with the description of the input without its
  `[files]` section (a program in Java refuses it) and the files by the environment variables
  Micro Focus reads, `dd_ORDERIN` and `dd_REPORTOUT`:

  ```sh
  V=0.8.16; mkdir -p ~/jacoco && cd ~/jacoco
  for a in org.jacoco.agent/$V/org.jacoco.agent-$V-runtime.jar org.jacoco.cli/$V/org.jacoco.cli-$V-nodeps.jar; do
    f=$(basename $a); curl -sfLO https://repo1.maven.org/maven2/org/jacoco/$a
    test "$(sha1sum $f | cut -d' ' -f1)" = "$(curl -sfL https://repo1.maven.org/maven2/org/jacoco/$a.sha1)" || echo "$f: SHA-1 differs"
  done
  ```
  - `cobaltite layout` takes no `--project`: the drill passes the project's settings as options
    (`--dialect MF --format fixed -I copy --preprocess --sql oracle`).
- A step whose tool is missing is recorded as skipped, with why.

The graph files are gzip (format 8 on): the drill reads `graph.ndjson.gz` as the manifest names
it, imports `graph.ndjson.gz` into ArcadeDB by `IMPORT DATABASE`, and writes the upper layer
with `--apply-sql` for its `apply.sql`.

`drill.py` starts ArcadeDB with `tools/arcadedb.sh`; with `--no-arcadedb` it leaves the import
and the queries out. The container is started again when it runs without
`arcadedb.server.restoreImportAllowLocalUrls`, which `IMPORT DATABASE file:///...` needs.
