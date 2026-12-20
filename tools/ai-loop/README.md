# The AI loop: sample project and rehearsal

`cobaltite` is built for an AI to develop COBOL: the loop is edit, then `check --json`,
`lint --json`, `format`, `run --json` or `test --json`, coverage, and `analyze` for the
CFG/DFD of the graph database. This folder holds the rehearsal of that loop on a made-up
project, and `gen.py` which writes the project. The conclusions are in docs/ai-loop.md.

- `gen.py`: writes the Harbor Books order batch (Micro Focus COBOL, fixed format, Pro*COBOL
  with answered SQL, MFUnit tests) into `--out`, or checks with `--check` that `sample/` is
  what it writes. 24 programs, 9 copybooks, 6 orders.
- `sample/`: the project which `gen.py` writes, committed to read.
- `drill.py`: one round of an AI changing the project (a program, a copybook, a deleted
  program, an added program, a mistake in a copybook and its fix), running the tools at each
  phase and recording exit codes, times, whether the JSON parses, and the positions, IDs and
  COPY chains of the diagnostics. It writes `report.json` and `report.md` to `--report`.
- `report/`: the report of the last rehearsal (docs/ai-loop.md reads it).

On the build machine (Linux, with Docker for ArcadeDB):

```sh
python3 tools/ai-loop/gen.py --check
cargo build --locked -p cobaltite-cli
python3 tools/ai-loop/drill.py --binary target/debug/cobaltite --work /tmp/ai-loop-drill --report tools/ai-loop/report
```

`drill.py` starts ArcadeDB with `tools/arcadedb.sh`; with `--no-arcadedb` it leaves the import
and the queries out. The container is started again when it runs without
`arcadedb.server.restoreImportAllowLocalUrls`, which `IMPORT DATABASE file:///...` needs.
