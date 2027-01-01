# The test mapping and the precheck it drives

English only, as `docs/unspecified-inventory.tsv`. The cases are in [cases/tests-for.tsv](cases/tests-for.tsv). The inventory of shared surfaces that this mapping reads is [interfaces.md](interfaces.md) and its table `design/interfaces.tsv`.

## Purpose and limits

`tools/dev/tests-for.py` answers one question for a change: which tests and checks does it need? It reads two tables: `tools/dev/tests-for.tsv` for the tests of the crate or file itself, and `design/interfaces.tsv` for the shared surfaces whose consumers must be checked on the other side (parser, run, compiled, Java, check, lint, graph, formatter, rules, docs). `tools/dev/precheck.sh` asks the same answer in its tests step, so every task's precheck runs the cross-front and cross-task checks its change can touch. `tools/dev/join_check.py` reads the same `--plan`.

The mapping does not do the following, by design:

- `COBALTITE_GOLDEN=full` with the golden suite, the whole `three_ways` run and database (`oracle:`) runs are left to the full test of a batch or to a pool run with a database; the mapping prints them and precheck names them as not run.
- `COBALTITE_THREE_WAYS` cannot select by dialect: a selection names files, tests, case ids, generated prefixes or any text. Rows of the inventory name the files and tests whose programs cover the dialects they declare (see the known gaps of [interfaces.md](interfaces.md)). A dialect-glob selector is not added.
- The three-way tables check is structural before a run; whether a row is still needed, or a difference lacks a row, is judged by the `three_ways` test on the selected programs, and for `not_yet.tsv` and `messages.tsv` a row whose programs did not run is judged only in the full run.

## Parts

| Where | What |
| --- | --- |
| `tools/dev/tests-for.py` | `Sources` reads `tests-for.tsv`; `Surfaces` reads `design/interfaces.tsv`; `Needed` collects the commands of a change and prints them in `told()`, in `--plan` and in `--check` |
| `tools/dev/tests-for.tsv` | The per-source base: one line per source file, its tests or areas; format unchanged |
| `design/interfaces.tsv` | The shared-surface inventory: `surface`, `paths`, `contract`, `consumers`, `required`, `evidence`; `tests-for.py` reads `paths` and `required` and validates every column |
| `tools/dev/precheck.py` | `text` reports `tests-for.py --check` faults (now including the surface table and `Interfaces touched`); `mapped <base>` merges the existing `crates`/`cases` plan with the mapped commands; `tables` checks the three-way and reads tables; `notes` unchanged |
| `tools/dev/precheck.sh` | `rules` also runs `precheck.py tables`; the tests step runs the `mapped` plan instead of two separate loops |
| `.claude/skills/task-work/SKILL.md` | The "Public surface" checklist and the Result block |
| `tools/dev/tests_for_test.py` | Unit tests of the reader, the selectors, the merged plan and the tables check |

## Data and states

### The inventory table

`design/interfaces.tsv` is read as [interfaces.md](interfaces.md), "Reading by tests-for.py", defines: blank lines and `#` lines are skipped, the first line is the header `surface  paths  contract  consumers  required  evidence`, and each other line is one surface. A missing `design/interfaces.tsv` is not an error: there are then no surfaces. Every matching surface row adds its `required` selectors to the change; all matching rows are collected, not only the longest prefix.

A `paths` entry is a file, a directory prefix (matches itself and paths below it, with a `/` boundary) or a glob: `*` is characters in one segment, `**` is characters across segments and `**/` is zero or more folders. A changed path matches a row when any entry matches it.

### Selectors and the commands they add

| Selector | Added to `Needed` |
| --- | --- |
| `test:<crate>` | whole crate `cobaltite-<crate>` (all its test binaries and unit tests) |
| `test:<crate>:<target>` | whole test binary `<target>` |
| `test:<crate>:<target>::<function>` | that function of `<target>` (the part before `[` is the function) |
| `three_ways:<names>` | the names, comma joined, into one `COBALTITE_THREE_WAYS=<names>` command |
| `three_ways:*` | the whole `three_ways` test, left to the full test |
| `docs` | `-p cobaltite-rules --test docs_contents --test manual_pages --test design_cases` |
| `golden:full` | `COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden` |
| `script:<path>` | `python3 <path>` |
| `oracle:<function>` | a database test of `apps/cobaltite-cli/tests/oracle.rs` |
| `tables` | `python3 tools/dev/precheck.py tables` |

