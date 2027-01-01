# The test mapping and the precheck it drives

English only, as `docs/unspecified-inventory.tsv`. The cases are in [cases/tests-for.tsv](cases/tests-for.tsv). The inventory of shared surfaces that this mapping reads is [interfaces.md](interfaces.md) and its table `design/interfaces.tsv`.

## Purpose and limits

`tools/dev/tests-for.py` answers one question for a change: which tests and checks does it need? It reads two tables: `tools/dev/tests-for.tsv` for the tests of the crate or file itself, and `design/interfaces.tsv` for the shared surfaces whose consumers must be checked on the other side (parser, run, compiled, Java, check, lint, graph, formatter, rules, docs). `tools/dev/precheck.sh` asks the same answer in its tests step, so every task's precheck runs the cross-front and cross-task checks its change can touch. `tools/dev/join_check.py` reads the same `--plan`.

How `design/interfaces.tsv` is loaded, matched against changed paths, turned into `Needed`, checked and printed is defined in one place only: the section "Reading by tests-for.py" of [interfaces.md](interfaces.md); this page refers to it and does not repeat it.

The mapping does not do the following, by design:

- `COBALTITE_GOLDEN=full` with the golden suite, the whole `three_ways` run and database (`oracle:`) runs are left to the full test of a batch or to a pool run with a database; the mapping prints them and precheck names them as not run (`skip` lines).
- `COBALTITE_THREE_WAYS` cannot select by dialect: a selection names files, tests, case ids, generated prefixes or any text. Rows of the inventory name the files and tests whose programs cover the dialects they declare (see the known gaps of [interfaces.md](interfaces.md)). A dialect-glob selector is not added.
- The three-way tables check is structural before a run; whether a row is still needed, or a difference lacks a row, is judged by the `three_ways` test on the selected programs, and for `not_yet.tsv` and `messages.tsv` a row whose programs did not run is judged only in the full run.

## Parts

| Where | What |
| --- | --- |
| `tools/dev/tests-for.py` | `Sources` reads `tests-for.tsv`; the section "Reading by tests-for.py" of [interfaces.md](interfaces.md) defines the surface reader, the selector grammar, the `--check` faults and the output; `Needed` collects the commands of a change and prints them in `told()` and `--plan`; `--check` prints only fault lines and `faults(tree)` is the one check function `--check` and `precheck.py text` both call |
| `tools/dev/tests-for.tsv` | The per-source base: one line per source file, its tests or areas; format unchanged |
| `design/interfaces.tsv` | The shared-surface inventory at main (`6a70ec6129`): 63 surfaces in 11 areas, columns `surface`, `paths`, `contract`, `consumers`, `required`, `evidence`; read as "Reading by tests-for.py" of [interfaces.md](interfaces.md) defines, with no fault on the real table |
| `design/interfaces.md` | Owned by the inventory slice. Its section "Reading by tests-for.py" is the single definition of the reading. Its selector grammar has the `tables` row (line 59) and its counts already equal the TSV (line 18: 8 in "Rules, UCA codes and messages"; line 25: `Total: 63 surfaces`). The exact edits the section still needs for this mapping are listed under "Edits to `design/interfaces.md`"; this mapping's code does not edit `design/interfaces.md` |
| `tools/dev/precheck.py` | `text` reports the same faults as `tests-for.py --check` through `ways.tests_for.faults` (surfaces and `Interfaces touched` included); `mapped <base>` merges the existing `crates`/`cases` plan with the mapped commands; `tables` checks the three-way and reads tables and faults a missing or empty table file; `notes` unchanged |
| `tools/dev/precheck.sh` | `text` gates the run: when `text` fails, `check`, `clippy`, `rules`, `results` and `tests` do not run; `rules` runs `precheck.py tables` (added by the inventory slice in `cb29464a7e`); the tests step runs the `mapped` plan instead of two separate loops |
| `.claude/skills/task-work/SKILL.md` | The section `## Public surface: read before coding, and write in your Result`, exact text of `tools/pm/DESIGN.md` 18.7 with the block forms of 18.1 |
| `tools/dev/tests_for_test.py` | Unit tests of the reader, the selectors, the surface faults, `Interfaces touched`, the skill text and the `--plan` shape; `cb29464a7e` has 21 tests for the reader and tables already |
| `tools/dev/precheck_test.py` | Unit tests of the mapped plan, the gating of `text`, the selected step and the tables check (49 tests on branch t1447) |
| `tools/dev/join_check_test.py` | Unit tests of `planned()` reading the 4-field rows and the `# run:` lines |

