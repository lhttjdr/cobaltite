# The test mapping and the precheck it drives

English only, as `docs/unspecified-inventory.tsv`. The cases are in [cases/tests-for.tsv](cases/tests-for.tsv). The inventory of shared surfaces that this mapping reads is [interfaces.md](interfaces.md) and its table `design/interfaces.tsv`.

## Purpose and limits

`tools/dev/tests-for.py` answers one question for a change: which tests and checks does it need? It reads two tables: `tools/dev/tests-for.tsv` for the tests of the crate or file itself, and `design/interfaces.tsv` for the shared surfaces whose consumers must be checked on the other side (parser, run, compiled, Java, check, lint, graph, formatter, rules, docs). `tools/dev/precheck.sh` asks the same answer in its tests step, so every task's precheck runs the cross-front and cross-task checks its change can touch. `tools/dev/join_check.py` reads the same `--plan`.

The mapping does not do the following, by design:

- `COBALTITE_GOLDEN=full` with the golden suite, the whole `three_ways` run and database (`oracle:`) runs are left to the full test of a batch or to a pool run with a database; the mapping prints them and precheck names them as not run (`skip` lines).
- `COBALTITE_THREE_WAYS` cannot select by dialect: a selection names files, tests, case ids, generated prefixes or any text. Rows of the inventory name the files and tests whose programs cover the dialects they declare (see the known gaps of [interfaces.md](interfaces.md)). A dialect-glob selector is not added.
- The three-way tables check is structural before a run; whether a row is still needed, or a difference lacks a row, is judged by the `three_ways` test on the selected programs, and for `not_yet.tsv` and `messages.tsv` a row whose programs did not run is judged only in the full run.

## Parts

| Where | What |
| --- | --- |
| `tools/dev/tests-for.py` | `Sources` reads `tests-for.tsv`; `Surfaces` reads `design/interfaces.tsv`; `Needed` collects the commands of a change and prints them in `told()` and in `--plan`; `--check` prints only fault lines, no commands; `faults(tree)` is the one check function `--check` and `precheck.py text` both call |
| `tools/dev/tests-for.tsv` | The per-source base: one line per source file, its tests or areas; format unchanged |
| `design/interfaces.tsv` | The shared-surface inventory: `surface`, `paths`, `contract`, `consumers`, `required`, `evidence`; `tests-for.py` reads `paths` and `required` and validates every column |
| `design/interfaces.md` | The selector grammar gains the `tables` row; its surface tables and counts are regenerated from `design/interfaces.tsv`; "Reading by tests-for.py" states that `tests-for.py` reads the table as this page defines, and the known-gap line saying it does not is removed. The inventory's code slice applies these edits in its commit on main; this mapping's code does not edit `design/interfaces.md` |
| `tools/dev/precheck.py` | `text` reports the same faults as `tests-for.py --check` through `ways.tests_for.faults` (surfaces and `Interfaces touched` included); `mapped <base>` merges the existing `crates`/`cases` plan with the mapped commands; `tables` checks the three-way and reads tables; `notes` unchanged |
| `tools/dev/precheck.sh` | `text` gates the run: when `text` fails, `check`, `clippy`, `rules`, `results` and `tests` do not run; `rules` also runs `precheck.py tables`; the tests step runs the `mapped` plan instead of two separate loops |
| `.claude/skills/task-work/SKILL.md` | The section `## Public surface: read before coding, and write in your Result`, exact text of `tools/pm/DESIGN.md` 18.7 with the block forms of 18.1 |
| `tools/dev/tests_for_test.py` | Unit tests of the reader, the selectors, the surface faults, `Interfaces touched`, the skill text and the `--plan` shape |
| `tools/dev/precheck_test.py` | Unit tests of the mapped plan, the gating of `text`, the selected step and the tables check |
| `tools/dev/join_check_test.py` | Unit tests of `planned()` reading the 4-field rows and the `# run:` lines |

## Data and states

### The inventory table

`design/interfaces.tsv` is read as [interfaces.md](interfaces.md) defines and this page repeats in one place. The design base is `design/interfaces.tsv` at main commit `14e15926cf` (59 surfaces, header `surface	paths	contract	consumers	required	evidence`). The row edits listed under "Rows the mapping needs" (the new `messages.cli` row and changed `required` selectors) belong to the inventory's code slice, which applies them in its commit on main; `tests-for.py --check` validates whatever `design/interfaces.tsv` is committed.