Every added entry has the reason `surface <id>: <changed path>`. `three_ways:<names>` names each have the same reasons; names are merged into a single command with no duplicate name. `tables` is the selector this design adds to the grammar of [interfaces.md](interfaces.md); the rows `messages.uca`, `messages.three_ways`, `messages.not_lowered` and the new `messages.cli` use it.

### `tests-for.py --check` faults

Checked in the same run as the existing table faults, with the text:

- `design/interfaces.tsv:{n}: the header is not surface<TAB>paths<TAB>contract<TAB>consumers<TAB>required<TAB>evidence`
- `design/interfaces.tsv:{n}: {k} columns, not 6`
- `design/interfaces.tsv:{n}: surface {id} is there twice`
- `design/interfaces.tsv:{n}: surface {id} is not lowercase dotted`
- `design/interfaces.tsv:{n}: surface {id}: no consumer` and `no path` and `no required selector`
- `design/interfaces.tsv:{n}: surface {id}: consumer {c} is not one of the consumers of design/interfaces.md`
- `design/interfaces.tsv:{n}: surface {id}: path {p} matches no file of the tree`
- `design/interfaces.tsv:{n}: surface {id}: required {s} is not a selector: {s}`
- `design/interfaces.tsv:{n}: surface {id}: required {s} names no crate {crate}` / `names no test target {target} in {crate}` / `names no test {fn} in {file}` / `names no three_ways name {name}...` / `names no script {path}` / `names no oracle test {fn}`
- `design/interfaces.tsv:{n}: surface {id}: evidence {e} is not a file or a non-empty directory in the tree`
- `design/{file}:{n}: Interfaces touched names surface {id}, which the table does not have`

A `three_ways` name is valid when it is `*`, `generated::…`, a test file whose basename exists (with `::<test>` the function exists in it, or its `*` prefix), a `.cbl` file in a tests folder, a `*_cases.txt` file in a tests folder, a case id of any `*_cases.txt` or of a row of `design/cases`, or any other non-empty text (the last cannot be checked without the corpus). An `Interfaces touched` block is the lines after a heading or line `Interfaces touched:` until the next heading; every backticked lowercase dotted id on those lines must be a surface of the table.

The faults make `precheck.py text` fail before any test or program runs. `told` and `--plan` never refuse: on a faulty table `Needed` uses only the valid rows and prints a note for each faulty row, so a person sees the mapping of the rest.

### The mapped plan of `precheck.py`

`precheck.py mapped <base>` prints one line per command of the tests step, six tab-separated fields `kind  env  crate  a  b  c`:

| kind | fields |
| --- | --- |
| `cargo` | `env` is `-`; `crate`; `a` the cargo options after `-p <crate>` (`-` none, e.g. `--lib` or `--test foo -- fn`); `b`, `c` `-` |
| `cargo-env` | `env` is `VAR=value` (for the `COBALTITE_THREE_WAYS` command); `crate`; `a` the options (e.g. `--test three_ways -- three_ways`) |
| `case` | `a` the comma ids, `b` the test target, `c` the test function; run with `COBALTITE_CASES=<a>` and the `<a> <target>::<c>` line logged as today |
| `python` | `a` the command line (`python3 …`), run and counted as a pass or a failure |
| `skip` | `a` the reason; printed in the report as not run, never a failure |

The plan is the union of the existing tests step and the mapped commands, in this order:

1. The changed crates and test files of `precheck.py crates` (unchanged, except that a whole crate added below drops the narrower options of that crate).
2. The changed cases and rows of `precheck.py cases` as `case` lines (unchanged).
3. The mapped `test:<crate>:<target>` and `test:<crate>:<target>::<function>` commands not already whole or already run by a `case` line; functions already in the `case` lines are dropped.
4. The mapped `python` commands not already run by the `rules` step; `docs` (the `DOCUMENTS` command) and `tests_for_test.py`, `precheck_test.py`, `ways_test.py`, `join_check_test.py`, `branch_check_test.py` and `precheck.py tables` are run by the `rules` step and are not repeated.
5. One `cargo-env` line for the merged `COBALTITE_THREE_WAYS` names, if any.
6. `skip` lines for `golden:full`, the whole `three_ways` run (`three_ways:*`) and each `oracle:` test.