## Data and states

### The inventory table

How `design/interfaces.tsv` is loaded, matched against changed paths, turned into `Needed`, checked (`--check` faults, md-table ids, `Interfaces touched`) and printed (`told`, `--plan`) is defined in the section "Reading by tests-for.py" of [interfaces.md](interfaces.md); this page refers to it and does not repeat it. The table at main (`6a70ec6129`) has 63 surfaces in 11 areas and parses with no fault, as does the md table of `design/interfaces.md`. The row edits the mapping needs and the one Reading-section edit are listed under "Rows the mapping needs" and "Edits to `design/interfaces.md`".

### The mapped plan of precheck.py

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

The `rules` step of `precheck.sh` runs `python3 "$here/precheck.py" tables` (added by the inventory slice in `cb29464a7e`). The `tests` step reads the `mapped` plan in one loop: `cargo` runs `tested -p <crate> <a>` (without `a` when `-`); `cargo-env` runs the same with the environment assignment (`env VAR=value …`); `case` with `a` not `-` runs `COBALTITE_CASES=<a> tested -p <crate> --test <target> -- <names>` and appends `given <a> <target>::<names>` plus the ` cases (COBALTITE_CASES)` line to `$out/selected`, as today; `case` with `a` `-` runs without `COBALTITE_CASES`; `python` runs the command and reports failure with its tail; `skip` appends `  <reason>` to the counts of the report. After the loop, when `$out/selected` exists, the `selected`/`not_run` step runs as today (`precheck.py selected < "$out/selected" 2> "$out/silent"`; the silent lines go to look-at-again). The step order of `precheck.sh` stays: commit, text, check, clippy, rules, results, tests, notes.

`tests-for.py --plan` and `join_check.py::planned()` follow step 4 of "Reading by tests-for.py" of [interfaces.md](interfaces.md) after the edit listed below: the 4-field cargo rows, the docs command as three cargo rows, the `# run: <command>` lines for the remaining commands, the `#` lines for what is left to the full test or a database, and `planned()` running the `# run:` commands in `tests()`. `precheck.py` does not call `--plan`: it has its own `rules` step and runs the `mapped` plan above.

### The tables check

`python3 tools/dev/precheck.py tables` reads `apps/cobaltite-cli/tests/three_ways/not_yet.tsv`, `messages.tsv`, `differences.tsv` and `apps/cobaltite-cli/tests/reads/not-lowered.tsv` and fails (exit 1) with these words, one line per fault. Each of the four files must exist and have at least one data row (a row that is not blank, not a `#` line and not the header): a missing file is `{path} does not exist`, a file with no data row is `{path} is empty`, and no other fault of that file is reported when it is missing or empty; then:

- not_yet: `apps/cobaltite-cli/tests/three_ways/not_yet.tsv:{n}: {k} columns, not 3 or 4`; `a cell is empty`; `way '{way}' is not compiled or java`; `the count '{x}' is not a positive whole number`; `the row is there twice (at {m})`
- messages: `apps/cobaltite-cli/tests/three_ways/messages.tsv:{n}: {k} columns, not 4`; `a cell is empty`; `way '{way}' is not compiled or java (with (not MF))`; `the row is there twice (at {m})`
- differences: `apps/cobaltite-cli/tests/three_ways/differences.tsv:{n}: {k} columns, not 3`; `a cell is empty`; `the program {p} is not generated::…, path::test#hash, path::test* or path.cbl#hash`; `the program {p} is in no test: {path} does not exist`; `the program {p} is in no test: {path} has no test {test}`; `the program {p} is in no test: {path} has no test beginning {prefix}`; `the program {p} is in no test: {path} is no cases table`; `the row is there twice (at {m})`
- not-lowered: `apps/cobaltite-cli/tests/reads/not-lowered.tsv:{n}: {k} columns, not 2`; `a cell is empty`; `the program {id} is in no tests/compile, tests/flow/programs or tests/graph/cases folder`
- and one closing line `the three-way and reads tables are consistent` when there is no fault.