Loading: blank lines and `#` lines are skipped, the first line is the header `surface	paths	contract	consumers	required	evidence`, and each other line is split by tabs into the six columns. A missing `design/interfaces.tsv` is not an error: there are then no surfaces and no `Interfaces touched` check. Every matching surface row adds its `required` selectors to the change; all matching rows are collected, not only the longest prefix.

A `paths` entry is a file, a directory prefix (matches itself and paths below it, with a `/` boundary) or a glob: `*` is characters in one segment, `**` is characters across segments and `**/` is zero or more folders. A changed path matches a row when any entry matches it.

The `Interfaces touched` check reads every top-level `design/*.md` file of the tree (not files in subfolders). A block is the lines after a heading containing `Interfaces touched` or after a line `Interfaces touched:` until the next heading; every backticked id of the form `lowercase[_a-z0-9]*.lowercase[_a-z0-9]*` (one or more dots) on those lines must be a surface of the table. When `design/interfaces.tsv` is missing the check is skipped.

The md-table consistency check compares the ids of the surface tables of `design/interfaces.md` (lines beginning `| \`id\` |` in the tables under "The surfaces") with the ids of `design/interfaces.tsv`; it runs only when both files exist.

### Selectors and the commands they add

| Selector | Added to `Needed` |
| --- | --- |
| `test:<crate>` | whole crate `cobaltite-<crate>` (all its test binaries and unit tests) |
| `test:<crate>:<target>` | whole test binary `<target>` |
| `test:<crate>:<target>::<function>` | that `#[test]` function of `<target>`; `<function>` is the whole name after `::` (no `[case]` form) |
| `three_ways:<names>` | the names, comma joined, into one `COBALTITE_THREE_WAYS=<names>` command |
| `three_ways:*` | the whole `three_ways` test, left to the full test |
| `docs` | `-p cobaltite-rules --test docs_contents --test manual_pages --test design_cases` |
| `golden:full` | `COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden` |
| `script:<path>` | `python3 <path>` |
| `oracle:<function>` | a database test of `apps/cobaltite-cli/tests/oracle.rs` |
| `tables` | `python3 tools/dev/precheck.py tables` |

Every added entry has the reason `surface <id>: <changed path>`. `three_ways:<names>` names have the same reasons; names are merged into a single command with no duplicate name. `tables` is the selector this design adds to the grammar of [interfaces.md](interfaces.md); the rows `messages.uca`, `messages.three_ways`, `messages.not_lowered` and the new `messages.cli` use it.

### `tests-for.py --check` faults

Checked in one function, `faults(tree)`, in the same run as the existing table faults. `tests-for.py --check` prints these lines and exits 1 when there is any; with none it prints `every source file has its tests`. `precheck.py text` calls the same function and prefixes the `tests-for.tsv` lines with `tests-for.tsv: `; the `design/` lines already carry their file.

- A source file under `crates/` or `apps/` has no line in `tests-for.tsv`, a line names a file that is not there, a test that is not there, or a table of cases that no test names (existing lines, unchanged)
- `design/interfaces.tsv:{n}: the header is not surface<TAB>paths<TAB>contract<TAB>consumers<TAB>required<TAB>evidence`
- `design/interfaces.tsv:{n}: {k} columns, not 6`
- `design/interfaces.tsv:{n}: surface {id} is there twice`
- `design/interfaces.tsv:{n}: surface {id} is not lowercase dotted` (the id must match `^[a-z][a-z0-9_]*(\.[a-z0-9_]+)+$`)
- `design/interfaces.tsv:{n}: surface {id}: no contract`
- `design/interfaces.tsv:{n}: surface {id}: no consumer`
- `design/interfaces.tsv:{n}: surface {id}: no path`
- `design/interfaces.tsv:{n}: surface {id}: no required selector`
- `design/interfaces.tsv:{n}: surface {id}: no evidence`
- `design/interfaces.tsv:{n}: surface {id}: consumer {c} is not one of the consumers of design/interfaces.md`
- `design/interfaces.tsv:{n}: surface {id}: path {p} matches no file of the tree`
- `design/interfaces.tsv:{n}: surface {id}: required {s} is not a selector: {s}`
- `design/interfaces.tsv:{n}: surface {id}: required {s} names no crate {crate}` (no `Cargo.toml` of the crate) or `names no tests in {crate}` (no `tests/*.rs` and no `#[test]` in its `src/`)
- `design/interfaces.tsv:{n}: surface {id}: required {s} names no test target {target} in {crate}` / `names no test {fn} in {file}` / `names no three_ways name {name}` / `names no script {path}` / `names no oracle test {fn}` / `names no docs test {t}` / `names no golden test`
- `design/interfaces.tsv:{n}: surface {id}: evidence {e} is not a file or a non-empty directory in the tree`
- `design/interfaces.tsv:{n}: surface {id} has no row in the tables of design/interfaces.md`
- `design/interfaces.md:{n}: the table has surface {id}, which design/interfaces.tsv does not have`
- `design/{file}:{n}: Interfaces touched names surface {id}, which the table does not have`