The `rules` step of `precheck.sh` gains `python3 "$here/precheck.py" tables`. The `tests` step reads the `mapped` plan in one loop: `cargo` runs `tested -p <crate> <a>` (or without options when `-`); `cargo-env` runs the same with the environment; `case` keeps the `COBALTITE_CASES` loop and the selected log; `python` runs the command and reports failure with its tail; `skip` appends `  <reason>` to the counts. The step order of `precheck.sh` stays: commit, text, check, clippy, rules, results, tests.

### The tables check

`python3 tools/dev/precheck.py tables` reads `apps/cobaltite-cli/tests/three_ways/not_yet.tsv`, `messages.tsv`, `differences.tsv` and `apps/cobaltite-cli/tests/reads/not-lowered.tsv` and fails (exit 1) with these words, one line per fault:

- not_yet: `apps/cobaltite-cli/tests/three_ways/not_yet.tsv:{n}: {k} columns, not 3 or 4`; `a cell is empty`; `way '{way}' is not compiled or java`; `the count '{x}' is not a positive whole number`; `the row is there twice (at {m})`
- messages: `apps/cobaltite-cli/tests/three_ways/messages.tsv:{n}: {k} columns, not 4`; `a cell is empty`; `way '{way}' is not compiled or java (with (not MF))`; `the row is there twice (at {m})`
- differences: `apps/cobaltite-cli/tests/three_ways/differences.tsv:{n}: {k} columns, not 3`; `a cell is empty`; `the program {p} is not generated::… or path::test#hash`; `the program {p} is in no test: {path} does not exist`; `the program {p} is in no test: {path} has no test {test}`; `the row is there twice (at {m})`
- not-lowered: `apps/cobaltite-cli/tests/reads/not-lowered.tsv:{n}: {k} columns, not 2`; `a cell is empty`; `the program {id} is in no tests/compile, tests/flow/programs or tests/graph/cases folder`
- and one closing line `the three-way and reads tables are consistent` when there is no fault.

A header line (`program`, `way`, `what differs` first cell) is skipped; `#` lines and blank lines are skipped. A difference without a row, a refusal without a `not_yet.tsv` row, a message difference without a `messages.tsv` row, and a `differences.tsv` row whose program ran with no difference fail the `three_ways` test itself on the selected programs (`judged` in `apps/cobaltite-cli/tests/three_ways.rs`, pinned by `differences_need_a_line`); the static check makes a dead or malformed row fail before any build. A `not_yet.tsv` or `messages.tsv` row no program needs is judged only in the full `three_ways` run.

## Steps

1. A task changes files. `precheck.py text` calls `tests-for.py --check` on the tree and reports any fault of `tests-for.tsv` or `design/interfaces.tsv`; on a fault the precheck ends before check, clippy, rules, results or tests run.
2. `precheck.py mapped <base>` computes `Needed` for the change: each changed file's row in `tests-for.tsv` plus every matching surface row of `design/interfaces.tsv`; it orders and deduplicates the lines as above.
3. `precheck.sh` runs the commands in that order; a failing command appends its name to the failed steps and the precheck ends red.
4. A person runs `tests-for.py` (or `--plan`, or `join_check.py`) and reads the same commands with the same reasons, the surface lines (`surface <id> (<consumers>): <changed path>`) before the commands, and the notes.

## Decisions

- **One answer for which tests a change needs.** `tests-for.py` (`Needed`) is the only place that maps a changed path to commands. `precheck.py` imports it through `ways.py`, `join_check.py` calls `--plan`, and `precheck.sh` runs the `mapped` plan; no second table or rule is kept in `precheck.py`.
- **The inventory is data, not code.** The cross-front rules live in `design/interfaces.tsv`; `tests-for.py` contains only the reader, the selector grammar and the command forms. A new shared surface or a changed consumer is a row edit, not a Python edit.
- **`tests-for.tsv` stays the per-file base.** It names the tests of a source file's own crate; surfaces add what no single file names (pinned counts, three-way selections, tables, docs parity).
- **A missing table is not a fault.** A branch without `design/interfaces.tsv` maps as before, from `tests-for.tsv` alone.
- **Three `precheck` steps own no duplicate work.** The `rules` step runs the docs tests, `every_form`, the tool tests and `tables`; the tests step skips those commands.
- **What precheck does not run is said.** `golden:full`, the whole `three_ways` run and `oracle:` are `skip` lines in the counts; the task report names them as left to the batch or a pool run.
- **Dialect coverage is by names in the rows.** The three `three_ways` dialects (Micro Focus, IBM, GnuCOBOL and the others of the corpus) are covered by the files, tests and case ids the rows list, not by a dialect selector. A row that names `three_ways:*` is left to the batch and must be replaced by a concrete selection where the change touches a front of the family below.

