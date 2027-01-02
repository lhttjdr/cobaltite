# AGENTS.md

Guidance for coding agents working in this repository. People should start with
[README.md](README.md).

## What this is

Cobaltite reads, analyses, executes and translates COBOL programs. The parser began
as a Rust port of Koopa, an island parser: it parses what the grammar knows and skips
what it does not. On top of it are semantics (record layouts, names, flow, data use),
an interpreter (`cobaltite run`), translation to Java, native compilation with LLVM,
a desktop application (Tauri), a language server and a VS Code extension.

The folder is still called `koopa-rs`. The project is called **Cobaltite**.

## Layout

| Path | Contents |
| --- | --- |
| `crates/` | Libraries. The README's "Crates" table says what each does |
| `apps/cobaltite-cli` | The `cobaltite` command. Also holds the golden and NIST tests |
| `apps/cobaltite-gui` | The desktop application (Tauri 2, needs Node.js 20 or later) |
| `apps/cobaltite-lsp`, `apps/cobaltite-vscode` | The language server and its VS Code extension |
| `crates/cobaltite-grammars/kg` | The `.kg` grammars, parsed by the build step of the crate; a user's own files at run time |
| `crates/cobaltite-rules` | What compilers do differently, as rule files |
| `reference/` | Vendor manuals and standards: the evidence for every claim |
| `testdata/koopa` | Koopa's grammar tests |
| `tools/` | Golden-file generators, the AI-loop drill, database helper scripts, and the service which keeps the maintainers' work (`tools/pm`, a workspace of its own; the build pool's machines, the ledger and its board, chat and code reading) |
| `design/` | Detailed design: how each area works and its table of cases |
| `docs/` | Docs in English, with translations in `docs/zh` and `docs/ja` |
| `vendor/oracle`, `vendor/odpic-sys` | Patched copies of the crates `oracle` and `odpic-sys`, outside the workspace |

## Building and testing

```
cargo check --locked --workspace --tests
cargo test --locked -p <crate>
COBALTITE_GOLDEN=full cargo test --locked --release   # the whole COBOL 85 suite
```

- Test only what the change touches. Run the full suite once, at integration.
- Grammar or parser changes: run with `COBALTITE_GOLDEN=full` and `--no-fail-fast`,
  and also run `-p cobaltite-semantics -p cobaltite-interp` and the NIST tests
  ([apps/cobaltite-cli/tests/nist.rs](apps/cobaltite-cli/tests/nist.rs)).
- `apps/cobaltite-cli/tests/three_ways.rs` runs the programs of the tests (not NIST, `EXEC SQL`, CICS or DL/I)
  with `run`, `compile` and `java` and compares them. A difference has a line with its cause in `three_ways/*.tsv`
  ([design/three-ways.md](design/three-ways.md)).
- `COBALTITE_RUN_RESULTS=1 cargo test -p cobaltite-cli --test three_ways results_of_run -- --nocapture` names each of these programs
  whose result with `run` a change altered, not those with `EXEC SQL`, CICS or DL/I. Tell each one that is meant in a line of
  the commit message: `Changed-results: <dialect, file or file::test>: <why, or the page of the guide>`. `tools/dev/precheck.sh`
  checks it; a dialect alone in an earlier commit covers no change of yours. Only a batch replaces the list
  `three_ways/results.tsv` ([design/three-ways.md](design/three-ways.md)).
- A crashed test binary prints no `FAILED`. When you filter output, also grep for
  `error:`, `overflow` and `signal`.
- Many tests compare results with Java Koopa. They need its sources in `../koopa`,
  or in the folder that `KOOPA_JAVA` names.
- Some tests need GnuCOBOL (`COBALTITE_COBC`), Oracle (`COBALTITE_ORACLE`, see
  `tools/oracle-test.sh`) or ArcadeDB. Without them those tests skip.
- In the maintainer's setup, builds and tests run on a remote build machine, not
  on the workstation.

## Rules for changes

### Evidence

- Every feature, refusal, directive and value needs a test. The test names the
  manual and the page ID it comes from. Docs alone are not done.
- Manuals are the evidence. If a manual is silent or unclear, search other
  manuals and versions first. Record what was searched in
  [docs/evidence/README.md](docs/evidence/README.md). Refuse only after that.
- Never compare behaviour with vendor compilers (IBM, Micro Focus, Fujitsu,
  Hitachi). GnuCOBOL, with any `-std`, is fine. Large open-source COBOL projects
  with their own tests are good oracles too.
- When docs cite a page ID, run `cargo test -p cobaltite-rules --test manual_pages`.
- Micro Focus and Pro*COBOL come first.

### Correctness

- Fix the defect itself. Do not add a fallback that only hides it.
- When the interpreter cannot execute something, it says so and executes nothing.
  It does not guess.
- The Java runtime is pure Java (no JNI). Where it implements the same rules as
  the Rust side (for example `EXEC SQL`), cross-check tests keep the two equal.

### Docs

- Docs are in three languages. A change to `docs/X.md` goes to `docs/zh/X.md` and
  `docs/ja/X.md` in the same commit. `docs/evidence/` and `design/` are English only.
- In Chinese and Japanese text, put a half-width space between CJK characters and
  Latin letters, digits or code.
- Put the conclusion first, then the evidence as a list, one subject per
  paragraph. No walls of text. Search records go in `docs/evidence/README.md`.
- When support changes, update the version tables in
  [docs/dialects/compatibility/README.md](docs/dialects/compatibility/README.md) (all three languages) in the same
  commit.
- Write conclusions only: what holds now, not how it came about. No history ("since
  <date>", "was fixed"), no ids of ledger tasks. Open work lives in the maintainers'
  work ledger; the docs say "not yet" with the reason.
- After a change to the syntax specs or lists, regenerate the diagram overview with
  `COBALTITE_WRITE_OVERVIEW=1` and commit the generated pages.

### Commits

- `cargo check --locked --workspace --tests` must show no new warnings. A test
  inserted in the wrong place can take another test's `#[test]` attribute.
- A dependency change commits `Cargo.lock` along with `Cargo.toml`.
- Do not commit a red tree, not even work in progress. Branch tips get merged in
  batches, and one failing commit fails the whole batch.
- Do not commit `.env`, keys or other secrets.