The program forms accepted in `differences.tsv` are those `is_of` and `Pattern::of` of `three_ways.rs` and `selection.rs` use, and all of them occur today:

- `generated::<text>`: generated programs, any text after `generated::` (61 rows today).
- `<test-file>::<test>#<hash>`: an 8-hex-digit hash, the test binary named by basename under a crate's or app's `tests/` folder, and `<test>` a `#[test]` fn of that binary (its file or folder) (159 rows today).
- `<test-file>::<prefix>*`: the test binary exists and some `#[test]` fn of it begins with `<prefix>`; `<prefix>` may be empty (`path::*`, all tests of the binary) (6 rows today: two `::*`, four `pipes_*`/`a_pipe_*`).
- `<path>.cbl#<hash>`: the `.cbl` file exists at `<path>` (equal to a tree path or a tree path ending in `/` plus it) (8 rows today).
- `<cases>.txt::<id>#<hash>`: a `*_cases.txt` file under `tests/` exists (by that path or basename) and has a block `=== <id> `, compared without case (no row today; accepted for `selection.rs`'s form).

A header line (`program`, `way`, `what differs` first cell) is skipped; `#` lines and blank lines are skipped. The lookup of a `not-lowered.tsv` id is the one of `reads.rs`: an id with `/` is `<folder>/<name>`, valid when `<folder>` is one of `gc`, `ibm`, `mf`, `mf-inside`, `rm` and `apps/cobaltite-cli/tests/graph/cases/<folder>/src/<name>.cbl` exists; an id without `/` is valid when `apps/cobaltite-cli/tests/compile/<id>.cbl` or `apps/cobaltite-cli/tests/flow/programs/<id>.cbl` exists; every other id is the fault above. The four committed tables pass with no fault.

A difference without a row, a refusal without a `not_yet.tsv` row, a message difference without a `messages.tsv` row, and a `differences.tsv` row whose program ran with no difference fail the `three_ways` test itself on the selected programs (`judged` in `apps/cobaltite-cli/tests/three_ways.rs`, pinned by `differences_need_a_line`); the static check makes a dead or malformed row fail before any build. A `not_yet.tsv` or `messages.tsv` row no program needs is judged only in the full `three_ways` run.

### A changed line of a three-way table

When a change touches files under `apps/cobaltite-cli/tests/three_ways/`, `Needed.data()` of `tests-for.py` calls `list_of_three_ways(path, name)`:

- For `differences.tsv`, the programs of the lines which came, went or changed are selected: take the symmetric difference of the line sets of the file before and after; skip `#` lines; for each remaining line take its second tab-separated field (the program) and add it to `self.ways` with the file path as reason; a program containing a comma is added as the part before the first comma followed by `*` (the `COBALTITE_THREE_WAYS` variable splits names by comma); a changed line therefore selects both its old and its new program.
- For `messages.tsv` and `not_yet.tsv` no program is selected: `list_of_three_ways` adds the note `<path>: its lines name no programs, so name the ones they are for in COBALTITE_THREE_WAYS; the run of all programs judges the list` and returns; the full `three_ways` run judges those lists. `reads/not-lowered.tsv` is not a three-way table and selects no program.
- The matched surface rows add their own `three_ways` selectors in addition. On main, `messages.three_ways` has the four concrete names `compile.rs`, `arithmetic_cases.txt`, `table_cases.txt`, `file_cases.txt` (an earlier inventory round), `java.translator` has its eight names, and `corpus.compile_tests` adds `compile.rs`. The inventory slice (`cb29464a7e`) replaces the four names of `messages.three_ways` with `three_ways:*`, which adds the whole `three_ways` test as a skip line left to the batch; its `tables` selector still adds `python3 tools/dev/precheck.py tables`.

### Docs changes

A change of `docs/using/<page>.md` in any language maps through `page()` of `tests-for.py` to the tests whose text names the page, including the tests that compare its code blocks across English, Chinese and Japanese, and to the `DOCUMENTS` command. The expectations are the union of `page()` and every matched surface row: every `docs/using`, `docs/zh/using`, `docs/ja/using` page and the READMEs and `docs/ai` match `docs.three_languages`, whose `required` adds the twelve `guide_*` tests (`guide_assign`, `guide_chains`, `guide_copybooks`, `guide_directives`, `guide_exhibit`, `guide_program_names`, `guide_replace`, `guide_shells`, `guide_source_units`, `guide_sqlerrd`, `guide_strict`, `guide_versions`), `docs` and `script:tools/dev/precheck_test.py`; `docs/using/input`, `source-units.md`, `strict.md`, `lint.md`, `calls.md` and `formatter.md` also match `docs.guide_messages`. `precheck.py mapped` emits these commands; `docs` and `precheck_test.py` are run by the rules step and not repeated. So an English page changed without its translations fails the reading tests of the other languages, and every `docs/using` page runs the twelve guide tests whatever its own reading tests are (`other-results.md` has 33 reading tests on the real tree; `gui-features.md` has none). `precheck.py text` keeps its language check (a single translation changed alone is allowed; English or both translations without the third is a fault).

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

### Rows the mapping needs and the current inventory state

The base is `design/interfaces.tsv` at main (`6a70ec6129`): 63 surfaces in 11 areas, no fault; the page `design/interfaces.md` at the same commit has 63/8 in its area table and total, the `tables` row in its selector grammar (line 59), and a Reading section that "Edits to `design/interfaces.md`" below brings to the single definition. The row edits the mapping needed are in the inventory slice's commit `cb29464a7e` on branch `t1447`; two selector sets and one reconciliation are there, and none is on main yet:

| Surface | Edit on main's row, applied by the inventory slice in `cb29464a7e` |
| --- | --- |
| `ir.model` | add `test:cli:source_units`, `test:cli:source_cases`, `test:cli:guide_source_units` after `test:cli:reads` |
| `ir.lower.recursion` | add `test:cli:guide_source_units` after `test:cli:source_cases` |
| `messages.three_ways` | replace the four concrete names `three_ways:compile.rs,arithmetic_cases.txt,table_cases.txt,file_cases.txt` (an earlier inventory round) with `three_ways:*`; its `tables` selector stays |

Everything else the earlier rounds listed is already in main's table: the `tables` row of the selector grammar and the `tables` selector on `messages.uca`, `messages.three_ways`, `messages.not_lowered` and the `messages.cli` row (line 38); the source-unit tests of `grammar.cobol`; the concrete `three_ways` selections of `ir.place.size`, `java.translator`, `java.runtime`, `java.areas` and `messages.uca`; `messages.cli`. The edited table also has 63 surfaces and no fault. Until `cb29464a7e` is on main, a change of `crates/cobaltite-ir/src/lower.rs` selects `test:cli:source_units` and `test:cli:source_cases` but not `test:cli:guide_source_units`, and a change of a three-way table runs the four concrete case files instead of leaving the whole run to the batch. After the inventory slice no row edit remains for this mapping; what remains for the mapping slice is the rest of this design: `precheck.py text` through `ways.tests_for.faults`, the `text` gating and the `mapped` plan of `precheck.sh`, the missing/empty table fault of `precheck.py tables`, the `--plan` `# run:` output with `join_check.py::planned()`, and their tests.

### Edits to `design/interfaces.md`

The section "Reading by tests-for.py" is the single definition of the reading (PM decision): the inventory slice owns the file and applies the edits; this mapping's code does not edit it. At main, lines 65-91 still carry the old specification and line 269 the known-gap bullet; the inventory slice's `cb29464a7e` removes the known gap and `c0808c9c73` rewrites lines 65-99 from the code as it stands, with the single-definition sentence: "`tools/dev/tests-for.py` reads `design/interfaces.tsv`; this section defines that reading from the code as it stands, and `design/tests-for.md` refers to it." That rewrite already agrees with all the rules this design's code implements and its tests check: the id pattern `^[a-z][a-z0-9_]*(\.([a-z0-9_]+))+$`, the 23 consumers of the `consumers` row, `test:<crate>`/`<target>`/`<target>::<function>` with `tests/<target>/main.rs` and a `#[test]` fn only, the `three_ways` names with a resolved prefix, `#[test]` functions, `#` forms `file::test#hash`, `path.cbl#hash` (equal to a path or ending with `/` plus it under `tests/`) and `cases.txt::id#hash`, the md-table ids both ways, and top-level `design/*.md` `Interfaces touched` blocks. Its only remaining edit for the mapping slice is the last part of step 4 (line 87 on `c0808c9c73`, line 87 on main):

Replace in step 4, from "`--plan` (`tools/dev/tests-for.py` line 1029 (`def plan`)) keeps its four fields and order" to the end of the paragraph ("so it sees the mapped cargo entries and the left lines, not the `others` commands."):

> `--plan` (`tools/dev/tests-for.py` line 1029 (`def plan`)) serves `join_check.py`, which has no precheck rules step: it prints every cargo command as a 4-field line `crate<TAB>target<TAB>ids<TAB>functions` (`target` is `*` for a whole crate, `--lib`, or a test target; `ids` is `-` or comma ids; `functions` is a space-separated list or empty), the mapped entries appearing through `crates`, `whole` and `some`; the `docs` command as its three cargo rows (`cobaltite-rules<TAB>docs_contents<TAB>-<TAB>` etc.); one `# run: <command>` line for every remaining command (`docs` is not repeated there; `# run: python3 tools/dev/precheck.py tables`, `# run: python3 tools/dev/<test>.py`, `# run: bash …`, `# run: cargo check --locked --workspace --tests`); and `#` lines for what is left to the full test or a database as before (`<name>: needs a database` for each `oracle:` function, `<command>: left to the full test` for each `others` command containing `golden` (`golden:full`), and `three_ways: left to the full test` when there are `three_ways:<names>` or a whole `three_ways` target). `join_check.py::planned()` reads the four-field rows into cargo as before, the `# run: ` lines into a list of commands run in `tests()` with `shlex.split` (a non-zero exit is red and its name is printed), and all other `#` lines as left out. `precheck.sh`'s `rules` step runs the docs test binaries (`docs_contents`, `manual_pages`, `design_cases`), the five tool tests (`precheck_test.py`, `ways_test.py`, `tests_for_test.py`, `join_check_test.py`, `branch_check_test.py`) and `python3 tools/dev/precheck.py tables`; `precheck.py text` reports the faults of `tests-for.py --check` through its `faults(tree)` (surfaces and `Interfaces touched` included), and `precheck.sh` runs `text` first and stops before `check`, `clippy`, `rules`, `results` and `tests` when it fails (only `commit`, `text` and `notes` run). `golden:full` is left to the full test of a batch and `oracle:` to a database run.

## Steps

1. A task changes files. `precheck.py text` calls `ways.tests_for.faults(tree)` (the same function `tests-for.py --check` calls) and reports any fault of `tests-for.tsv`, `design/interfaces.tsv`, the md-table ids or `Interfaces touched`. `precheck.sh` runs `text` first; on a fault the precheck ends before `check`, `clippy`, `rules`, `results` or `tests` run (only `commit`, `text` and `notes` run).
2. `precheck.py mapped <base>` computes `Needed` for the change: each changed file's row in `tests-for.tsv` plus every matching surface row of `design/interfaces.tsv`; it orders and deduplicates the lines as above.
3. `precheck.sh` runs the commands in that order; a failing command appends its name to the failed steps and the precheck ends red. The selected/not-run step runs after the loop when a `case` line with ids wrote `$out/selected`.
4. A person runs `tests-for.py` (or `--plan`, or `join_check.py`) and reads the same commands with the same reasons: `told()` prints the surface lines (`surface <id> (<consumers>): <changed path>`) before the commands; `--plan` prints the cargo commands as 4-field rows, the mapped python/bash commands as `# run: <command>` lines and the items left to the full test or a database as `#` lines, exactly as step 4 of "Reading by tests-for.py" of [interfaces.md](interfaces.md) says after the edit above; `join_check.py::planned()` reads the 4-field rows and the `# run:` lines and runs both; `--check` prints only faults.

## Decisions

- **One answer for which tests a change needs.** `tests-for.py` (`Needed`) is the only place that maps a changed path to commands, and the reading rules are defined once, in "Reading by tests-for.py" of [interfaces.md](interfaces.md). `precheck.py` imports it through `ways.py`, `join_check.py` calls `--plan`, and `precheck.sh` runs the `mapped` plan; no second table or rule is kept in `precheck.py`.
- **The inventory is data, not code.** The cross-front rules live in `design/interfaces.tsv`; `tests-for.py` contains only the reader, the selector grammar and the command forms. A new shared surface or a changed consumer is a row edit, not a Python edit.
- **`tests-for.tsv` stays the per-file base.** It names the tests of a source file's own crate; surfaces add what no single file names (pinned counts, three-way selections, tables, docs parity).
- **A missing table is not a fault.** A branch without `design/interfaces.tsv` maps as before, from `tests-for.tsv` alone; the md-table check and the `Interfaces touched` check are skipped.
- **A text fault stops the run.** `precheck.sh` gates the cargo steps on `text`; a bad table row or table costs no build time.
- **Three `precheck` steps own no duplicate work.** The `rules` step runs the docs tests, `every_form`, the tool tests and `tables`; the tests step drops whole crates, whole targets and commands already run there, and functions already in `case` lines. The selected/not-run step is kept.
- **One plan for `told`, `--plan` and `join_check`.** The 4-field cargo contract is unchanged; mapped commands are `# run:` lines which `join_check.py` runs; left items stay `#` lines; the output shape is stated once in step 4 of the Reading section.
- **What precheck does not run is said.** `golden:full`, the whole `three_ways` run and `oracle:` are `skip` lines in the counts; the task report names them as left to the batch or a pool run.
- **Dialect coverage is by names in the rows.** The three `three_ways` dialects are covered by the files, tests and case ids the rows list, not by a dialect selector. A row that names `three_ways:*` is left to the batch and must be replaced by a concrete selection where the change touches a front of the family below.
- **One agreed skill text.** The Public surface section and block are copied from DESIGN 18.1/18.7, not written twice.
- **A table file that is missing or empty is a fault.** `precheck.py tables` says `{path} does not exist` or `{path} is empty` instead of passing with zero rows.

### Cost

The mapped commands run on the pool machine when `precheck.sh` runs there; the small checks (`precheck.py tables`, `tests-for.py`, `tests_for_test.py`, `precheck_test.py`, `precheck.py text|notes`) run on the development machine and take seconds. No big build runs on the development machine.

| Change | Extra commands in precheck | three_ways selection | Where |
| --- | --- | --- | --- |
| grammar `Cobol.kg` or grammar sources | `cobaltite-grammars`, `cobaltite-parser` (diagrams and pinned counts), `cobaltite-kg`, `cobaltite-semantics`, `cobaltite-interp`, `every_form`, docs, `source_units`, `source_cases`, `guide_source_units`, `graph_warnings`; golden full left to batch | nine case files of `grammar.cobol` | pool |
| parser sources | `cobaltite-parser` all tests (diagrams), `cobaltite-semantics`, `cobaltite-core`, `cobaltite-backend`, CLI `semantics` and `check_for`; golden full left to batch | `compile.rs` | pool |
| `crates/cobaltite-ir/src/undefined.rs` | `cobaltite-java` whole crate, interp `programs`/`mf_hostfd`/`mf_organization`/`micro_focus_bits`, Java `programs`/`mf_hostfd`/`files_and_calls`/`starting_values`, CLI `compile`, `graph_cases`, `reads`, `with_data`, `file_cases`, `flow_trace`, `jacoco`, `coverage`; golden left to batch (it also matches `ir.model` and `java.areas` on the real table) | twelve names (compile.rs, programs.rs, graph_cases.rs, with_data.rs, file_cases.txt, arithmetic_cases.txt, data_cases.txt, table_cases.txt, call_cases.txt, pointers.rs, files_and_calls.rs, starting_values.rs) | pool |
| `crates/cobaltite-java/src/*.java` | `cobaltite-java` and `cobaltite-runtime` crates where matched, the mapped CLI case binaries, `docs`; golden left to batch where `runtime.core` matches | matched rows: areas.rs 12 names, Cobol.java 11, executed.rs 11 | pool |
| `crates/cobaltite-ir/src/lower.rs` | interp and Java programs, CLI `compile`, `graph_cases`, `reads`, `source_units`, `source_cases` (and `guide_source_units` after the inventory slice), semantics tests; golden left to batch | four names (compile.rs, programs.rs, graph_cases.rs, objects.rs) | pool |
| rules unspecified or CLI messages | the matched rule/CLI/Java tests, `tables` (instant, rules step), `docs`, `precheck_test.py` | seven names for calls.toml (compile.rs, arithmetic_cases.txt, table_cases.txt, file_cases.txt, unspecified.rs, policy_of_file.rs, input.rs), five for CLI unspecified.rs | pool |
| `docs/using` page | the reading tests of the page (33 for `other-results.md`) and the 12 `guide_*` tests from `docs.three_languages`, docs in the rules step | none | pool for cargo, devbox for text |
| tables check | `python3 tools/dev/precheck.py tables` | none | devbox |

The full `three_ways` comparison (about 82k programs) and `golden` full stay for the batch merge. The rules docs tests (design_cases, docs_contents, manual_pages) are 11 tests; the guide tests are 12 separate binaries.

## Known limits

- A `three_ways` selection cannot name a dialect; dialect-scoped grammar changes are covered by the files and tests the rows name, and a finer selection needs a change of `apps/cobaltite-cli/tests/three_ways/selection.rs`, which this mapping does not make.
- `three_ways:*` and `golden:full` are not run by a task precheck; the report names them as left to the full test, and the full test of the batch runs them.
- A row of `not_yet.tsv` or `messages.tsv` that no program needs any more is found only in the full `three_ways` run; a selection cannot prove the row unused because the programs outside it may still need it. A `differences.tsv` row whose program ran with no difference fails in the selection.
- A `three_ways` name that is plain text is not checked statically; if it names no program, `three_ways` fails with its own message before running anything.
- The prose numbers of the compatibility notes are not machine-read (see the known gaps of `design/interfaces.md`); `diagrams` fails with the pinned counts and names the notes to change.
- The `Public surface` section and announcements are text and service rules; `tests_for_test.py` checks the skill text against DESIGN 18.7, the announcements are outside this mapping.
- `design/interfaces.md` is owned by the inventory slice: its Reading section is the single definition, the row edits are in `cb29464a7e` and the one remaining Reading edit is listed above.

## Interfaces touched

- `tooling.tests_for` (consumers: tooling; tests; docs): `tools/dev/tests-for.py`, `tools/dev/tests-for.tsv`, `tools/dev/tests_for_test.py`, `tools/dev/precheck.py`, `tools/dev/precheck.sh`, `tools/dev/join_check.py`, `tools/dev/join_check_test.py`; tests: `tools/dev/tests_for_test.py`, `tools/dev/precheck_test.py`, `tools/dev/join_check_test.py`; pin: `design/cases/tests-for.tsv`, `design/tests-for.md`.
- `tooling.interfaces` (consumers: design; tooling; tests; docs): `design/interfaces.tsv` rows edited as listed above (by the inventory slice), `design/interfaces.md` Reading section edit as listed above (by the inventory slice); tests: `tools/dev/tests_for_test.py`; pin: `design/interfaces.md`, `design/tests-for.md`.