### Rows the mapping needs in `design/interfaces.tsv`

`tests-for.py --check` validates the rows and `tests_for_test.py` exercises the reader with the real table. For the three families of changes to run a selection in precheck (not only the whole run at batch), these row edits belong to the inventory's code slice:

| Surface | Required edit |
| --- | --- |
| `grammar.cobol` | already has `test:parser` (diagrams pinned counts), `test:rules:every_form`, `docs`, `golden:full` and `three_ways:compile.rs,arithmetic_cases.txt,strings_cases.txt,control_cases.txt,table_cases.txt,call_cases.txt,data_cases.txt,file_cases.txt,directive_cases.txt` |
| `grammar.preprocessing`, `parser.core` | already have `test:parser` and concrete `three_ways:` selections |
| `grammar.sql` | no `three_ways` selection: programs with EXEC SQL, CICS or DL/I are left out of the comparison; its tests are `test:parser:sql_syntax`, `sql_insert`, `sql_update`, `openesql`, `plsql` and the CLI case binaries |
| `ir.undefined` | already has concrete `three_ways:compile.rs,with_data.rs,file_cases.txt,arithmetic_cases.txt,data_cases.txt,table_cases.txt,call_cases.txt` |
| `ir.model` | replace `three_ways:*` with `three_ways:compile.rs,programs.rs,graph_cases.rs`; add `test:cli:reads` |
| `ir.place.size` | replace `three_ways:*` with `three_ways:compile.rs,programs.rs,files_and_calls.rs,starting_values.rs,with_data.rs` |
| `ir.lower.recursion` | add `test:cli:reads` |
| `java.translator` | replace `three_ways:*` with `three_ways:compile.rs,programs.rs,micro_focus.rs,library_routines_java.rs,arithmetic_cases.txt,strings_cases.txt,control_cases.txt,table_cases.txt` |
| `java.runtime` | replace `three_ways:*` with `three_ways:compile.rs,arithmetic_cases.txt,strings_cases.txt,table_cases.txt,directive_cases.txt,java_names.rs` |
| `java.areas` | replace `three_ways:*` with `three_ways:compile.rs,pointers.rs,files_and_calls.rs,starting_values.rs` |
| `messages.uca` | add `three_ways:unspecified.rs,policy_of_file.rs,input.rs,compile.rs` and `tables` |
| `messages.three_ways` | add `tables`; keep `three_ways:*` (the whole tables run at batch) |
| `messages.not_lowered` | add `tables` |
| `messages.cli` | new row: paths `apps/cobaltite-cli/src/run.rs`, `compile.rs`, `java.rs`, `refusals.rs`, `unspecified.rs`, `lint.rs`, `lib.rs`, `main.rs`; consumers `cli; run; compiled; java; docs; tests`; required `test:cli:input`, `test:cli:with_data`, `test:cli:settings`, `test:cli:unspecified`, `test:cli:policy_of_file`, `tables`, `three_ways:compile.rs,with_data.rs,unspecified.rs,policy_of_file.rs,input.rs`, `docs`; evidence `docs/using/` |

### Docs changes

A change of `docs/using/<page>.md` in any language already maps through `page()` of `tests-for.py` to the tests whose text names the page, including the tests that compare its code blocks across English, Chinese and Japanese, and to the `DOCUMENTS` command; the `docs.three_languages` row adds the `guide_*` tests. `precheck.py mapped` now emits these commands, so an English page changed without its translations fails the reading tests of the other languages. `precheck.py text` keeps its language check.

### Public surface checklist (`task-work` skill)

The skill gains a section "Public surface" before coding and a Result block:

- Before coding, read `design/interfaces.tsv` rows whose `paths` match the files to change and the announcements for those surfaces. Record the surface ids in the Result block `Public surface:`.
- The checklist: shared files (`tools/dev/tests-for.tsv`, `tools/dev/tests-for.py`, `tools/dev/precheck.py`, `tools/dev/precheck.sh`, ledger formats); grammar (`crates/cobaltite-grammars/*.kg`, parser sources); lowering (`crates/cobaltite-ir/src/lower.rs`, semantics); Java mirror (`crates/cobaltite-java/src/*.java` against the Rust runtime); messages (`crates/cobaltite-rules/unspecified/*.toml`, CLI message texts, the three-way tables); docs (`docs/using/*.md` in en, zh and ja).
- The Result block: `Public surface: <surface ids, or none>; changed: <shared files, tables or messages>; consumers: <dialects x fronts>`.

### Cost

The mapped commands run on the pool machine when `precheck.sh` runs there; the small checks (`precheck.py tables`, `tests-for.py`, `tests_for_test.py`, `precheck.py text|notes`) run on the development machine and take seconds. No big build runs on the development machine.

| Change | Extra commands in precheck | Rough programs (three_ways) | Where |
| --- | --- | --- | --- |
| grammar `Cobol.kg` or grammar sources | `cobaltite-grammars`, `cobaltite-parser` (diagrams and pinned counts), `cobaltite-semantics`, `cobaltite-interp`, `every_form`, docs, three_ways selection of nine files; golden full left to batch | about 6.6k (8 case files plus the programs of `compile.rs`) | pool |
| parser sources | `cobaltite-parser` all tests (diagrams), `cobaltite-semantics`, `cobaltite-core`, three_ways `compile.rs` | about 100 plus the selection's folder programs | pool |
| `crates/cobaltite-ir/src/undefined.rs` | interp and Java hostfd/programs/sql binaries, CLI `compile`, `with_data`, `file_cases`, `flow_trace`, three_ways selection of seven names | about 5k | pool |
| `crates/cobaltite-java/src/*.java` | `cobaltite-java` tests and the mapped CLI case binaries, three_ways selection of four to eight names | hundreds to about 1k, by row | pool |
| `crates/cobaltite-ir/src/lower.rs` | semantics, interp and Java programs, `reads` (not-lowered table), three_ways selection | hundreds | pool |
| rules unspecified or CLI messages | the mapped rule/CLI/Java tests, `tables` (instant, rules step), three_ways selection of four or five names | about 200 | pool |
| `docs/using` page | the reading tests of the page (as functions, about 17 binaries for `other-results.md`), docs and 11 guide tests from the row | none | pool for cargo, devbox for text |
| tables check | `python3 tools/dev/precheck.py tables` | none | devbox |

The full `three_ways` comparison (about 82k programs) and `golden` full stay for the batch merge.

## Known limits

- A `three_ways` selection cannot name a dialect; dialect-scoped grammar changes are covered by the files and tests the rows name, and a finer selection needs a change of `apps/cobaltite-cli/tests/three_ways/selection.rs`, which this mapping does not make.
- `three_ways:*` and `golden:full` are not run by a task precheck; the report names them as left to the full test, and the full test of the batch runs them.
- A row of `not_yet.tsv` or `messages.tsv` that no program needs any more is found only in the full `three_ways` run; a selection cannot prove the row unused because the programs outside it may still need it. A `differences.tsv` row whose program ran with no difference fails in the selection.
- A `three_ways` name that is plain text is not checked statically; if it names no program, `three_ways` fails with its own message before running anything.
- The prose numbers of the compatibility notes are not machine-read (see the known gaps of `design/interfaces.md`); `diagrams` fails with the pinned counts and names the notes to change.
- The `Public surface` checklist and announcements are text and service rules; the checklist is checked by `tests_for_test.py` reading the skill file, the announcements are outside this mapping.

## Interfaces touched

- `tooling.tests_for` (consumers: tooling, tests, docs): `tools/dev/tests-for.py`, `tools/dev/tests-for.tsv`, `tools/dev/tests_for_test.py`, `tools/dev/precheck.py`, `tools/dev/precheck.sh`; tests: `tools/dev/tests_for_test.py`; pin: `design/cases/tests-for.tsv`, `design/tests-for.md`.
- `tooling.interfaces` (consumers: design, tooling, tests): `design/interfaces.tsv` rows edited as listed above; tests: `tools/dev/tests_for_test.py`; pin: `design/interfaces.md`.