A `required` selector is valid as follows:

- `test:<crate>`: `crates/cobaltite-<crate>/Cargo.toml` or `apps/cobaltite-<crate>/Cargo.toml` exists, and the crate has at least one test (`tests/*.rs`, `tests/*/main.rs`, or a `#[test]` fn under `src/`).
- `test:<crate>:<target>`: that crate has `tests/<target>.rs` or `tests/<target>/main.rs`.
- `test:<crate>:<target>::<function>`: `<function>` is an identifier (`[A-Za-z_][A-Za-z0-9_]*`) and is a `#[test]` fn in `tests/<target>.rs` or in any `.rs` file under `tests/<target>/`. A name with `[` or a function without `#[test]` is the fault `names no test {fn} in {file}` (the file is the target's root file path).
- `three_ways:<names>`: the names are comma-separated, none empty; `*` is valid; `generated::<text>` with non-empty text is valid; `<file>::<test>#<hash>` (8 lowercase hex digits) is valid when the test binary `<file>` exists under a crate's or app's `tests/` folder (its basename; `tests/<file>.rs` or `tests/<file>/main.rs`) and `<test>` is a `#[test]` fn of that binary; `<file>::<prefix>*` is valid when such a binary exists and some `#[test]` fn of it begins with `<prefix>` (`<file>::*` when any test exists); `<file>::<test>` is valid when binary and `#[test]` fn exist; `<path>.cbl#<hash>` is valid when a `.cbl` file of that path exists under a `tests/` folder; `<cases>.txt::<id>#<hash>` is valid when a `*_cases.txt` file of that basename exists under a `tests/` folder and contains a block `=== <id> `; a `.cbl` or `.txt` file basename that exists under a `tests/` folder is valid; a case id of any `*_cases.txt` or a row id (or part of a row id, as `selection.rs` `row_of`) of `design/cases/*.tsv` is valid; any other non-empty text (no `::`, no `#`, no trailing `*`, no `.rs`/`.cbl`/`.txt` suffix) is valid, as `Pattern::Text` in `selection.rs` cannot be checked without the corpus. Any other `three_ways` name is `names no three_ways name {name}`; an empty name is `names no three_ways name (empty)`.
- `docs`: `apps/` or `crates/cobaltite-rules/tests/{docs_contents,manual_pages,design_cases}.rs` all exist; else `names no docs test {t}`.
- `golden:full`: `apps/cobaltite-cli/tests/golden.rs` exists; else `names no golden test`.
- `script:<path>`: `<path>` is under `tools/dev/` and exists in the tree; else `names no script {path}`.
- `oracle:<function>`: `fn <function>(` is in `apps/cobaltite-cli/tests/oracle.rs`; else `names no oracle test {fn}`.
- `tables`: accepted by form; the step itself is checked by `precheck.py tables`.

The faults make `precheck.py text` fail; `precheck.sh` runs `text` before the cargo steps and gates on it (Steps 1). `told` and `--plan` never refuse: on a faulty table `Needed` uses only the valid rows and prints a note for each faulty row, so a person sees the mapping of the rest.

### The mapped plan of `precheck.py`

`precheck.py mapped <base>` prints one line per command of the tests step, six tab-separated fields `kind	env	crate	a	b	c`:

| kind | fields |
| --- | --- |
| `cargo` | `env` is `-`; `crate`; `a` the cargo options after `-p <crate>` (`-` none, e.g. `--lib` or `--test foo -- fn`); `b`, `c` `-` |
| `cargo-env` | `env` is `VAR=value` (the `COBALTITE_THREE_WAYS` command); `crate`; `a` the options (e.g. `--test three_ways -- three_ways`); `b`, `c` `-` |
| `case` | `env` `-`; `crate`; `a` the comma ids or `-`; `b` the test target; `c` the test function when ids are given, or the space-separated test names from `precheck.py cases` when `a` is `-` |
| `python` | `env`, `crate`, `b`, `c` `-`; `a` the command line run as given (`python3 …` or `bash …`), counted as a pass or a failure |
| `skip` | `env`, `crate`, `b`, `c` `-`; `a` the reason; printed in the report as not run, never a failure |

The plan is the union of the existing tests step and the mapped commands, in this order:

1. The changed crates and test files of `precheck.py crates` (unchanged), except that a mapped whole crate `test:<crate>` below drops the narrower `--lib`/`--test` options of that crate.
2. The changed cases and rows of `precheck.py cases` as `case` lines (unchanged), except that a `case` line whose `(crate, target)` is in the rules-step whole targets below is dropped (the rules step runs that target whole).
3. Mapped `test:<crate>` whole crate lines (`cargo` with `a` `-`), also when the crate is not in the changed crates; mapped `test:<crate>:<target>` and `test:<crate>:<target>::<function>` commands not already whole or already run by a `case` line. Dropped as already run by the rules step: `cobaltite-rules` targets `dialect_questions`, `docs_contents`, `manual_pages`, `unspecified`, `old_names`, `design_cases`, `every_form`. Functions already named in a `case` line are dropped.
4. Mapped `python` commands not already run by the rules step: the `DOCUMENTS` command (`docs`, run by rules as `docs_contents`, `manual_pages`, `design_cases`), `precheck.py tables`, and the scripts `tools/dev/precheck_test.py`, `ways_test.py`, `tests_for_test.py`, `join_check_test.py`, `branch_check_test.py` are run by the rules step and not repeated; every other `script:<path>` is a `python` line.
5. One `cargo-env` line for the merged `COBALTITE_THREE_WAYS` names, if any.
6. `skip` lines for `golden:full`, the whole `three_ways` run (`three_ways:*`) and each `oracle:` test.

The `rules` step of `precheck.sh` gains `python3 "$here/precheck.py" tables`. The `tests` step reads the `mapped` plan in one loop: `cargo` runs `tested -p <crate> <a>` (without `a` when `-`); `cargo-env` runs the same with the environment assignment (`env VAR=value …`); `case` with `a` not `-` runs `COBALTITE_CASES=<a> tested -p <crate> --test <target> -- <names>` and appends `given <a> <target>::<names>` plus the ` cases (COBALTITE_CASES)` line to `$out/selected`, as today; `case` with `a` `-` runs without `COBALTITE_CASES`; `python` runs the command and reports failure with its tail; `skip` appends `  <reason>` to the counts of the report. After the loop, when `$out/selected` exists, the `selected`/`not_run` step runs as today (`precheck.py selected < "$out/selected" 2> "$out/silent"`; the silent lines go to look-at-again). The step order of `precheck.sh` stays: commit, text, check, clippy, rules, results, tests, notes.

`tests-for.py --plan` and `join_check.py`: `--plan` serves `join_check.py`, which has no precheck rules step, so it prints every command of `Needed` except what is left to the full test or a database: the cargo commands as 4-field lines in the order `crate	target	ids	functions` (`target` is `*` for a whole crate, `--lib`, or a test target; `ids` is `-` or comma ids; `functions` is a space-separated list or empty), the docs command as its three cargo rows (`cobaltite-rules	docs_contents	-	` etc.), then one `# run: <command>` line for every remaining command (`# run: python3 tools/dev/precheck.py tables`, `# run: python3 tools/dev/<test>.py`, `# run: bash …`), and `#` lines for what is left to the full test or a database as today (`golden:full`, `three_ways`, `oracle:`). `join_check.py::planned()` reads the 4-field rows into cargo as today, the `# run: ` lines into a list of python commands (run in `tests()` with `shlex.split`, a non-zero exit is red and its name is printed), and all other `#` lines as left out. `told()` prints the shell commands and reasons with the surface lines before them; `--check` prints faults only.

### The tables check

`python3 tools/dev/precheck.py tables` reads `apps/cobaltite-cli/tests/three_ways/not_yet.tsv`, `messages.tsv`, `differences.tsv` and `apps/cobaltite-cli/tests/reads/not-lowered.tsv` and fails (exit 1) with these words, one line per fault:

- not_yet: `apps/cobaltite-cli/tests/three_ways/not_yet.tsv:{n}: {k} columns, not 3 or 4`; `a cell is empty`; `way '{way}' is not compiled or java`; `the count '{x}' is not a positive whole number`; `the row is there twice (at {m})`
- messages: `apps/cobaltite-cli/tests/three_ways/messages.tsv:{n}: {k} columns, not 4`; `a cell is empty`; `way '{way}' is not compiled or java (with (not MF))`; `the row is there twice (at {m})`
- differences: `apps/cobaltite-cli/tests/three_ways/differences.tsv:{n}: {k} columns, not 3`; `a cell is empty`; `the program {p} is not generated::…, path::test#hash, path::test* or path.cbl#hash`; `the program {p} is in no test: {path} does not exist`; `the program {p} is in no test: {path} has no test {test}`; `the program {p} is in no test: {path} has no test beginning {prefix}`; `the program {p} is in no test: {path} is no cases table`; `the row is there twice (at {m})`
- not-lowered: `apps/cobaltite-cli/tests/reads/not-lowered.tsv:{n}: {k} columns, not 2`; `a cell is empty`; `the program {id} is in no tests/compile, tests/flow/programs or tests/graph/cases folder`
- and one closing line `the three-way and reads tables are consistent` when there is no fault.

The program forms accepted in `differences.tsv` are those `is_of` and `Pattern::of` of `three_ways.rs` and `selection.rs` use, and all of them occur today:

- `generated::<text>`: generated programs, any text after `generated::` (61 rows today).
- `<test-file>::<test>#<hash>`: an 8-hex-digit hash, the test binary named by basename under a crate's or app's `tests/` folder, and `<test>` a `#[test]` fn of that binary (its file or folder) (159 rows today).
- `<test-file>::<prefix>*`: the test binary exists and some `#[test]` fn of it begins with `<prefix>`; `<prefix>` may be empty (`path::*`, all tests of the binary) (6 rows today: two `::*`, four `pipes_*`/`a_pipe_*`).
- `<path>.cbl#<hash>`: the `.cbl` file exists at `<path>` (8 rows today).
- `<cases>.txt::<id>#<hash>`: a `*_cases.txt` file under `tests/` exists and has a block `=== <id> ` (no row today; accepted for `selection.rs`'s form).

A header line (`program`, `way`, `what differs` first cell) is skipped; `#` lines and blank lines are skipped. The lookup of a `not-lowered.tsv` id is the one of `reads.rs`: an id with `/` is `<folder>/<name>`, valid when `<folder>` is one of `gc`, `ibm`, `mf`, `mf-inside`, `rm` and `apps/cobaltite-cli/tests/graph/cases/<folder>/src/<name>.cbl` exists; an id without `/` is valid when `apps/cobaltite-cli/tests/compile/<id>.cbl` or `apps/cobaltite-cli/tests/flow/programs/<id>.cbl` exists; every other id is the fault above. The four committed tables pass with no fault.

A difference without a row, a refusal without a `not_yet.tsv` row, a message difference without a `messages.tsv` row, and a `differences.tsv` row whose program ran with no difference fail the `three_ways` test itself on the selected programs (`judged` in `apps/cobaltite-cli/tests/three_ways.rs`, pinned by `differences_need_a_line`); the static check makes a dead or malformed row fail before any build. A `not_yet.tsv` or `messages.tsv` row no program needs is judged only in the full `three_ways` run.

### Docs changes

A change of `docs/using/<page>.md` in any language maps through `page()` of `tests-for.py` to the tests whose text names the page, including the tests that compare its code blocks across English, Chinese and Japanese, and to the `DOCUMENTS` command. The expectations are the union of `page()` and every matched surface row: every `docs/using`, `docs/zh/using`, `docs/ja/using` page and the READMEs and `docs/ai` match `docs.three_languages`, whose `required` adds the twelve `guide_*` tests (`guide_assign`, `guide_chains`, `guide_copybooks`, `guide_directives`, `guide_exhibit`, `guide_program_names`, `guide_replace`, `guide_shells`, `guide_source_units`, `guide_sqlerrd`, `guide_strict`, `guide_versions`), `docs` and `script:tools/dev/precheck_test.py`; `docs/using/input`, `source-units.md`, `strict.md`, `lint.md`, `calls.md` and `formatter.md` also match `docs.guide_messages`. `precheck.py mapped` emits these commands; `docs` and `precheck_test.py` are run by the rules step and not repeated. So an English page changed without its translations fails the reading tests of the other languages, and every `docs/using` page runs the twelve guide tests whatever its own reading tests are. `precheck.py text` keeps its language check (a single translation changed alone is allowed; English or both translations without the third is a fault).

### Public surface checklist (`task-work` skill)

There is one agreed text, the section of `tools/pm/DESIGN.md` 18.7; `.claude/skills/task-work/SKILL.md` gains it as its own section (applied in this commit, beside `## Case table before the code`), and the task-flow skill edits use the same words:

```
## Public surface: read before coding, and write in your Result

- Before the first change, read the notices for what your issue claims: `pm notices <claim>` for each claim, and the section `## Public-surface notices` at the top of your brief (it lists the accepted notices that match your claims). The `SURFACE` lines of `pm wake` are the same for the PM; `SURFACES` tells that design/interfaces.tsv on main has a fault and the catalog before stays in force.
- When your change will alter what another task relies on (a surface of `design/interfaces.tsv`, a message or UCA code, a shared file) and no notice answers what that task expects, ask the PM before you code: `pm comment T#### "…"`. Do not guess and do not quietly change another task's contract.
- Every task whose template task is written (`written = true`) puts a `Public surface:` block in its Result (`pm result -`): `Public surface: none`, or one line `- surface: <id> | files: <path or glob>, … | codes: … | fronts: … | dialects: …` for each changed surface (fields and rules: `tools/pm/DESIGN.md` 18.1; `surface` and `files` at least one, `fronts` and `dialects` required). The service reads it at `submit` and at a hand-over by the screen's Move (`surface_invalid` on a missing or bad block), and `pm submit --try` names every line. At `pass` (or at once when the hand-over puts the task into done) the notices are accepted and shown to the tasks that claim those files (`pm notices`, `pm show <task>`).
- A reviewer reads the notices of the task (`pm show <task>`, `pm notices <claim>`) and checks that the fronts, dialects and consumers named cover the diff.
```

The Result block has the two forms of 18.1: `Public surface: none`, or `Public surface:` followed at once (no blank line) by one to twenty lines `- <fields>` with fields `surface`, `files`, `codes`, `fronts`, `dialects` separated by ` | `; `surface` and `files` at least one, `fronts` and `dialects` required; `consumers` and `changed` are not fields. `tests_for_test.py` reads `.claude/skills/task-work/SKILL.md` and compares the section with the fenced block of DESIGN 18.7 and checks the block line for the five fields.

### Rows the mapping needs in `design/interfaces.tsv` and `design/interfaces.md`

`tests-for.py --check` validates the rows and `tests_for_test.py` exercises the reader with the real table. The inventory's code slice applies these edits in its commit on main (its round-2 table already has the 63-surface shape and these selectors):

| Surface | Required edit |
| --- | --- |
| `grammar.cobol` | add `test:cli:source_units`, `test:cli:source_cases`, `test:cli:guide_source_units` |
| `ir.model` | replace `three_ways:*` with `three_ways:compile.rs,programs.rs,graph_cases.rs`; add `test:cli:reads`, `test:cli:source_units`, `test:cli:source_cases`, `test:cli:guide_source_units` |
| `ir.place.size` | replace `three_ways:*` with `three_ways:compile.rs,programs.rs,files_and_calls.rs,starting_values.rs,with_data.rs` |
| `ir.lower.recursion` | add `test:cli:reads`, `test:cli:source_units`, `test:cli:source_cases`, `test:cli:guide_source_units` |
| `java.translator` | replace `three_ways:*` with `three_ways:compile.rs,programs.rs,micro_focus.rs,library_routines_java.rs,arithmetic_cases.txt,strings_cases.txt,control_cases.txt,table_cases.txt` |
| `java.runtime` | replace `three_ways:*` with `three_ways:compile.rs,arithmetic_cases.txt,strings_cases.txt,table_cases.txt,directive_cases.txt,java_names.rs` |
| `java.areas` | replace `three_ways:*` with `three_ways:compile.rs,pointers.rs,files_and_calls.rs,starting_values.rs` |
| `messages.uca` | add `three_ways:unspecified.rs,policy_of_file.rs,input.rs,compile.rs` and `tables` |
| `messages.three_ways` | add `tables`; keep `three_ways:*` (the whole tables run at batch) |
| `messages.not_lowered` | add `tables` |
| `messages.cli` | new row: paths `apps/cobaltite-cli/src/run.rs`, `compile.rs`, `java.rs`, `refusals.rs`, `unspecified.rs`, `lint.rs`, `lib.rs`, `main.rs`; consumers `cli; run; compiled; java; docs; tests`; required `test:cli:input`, `test:cli:with_data`, `test:cli:settings`, `test:cli:unspecified`, `test:cli:policy_of_file`, `tables`, `three_ways:compile.rs,with_data.rs,unspecified.rs,policy_of_file.rs,input.rs`, `docs`; evidence `docs/using/` |

In `design/interfaces.md` the same code slice adds to the selector grammar table the row ``| `tables` | the static consistency check of the three-way tables (`not_yet.tsv`, `messages.tsv`, `differences.tsv`) and `reads/not-lowered.tsv` | `self.others["python3 tools/dev/precheck.py tables"]` |``, regenerates the surface tables and counts from `design/interfaces.tsv` (on the 59-surface base plus `messages.cli`, 60 surfaces and 8 in "Rules, UCA codes and messages"), replaces the sentence that the reading is the next slice and `--check` does not report its faults with a statement that `tests-for.py` reads it as `design/tests-for.md` defines, and removes the known-gap line "`tests-for.py` does not read `design/interfaces.tsv` yet."

## Steps

1. A task changes files. `precheck.py text` calls `ways.tests_for.faults(tree)` (the same function `tests-for.py --check` calls) and reports any fault of `tests-for.tsv`, `design/interfaces.tsv`, the md-table ids or `Interfaces touched`. `precheck.sh` runs `text` first; on a fault the precheck ends before `check`, `clippy`, `rules`, `results` or `tests` run (only `commit`, `text` and `notes` run).
2. `precheck.py mapped <base>` computes `Needed` for the change: each changed file's row in `tests-for.tsv` plus every matching surface row of `design/interfaces.tsv`; it orders and deduplicates the lines as above.
3. `precheck.sh` runs the commands in that order; a failing command appends its name to the failed steps and the precheck ends red. The selected/not-run step runs after the loop when a `case` line with ids wrote `$out/selected`.
4. A person runs `tests-for.py` (or `--plan`, or `join_check.py`) and reads the same commands with the same reasons: `told()` prints the surface lines (`surface <id> (<consumers>): <changed path>`) before the commands; `--plan` prints the same cargo commands in its 4-field form, mapped python commands as `# run: <command>` and items left to the full test or a database as `#` lines; `join_check.py::planned()` reads the 4-field lines and the `# run:` lines and runs both; `--check` prints only faults.

## Decisions

- **One answer for which tests a change needs.** `tests-for.py` (`Needed`) is the only place that maps a changed path to commands. `precheck.py` imports it through `ways.py`, `join_check.py` calls `--plan`, and `precheck.sh` runs the `mapped` plan; no second table or rule is kept in `precheck.py`.
- **The inventory is data, not code.** The cross-front rules live in `design/interfaces.tsv`; `tests-for.py` contains only the reader, the selector grammar and the command forms. A new shared surface or a changed consumer is a row edit, not a Python edit.
- **`tests-for.tsv` stays the per-file base.** It names the tests of a source file's own crate; surfaces add what no single file names (pinned counts, three-way selections, tables, docs parity).
- **A missing table is not a fault.** A branch without `design/interfaces.tsv` maps as before, from `tests-for.tsv` alone, and the `Interfaces touched` check is skipped.
- **A text fault stops the run.** `precheck.sh` gates the cargo steps on `text`; a bad table row or table costs no build time.
- **Three `precheck` steps own no duplicate work.** The `rules` step runs the docs tests, `every_form`, the tool tests and `tables`; the tests step drops whole crates, whole targets and commands already run there, and functions already in `case` lines. The selected/not-run step is kept.
- **One plan for `told`, `--plan` and `join_check`.** The 4-field cargo contract is unchanged; mapped python commands are `# run:` lines which `join_check.py` runs; left items stay `#` lines.
- **What precheck does not run is said.** `golden:full`, the whole `three_ways` run and `oracle:` are `skip` lines in the counts; the task report names them as left to the batch or a pool run.
- **Dialect coverage is by names in the rows.** The three `three_ways` dialects are covered by the files, tests and case ids the rows list, not by a dialect selector. A row that names `three_ways:*` is left to the batch and must be replaced by a concrete selection where the change touches a front of the family below.
- **One agreed skill text.** The Public surface section and block are copied from DESIGN 18.1/18.7, not written twice.

### Cost

The mapped commands run on the pool machine when `precheck.sh` runs there; the small checks (`precheck.py tables`, `tests-for.py`, `tests_for_test.py`, `precheck_test.py`, `precheck.py text|notes`) run on the development machine and take seconds. No big build runs on the development machine.

| Change | Extra commands in precheck | Rough programs (three_ways) | Where |
| --- | --- | --- | --- |
| grammar `Cobol.kg` or grammar sources | `cobaltite-grammars`, `cobaltite-parser` (diagrams and pinned counts), `cobaltite-semantics`, `cobaltite-interp`, `every_form`, docs, `source_units`, `source_cases`, `guide_source_units`, three_ways selection of nine files; golden full left to batch | about 6.6k (8 case files plus the programs of `compile.rs`) | pool |
| parser sources | `cobaltite-parser` all tests (diagrams), `cobaltite-semantics`, `cobaltite-core`, `cobaltite-backend`, CLI `semantics` and `check_for`, three_ways `compile.rs` | about 100 plus the selection's folder programs | pool |
| `crates/cobaltite-ir/src/undefined.rs` | interp and Java `mf_hostfd`/`programs`/`micro_focus_bits` binaries, CLI `compile`, `with_data`, `file_cases`, `flow_trace`, three_ways selection of seven names | about 5k | pool |
| `crates/cobaltite-java/src/*.java` | `cobaltite-java` tests and the mapped CLI case binaries, three_ways selection of the matched rows (areas.rs 12 names, Cobol.java 10, executed.rs 11) | hundreds to about 1k, by file | pool |
| `crates/cobaltite-ir/src/lower.rs` | semantics, interp and Java programs, `reads` (not-lowered table), `source_units`, `source_cases`, `guide_source_units`, three_ways selection of four names | hundreds | pool |
| rules unspecified or CLI messages | the matched rule/CLI/Java tests, `tables` (instant, rules step), three_ways selection of four or five names | about 200 | pool |
| `docs/using` page | the reading tests of the page (about 17 binaries for `other-results.md`) and the 12 `guide_*` tests from `docs.three_languages`, docs in the rules step | none | pool for cargo, devbox for text |
| tables check | `python3 tools/dev/precheck.py tables` | none | devbox |

The full `three_ways` comparison (about 82k programs) and `golden` full stay for the batch merge. The rules docs tests (design_cases, docs_contents, manual_pages) are 11 tests; the guide tests are 12 separate binaries.

## Known limits

- A `three_ways` selection cannot name a dialect; dialect-scoped grammar changes are covered by the files and tests the rows name, and a finer selection needs a change of `apps/cobaltite-cli/tests/three_ways/selection.rs`, which this mapping does not make.
- `three_ways:*` and `golden:full` are not run by a task precheck; the report names them as left to the full test, and the full test of the batch runs them.
- A row of `not_yet.tsv` or `messages.tsv` that no program needs any more is found only in the full `three_ways` run; a selection cannot prove the row unused because the programs outside it may still need it. A `differences.tsv` row whose program ran with no difference fails in the selection.
- A `three_ways` name that is plain text is not checked statically; if it names no program, `three_ways` fails with its own message before running anything.
- The prose numbers of the compatibility notes are not machine-read (see the known gaps of `design/interfaces.md`); `diagrams` fails with the pinned counts and names the notes to change.
- The `Public surface` section and announcements are text and service rules; `tests_for_test.py` checks the skill text against DESIGN 18.7, the announcements are outside this mapping.
- `design/interfaces.md` and its counts are updated by the inventory's code slice, not by this mapping.

## Interfaces touched

- `tooling.tests_for` (consumers: tooling, tests, docs): `tools/dev/tests-for.py`, `tools/dev/tests-for.tsv`, `tools/dev/tests_for_test.py`, `tools/dev/precheck.py`, `tools/dev/precheck.sh`, `tools/dev/join_check.py`, `tools/dev/join_check_test.py`; tests: `tools/dev/tests_for_test.py`, `tools/dev/precheck_test.py`, `tools/dev/join_check_test.py`; pin: `design/cases/tests-for.tsv`, `design/tests-for.md`.
- `tooling.interfaces` (consumers: design, tooling, tests, docs): `design/interfaces.tsv` rows edited as listed above; tests: `tools/dev/tests_for_test.py`; pin: `design/interfaces.md`.
