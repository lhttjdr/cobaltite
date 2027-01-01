#!/usr/bin/env python3
"""Write design/interfaces.md from design/interfaces.tsv and the area prose (round 2)."""
ROOT = "/home/demo/Workspaces/koopa-rs"
COLS = ["surface", "paths", "contract", "consumers", "required", "evidence"]
raw = open(ROOT + "/design/interfaces.tsv", encoding="utf-8").read().splitlines()
rows = [dict(zip(COLS, l.split("\t"))) for l in raw[1:] if l.strip()]
by = {r["surface"]: r for r in rows}

AREAS = [
 ("Grammar and parsing", "1. Grammar and parsing", [
   "Design pages: [grammar-files.md](grammar-files.md), [program-structure.md](program-structure.md), [copy-replace.md](copy-replace.md), [debugging-lines.md](debugging-lines.md).",
   "",
   "Where the contracts stand today: `crates/cobaltite-grammars/kg/Cobol.kg` (10,556 lines) with `CobolPreprocessing.kg`, `Directives.kg`, `SQL.kg` and `CICS.kg`; dialect words and directives in `crates/cobaltite-grammars/src/dialects.rs`, `crates/cobaltite-grammars/src/decimal_comma.rs` and `crates/cobaltite-grammars/src/window1.rs`; the grammar test runner in `crates/cobaltite-stage/src`; diagram pins in `crates/cobaltite-parser/tests/diagrams.rs` lines 106 (`MF_COVERAGE`), 150 (`MF_STRICT`), 2224 (`note 4`), 2230 (`note 7`) and 2625 (`overview`), where 2224 and 2230 are the failure messages; form lists checked by `crates/cobaltite-rules/tests/every_form.rs` line 389 (`every_form_has_a_case_or_is_on_a_list`)."],
   ["grammar.cobol", "grammar.preprocessing", "grammar.sql", "parser.core", "parser.diagrams", "parser.dialects"]),
 ("Semantics", "2. Semantics", [
   "Design pages: [data-descriptions.md](data-descriptions.md), [calls.md](calls.md), [index.md](index.md), [program-structure.md](program-structure.md).",
   "",
   "Where the contracts stand today: `crates/cobaltite-semantics/src/source_units.rs` lines 205 (`is_not_the_start`), 259 (`check`) and 292 (`cause`); `crates/cobaltite-semantics/src/calls.rs` line 2964 (`fn find`, Linker) and line 465 (`fn find`); `crates/cobaltite-semantics/src/ids.rs` lines 15 (`ids!`) and 11 (`ALL`)."],
   ["semantics.model", "semantics.source_units", "semantics.calls", "semantics.ids"]),
 ("IR and lowering", "3. IR and lowering", [
   "Design pages: [data-descriptions.md](data-descriptions.md), [three-ways.md](three-ways.md), [checks-of-operations.md](checks-of-operations.md), [mf-classes.md](mf-classes.md), [files.md](files.md), [strings-functions.md](strings-functions.md), [reports.md](reports.md).",
   "",
   "Where the contracts stand today: `crates/cobaltite-ir/src` has 68 source files; the whole directory is the path of `ir.model`, and the specific rows name their modules: `crates/cobaltite-ir/src/lib.rs` line 1414 (`Place`); `crates/cobaltite-ir/src/lower.rs` lines 687 (`by_storage`), 689 (`is_recursive`) and 839 (`recursion`); extents in `crates/cobaltite-ir/src/undefined.rs` lines 132 (`extent()`), 201 (`extent()`), 379 (`extent()`) and 767 (`t.size`); `crates/cobaltite-ir/src/objects.rs` lines 471 (`recursion`), 1038 (`object_working_storage`) and 1123 (`shared_by_objects`)."],
   ["ir.model", "ir.place.size", "ir.undefined", "ir.lower.recursion", "ir.objects.storage", "ir.pointers.prototypes", "ir.files", "ir.national.strings", "ir.reports", "ir.sql"]),
 ("Shared runtime and interpreter", "4. Shared runtime and interpreter", [
   "Design pages: [library-routines.md](library-routines.md), [files.md](files.md), [move-arithmetic.md](move-arithmetic.md), [three-ways.md](three-ways.md).",
   "",
   "Where the contracts stand today: runtime declarations and calls in `crates/cobaltite-llvm/src/emit.rs` lines 36 (`cobaltite-native`), 177 (`cbl_described_call`) and 570 (`fn call`); extern C entry points in `crates/cobaltite-native/src/lib.rs` lines 279 (`cbl_start`) and 971 (`cbl_arithmetic`); Java runtime assembly in `crates/cobaltite-java/src/lib.rs` lines 132 to 237 (`include_str!`); the interpreter of `run` in `crates/cobaltite-interp/src` (30 source files)."],
   ["runtime.core", "runtime.files", "runtime.functions", "runtime.decimal", "run.interpreter"]),
 ("Java translation and runtime", "5. Java translation and runtime", [
   "Design pages: [three-ways.md](three-ways.md), [coverage.md](coverage.md).",
   "",
   "Where the contracts stand today: `crates/cobaltite-java/src/lib.rs` lines 132 to 237 (`include_str!`); `crates/cobaltite-java/src/areas.rs` lines 24 (`struct Area`) and 31 (`size`); generated registry checked by `crates/cobaltite-java/tests/unspecified.rs` lines 125 to 139 (`Unspecified.java`)."],
   ["java.translator", "java.runtime", "java.areas", "java.unspecified"]),
 ("Rules, UCA codes and messages", "6. Rules, UCA codes and messages", [
   "Design pages: [rules-as-data.md](rules-as-data.md), [unspecified-behaviour.md](unspecified-behaviour.md), [three-ways.md](three-ways.md), [reads.md](reads.md).",
   "",
   "Where the contracts stand today: `crates/cobaltite-rules/src/unspecified.rs` line 318 (`registry`) and line 381 (`decide`); `crates/cobaltite-rules/tests/unspecified.rs` line 45 (`registry_is_well_formed`); `apps/cobaltite-cli/tests/three_ways.rs` lines 495 (`judged`), 556 (`three_ways`), 566 (`not_yet.tsv`), 567 (`messages.tsv`) and 568 (`differences.tsv`); `apps/cobaltite-cli/tests/reads.rs` lines 27 (`NOT_LOWERED`) and 103 (`the_graph_has_what_the_lowered_programs_use`); `tools/dev/precheck.py` lines 133 (`languages`) and 167 (`totals`)."],
   ["rules.tables", "rules.directives", "rules.libraries", "messages.uca", "messages.three_ways", "messages.not_lowered", "messages.inventory", "messages.cli"]),
 ("Description layers", "7. Description layers", [
   "Design pages: [cics-files-queues.md](cics-files-queues.md), [cics-handle-abend.md](cics-handle-abend.md), [dli.md](dli.md), [mqi.md](mqi.md), [opentp1.md](opentp1.md), [screens.md](screens.md), [plsql-interpreter.md](plsql-interpreter.md), [procobol-statements.md](procobol-statements.md), [accept-time-out.md](accept-time-out.md).",
   "",
   "Where the contracts stand today: `crates/cobaltite-description/src/lib.rs` and `crates/cobaltite-description/src/executing.rs` (the input description and the execution of described commands); modules for cics, dli, mq, screens, markup, sql and opentp1; IR shapes in `crates/cobaltite-ir/src/cics.rs`, `crates/cobaltite-ir/src/dli.rs`, `crates/cobaltite-ir/src/communication.rs`, `crates/cobaltite-ir/src/screens.rs`, `crates/cobaltite-ir/src/markup.rs`, `crates/cobaltite-ir/src/sql.rs`; PL/SQL cases in `crates/cobaltite-plsql/src/cases.rs` and shared bind values and reserved words in `crates/cobaltite-plsql-base/src`."],
   ["description.input", "description.cics", "description.dli", "description.mq", "description.opentp1", "description.screens.markup", "plsql.database"]),
 ("Analysis: check, lint, graph, format, JSON, query", "8. Analysis: check, lint, graph, format, JSON, query", [
   "Design pages: [graph-and-dataflow.md](graph-and-dataflow.md), [format-lint.md](format-lint.md), [analyze-output.md](analyze-output.md), [json-after-odo.md](json-after-odo.md), [reads.md](reads.md).",
   "",
   "Where the contracts stand today: `crates/cobaltite-graph/src/lib.rs` line 40 (`FORMAT: u32 = 30`); `docs/ai/graph-export/README.md` lines 1 (`format 30`) and 7 (`format 30`); `crates/cobaltite-semantics/src/ids.rs` line 15 (`ids!`); `apps/cobaltite-cli/tests/json.rs` line 481 (`ids_in_the_docs`); `apps/cobaltite-cli/tests/check_for.rs` line 479 (`the_example_of_the_page`); XPath for the `query` command and the index in `crates/cobaltite-xpath/src` and `crates/cobaltite-backend/src/convert.rs`."],
   ["analysis.check_for", "analysis.json", "analysis.lint", "analysis.graph", "analysis.format", "analysis.query"]),
 ("Documentation and compatibility", "9. Documentation and compatibility", [
   "No design page of its own: the rules are in [design/README.md](README.md) and the docs pages themselves.",
   "",
   "Where the contracts stand today: `crates/cobaltite-rules/tests/docs_contents.rs` lines 126 (`every_doc_is_in_the_contents_and_every_entry_exists`) and 147 (`every_doc_opens_with_a_related_line`); `tools/dev/precheck.py` lines 119 to 148 (`docs_text`, `languages`); `apps/cobaltite-cli/tests/guide_source_units.rs` lines 9 (`PAGES`) and 16 (`fn same`); `crates/cobaltite-rules/tests/manual_pages.rs` line 102 (`cited_pages_are_tested`); `crates/cobaltite-rules/tests/pages/editions.tsv`."],
   ["docs.three_languages", "docs.compatibility", "docs.guide_messages", "docs.evidence"]),
 ("Cases, corpus and tooling", "10. Cases, corpus and tooling", [
   "Design pages: [three-ways.md](three-ways.md), [reads.md](reads.md); the table rules are in [design/README.md](README.md).",
   "",
   "Where the contracts stand today: `crates/cobaltite-rules/tests/design_cases.rs` lines 301 (`case_tables_name_tests_which_are_there`) and 331 (`design_pages_name_what_is_there_and_no_tasks`); `crates/cobaltite-rules/tests/every_form.rs` line 389 (`every_form_has_a_case_or_is_on_a_list`); `tools/dev/tests-for.py` lines 235 (`Sources`), 768 (`look`), 990 (`commands`) and 1073 (`--check`); `tools/dev/tests-for.tsv` (340 lines)."],
   ["cases.tables", "corpus.compile_tests", "test.golden_nist", "tooling.tests_for", "tooling.interfaces"]),
 ("CLI, project, editor and MQ CS", "11. CLI, project, editor and MQ CS", [
   "Design pages: [exit-status.md](exit-status.md), [written-files.md](written-files.md), [index.md](index.md).",
   "",
   "Where the contracts stand today: `apps/cobaltite-cli/src/main.rs`, `apps/cobaltite-cli/src/lib.rs`; `crates/cobaltite-backend/src/index.rs`; `apps/cobaltite-lsp/src/lib.rs`; `apps/cobaltite-gui/src/`; `crates/cobaltite-mcs/src/engine.rs`; the pseudoterminal in `crates/cobaltite-terminal/src`."],
   ["cli.commands", "project.settings", "editor.lsp.gui", "mcs.engine"]),
]
assert sum(len(a[3]) for a in AREAS) == len(rows), "area rows do not cover the TSV"
seen = {s for a in AREAS for s in a[3]}
assert seen == set(by), ("missing", set(by) - seen, "extra", seen - set(by))

def row_md(r):
    cells = [f"`{r['surface']}`" if i == 0 else r[c] for i, c in enumerate(COLS)]
    return "| " + " | ".join(cells) + " |"

out = []
out.append("""# Shared surfaces and the tests that pin them

English only, as `docs/unspecified-inventory.tsv`. The cases of the ways against each other are in [cases/three-ways.tsv](cases/three-ways.tsv); the cases of each area are in its own table under `design/cases`.

## Purpose and limits

A **shared surface** is a file, table, grammar, type, function, message registry or rule set that more than one front, area or command depends on, where a change on one side has to be met on the other side. This page is the inventory of those surfaces: what each one is, the contract that must hold between its producer and its consumers, the consumers, and the tests or tables that pin the consumer side.

It is not a list of functions, and it does not repeat the case tables or the area pages. Each row points to them. The areas are:

| Area | What it holds | Surfaces |
| --- | --- | --- |""")
for name, _, _, ids in AREAS:
    what = {
        "Grammar and parsing": "the `.kg` grammars, preprocessor, parser trees, diagrams, dialect detection",
        "Semantics": "the semantic model, source units, CALL scope, diagnostic ids",
        "IR and lowering": "`Program`, `Place`, undefined bytes, recursion/objects, files, national strings, reports, SQL",
        "Shared runtime and interpreter": "the Rust runtime used by `run` and compiled programs, and the interpreter of `run`",
        "Java translation and runtime": "the translator and the Java runtime mirror",
        "Rules, UCA codes and messages": "rule/dialect/library tables, unspecified-point registry, three-way tables, reads and inventory",
        "Description layers": "the input description, CICS, DL/I, MQ, OpenTP1, screens/markup and the SQL/PLSQL layer",
        "Analysis: check, lint, graph, format, JSON, query": "check `--for`, JSON schema, lint, graph, formatter, XPath query",
        "Documentation and compatibility": "three-language guide and README parity, compatibility tables, evidence editions",
        "Cases, corpus and tooling": "case tables and forms, compiled-program corpus, golden/NIST, tests-for and this inventory",
        "CLI, project, editor and MQ CS": "commands and help, project settings, LSP/GUI index, MQ CS engine and terminal",
    }[name]
    out.append(f"| {name} | {what} | {len(ids)} |")
out.append(f"""
Total: {len(rows)} surfaces in 11 areas, in the table `design/interfaces.tsv`. The same rows are in the tables below, kept in step with the TSV by hand; the consistency check of `tests-for.py --check` (see "Reading by tests-for.py") refuses a surface id that the TSV and the tables do not both have.
""")
out.append("""
## How a task design and its review use the inventory

- **In a task design** (the rule is in [design/README.md](README.md)): the design has an `Interfaces touched` block. Each line names one surface id from `design/interfaces.tsv`, its consumers and the tests or tables of each consumer that the change writes or keeps; `none` with the reason when no shared surface is touched. A surface that is not in the inventory yet is added to `design/interfaces.tsv` and to the tables below in the same commit, with the tables and the TSV naming the same ids.
- **In a review**: the reviewer checks that each surface id of the block exists in `design/interfaces.tsv`, that every consumer named has its consumer-side test or table in the change (or already in the tree, as the `evidence` column says), that the `required` tests of those rows are named in the report's test list, and that a change to a shared path is not left without a block line. A design that changes a shared path without naming its surface is a return.
- **In the integration design**: the integration designer reads this page and `design/interfaces.tsv` and lists, for each touched interface, its it-cases (`it/B###.md`, with their case rows).
- **In flight**: the interface list is this page and `design/interfaces.tsv`. Announcements of interface changes that are designed and passed, and of those in main, live in the PM service only (its public-surface notices), keyed by the surface ids of `design/interfaces.tsv`; there is no ledger journal file. The author reads the notices for the surfaces the change touches before coding, and adds a line of the Result public-surface block when the design passes.

## The table `design/interfaces.tsv`

Tab-separated, with the header line `surface	paths	contract	consumers	required	evidence`. Comment lines begin with `#`. One line per surface id.

| Column | Content |
| --- | --- |
| `surface` | Unique id: `<area>.<name>`, lowercase letters, digits, `.` and `_` (for example `ir.undefined`). Areas are the leading part of the id. |
| `paths` | One or more paths, directory prefixes or globs, `;` separated. A changed path matches an entry when it equals it, is inside a directory entry, or matches a glob where `*` is any characters in one segment and `**` any characters across segments (`**/` matches zero or more folders). Every entry must exist in the tree (a literal file or a directory with files, or a glob that matches at least one file). |
| `contract` | One sentence: the equivalence or rule that holds between the producer and every consumer. |
| `consumers` | `;` separated, from the fixed set: `parser`, `semantics`, `ir`, `run`, `compiled`, `java`, `check`, `lint`, `graph`, `format`, `rules`, `runtime`, `description`, `cli`, `lsp`, `gui`, `project`, `plsql`, `mcs`, `docs`, `tests`, `tooling`, `design`. Fronts are `run`, `compiled`, `java`; the analysis fronts are `check`, `lint`, `graph`, `format`. |
| `required` | `;` separated selectors; these are the tests and commands a change to one of the `paths` must run. |
| `evidence` | `;` separated tables, documents and test sources that the consumer-side pin compares against or lives in. Every entry must exist. |

`paths`, `consumers`, `required` and `evidence` are separated by `;` (a comma separates names inside one `three_ways:` selector; a comma is no separator of these columns).

### The selector grammar of `required`

| Selector | What it names | How `tests-for.py` adds it |
| --- | --- | --- |
| `test:<crate>` | all tests of crate `cobaltite-<crate>` (its test binaries and unit tests) | `self.crates["cobaltite-<crate>"]` |
| `test:<crate>:<target>` | the test binary `<target>.rs` or `<target>/main.rs` in that crate's `tests/` | `self.whole[("cobaltite-<crate>", target)]` |
| `test:<crate>:<target>::<function>` | one `#[test]` function of that binary (its root file or a `.rs` file under `tests/<target>/`) | `self.some[("cobaltite-<crate>", target)][function]` |
| `three_ways:<names>` or `three_ways:*` | comma-separated `COBALTITE_THREE_WAYS` names (a file name such as `compile.rs` or `arithmetic_cases.txt`, a case id, `file::test`, `file::test#hash`, `generated::…`, or any other text; `selection.rs` has the forms), or `*` standing alone for the whole `three_ways` test (`*` in a comma list is invalid) | `self.ways[name] = why` for each name; a lone `*` adds `self.whole[("cobaltite-cli", "three_ways")]` |
| `docs` | `docs_contents`, `manual_pages` and `design_cases` of `cobaltite-rules` | `self.others["cargo test --locked --no-fail-fast -p cobaltite-rules --test docs_contents --test manual_pages --test design_cases"]` |
| `golden:full` | `COBALTITE_GOLDEN=full` with the golden test (release, full suite) | `self.others["COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden"]`, left to the full test |
| `tables` | the static consistency check of the three-way tables (`not_yet.tsv`, `messages.tsv`, `differences.tsv`) and `reads/not-lowered.tsv` | `self.others["python3 tools/dev/precheck.py tables"]` |
| `script:<path>` | a Python test of `tools/dev/` | `self.others[f"python3 {path}"]` |
| `oracle:<function>` | a database test function of `apps/cobaltite-cli/tests/oracle.rs` | `self.databases[function]` |

`<crate>` is the package name without `cobaltite-`: `cli` is `cobaltite-cli`, `rules` is `cobaltite-rules`, `interp` is `cobaltite-interp`, and so on. The reader of step 3 below adds the `cobaltite-` prefix when it keys `Needed`.

## Reading by tests-for.py

`tools/dev/tests-for.py` reads `design/interfaces.tsv`; this section defines that reading from the code as it stands, and `design/tests-for.md` refers to it. The reader adds to the existing `Needed` fields and changes none of them. Every line citation below names the symbol or text that stands on the cited line of `tools/dev/tests-for.py`.

- `tools/dev/tests-for.py` line 24 (`CARGO`) is `cargo test --locked --no-fail-fast`; `tools/dev/tests-for.py` line 27 (`DOCUMENTS`) is `-p cobaltite-rules --test docs_contents --test manual_pages --test design_cases`, so the docs command is `cargo test --locked --no-fail-fast -p cobaltite-rules --test docs_contents --test manual_pages --test design_cases`. The golden full command is `GOLDEN` at `tools/dev/tests-for.py` line 33 (`COBALTITE_GOLDEN=full cargo test --locked --release -p cobaltite-cli --test golden`); the tables command is `TABLES` at `tools/dev/tests-for.py` line 34 (`python3 tools/dev/precheck.py tables`).
- `Needed` (`tools/dev/tests-for.py` line 627 (`class Needed`)) has `crates` (crate -> reasons), `whole` ((crate, target) -> reasons), `some` ((crate, target) -> test name -> reasons), `cases`, `databases` (oracle test name -> reasons), `others` (command string -> reasons) and `ways` (three_ways name -> reason). Keys of `crates`, `whole` and `some` use the package name `cobaltite-<crate>`: `tests-for.tsv`'s `cli:foo` becomes `cobaltite-cli` at `tools/dev/tests-for.py` line 985 (`cobaltite-{of}`), and a test function is keyed `(package(root), target)` at `tools/dev/tests-for.py` lines 679 (`package(root)`), 695 (`self.some`).
- `Needed.files` (`tools/dev/tests-for.py` lines 632-636 (`self.files`)) is `git diff --name-only --no-renames` from the merge base to the commit, plus, without a commit, `git ls-files --others --exclude-standard`.

1. **Loading.** `Sources` (`tools/dev/tests-for.py` line 235 (`class Sources`)) reads `tests-for.tsv`; the surface reader (`tools/dev/tests-for.py` line 479 (`class Surfaces`)) reads `design/interfaces.tsv` in the same way: lines that are blank or start with `#` are skipped, the first line is the header `surface	paths	contract	consumers	required	evidence`, and each other line is split by tabs into the six columns. A missing `design/interfaces.tsv` is not an error: there are then no surfaces, no md-table check and no `Interfaces touched` check. A header that is not the six columns is the fault `design/interfaces.tsv:1: the header is not surface<TAB>paths<TAB>contract<TAB>consumers<TAB>required<TAB>evidence` and no rows are read. An id must be unique and match `^[a-z][a-z0-9_]*(\\.([a-z0-9_]+))+$` (small letters, digits, `_` and at least one `.`); `contract` must be non-empty; `consumers` must have at least one entry, each in the fixed set of 23 of the `consumers` row above; `paths`, `required` and `evidence` must each have at least one `;`-separated entry. Entries of those columns are trimmed; a comma separates names inside one `three_ways:` selector only.
2. **Matching.** For each path of `Needed.files`, every surface whose `paths` has an entry that matches is collected, all of them in the order of the TSV, not the longest only as `Sources.tests` (`tools/dev/tests-for.py` line 243 (`def tests`)) takes it. An entry matches by equality, by being a directory (the path starts with the entry plus `/`), or as a glob: `*` is any characters in one segment, `**` any characters across segments and `**/` zero or more folders. Every entry of the table must exist in the tree: a file, a directory with a file under it, or a glob that matches at least one file.
3. **Adding to `Needed`.** For each matched surface and each selector of its `required`, with `crate = "cobaltite-<name>"` for the `<crate>` written in a selector and `why = f"surface {sid}: {path}"` for the changed path that matched:
   - `test:<crate>` appends `why` to `self.crates[crate]` (`tools/dev/tests-for.py` line 985 (`self.crates`) reads the same key; line 996 (`-p {crate}`) prints `-p <crate>` for all its tests);
   - `test:<crate>:<target>` appends `why` to `self.whole[(crate, target)]` (`tools/dev/tests-for.py` line 983 (`self.whole`); lines 1012-1016 (`--test`) print `--test <target>`);
   - `test:<crate>:<target>::<function>` sets `self.some[(crate, target)][function]` to append `why` (`tools/dev/tests-for.py` line 695 (`self.some`) puts a named test there; line 1017 (`{where}`) prints `-- <function>`); when the whole target is also in `self.whole` or its crate in `self.crates`, line 1013 (`is_whole`) prints the whole target and drops the function;
   - `three_ways:<names>`: each comma-separated name (trimmed, no comma inside a name) sets `self.ways[name] = why` (`tools/dev/tests-for.py` line 644 (`self.ways`); line 1024 (`COBALTITE_THREE_WAYS`) prints one command `COBALTITE_THREE_WAYS=<shlex.quote(','.join(self.ways))> cargo test ... -p cobaltite-cli --test three_ways -- three_ways` with the fixed reason "the programs which changed, or whose lines did"; the values of `self.ways` are not printed by `commands()`, and the surface line of step 4 names the surface and the changed path); a repeated name merges in the dict;
   - `three_ways:*` appends `why` to `self.whole[("cobaltite-cli", "three_ways")]`: `tools/dev/tests-for.py` lines 1004-1012 (`--test`) print the whole test `cargo test --locked --no-fail-fast -p cobaltite-cli --test three_ways`, and line 1036 (`three_ways: left to the full test`) leaves it out of `--plan` with `three_ways: left to the full test`;
   - `docs` appends `why` to `self.others[f"{CARGO} {DOCUMENTS}"]` (`tools/dev/tests-for.py` line 821 (`{CARGO} {DOCUMENTS}`) builds the same key; lines 998 (`DOCUMENTS in c`) and 1021 (`self.others.items()`) read and print it);
   - `golden:full` appends `why` to `self.others[GOLDEN]`; `tools/dev/tests-for.py` line 1035 (`"golden" in c`) lists it in `--plan` as `<that command>: left to the full test` because `golden` is in it;
   - `tables` appends `why` to `self.others[TABLES]` (`python3 tools/dev/precheck.py tables`, the static check of the three-way tables and `reads/not-lowered.tsv`);
   - `script:<path>` appends `why` to `self.others[f"python3 {path}"]` (as `of_script`, `tools/dev/tests-for.py` line 800 (`_test.py`));
   - `oracle:<function>` appends `why` to `self.databases[function]` (`tools/dev/tests-for.py` line 981 (`self.databases[name]`); line 1025 (`self.databases.items()`) prints `COBALTITE_ORACLE_SUITES=oracle bash tools/oracle-test.sh <function>`).
   The entries are those fields of the same `Needed` that `tests-for.tsv` fills, so the union is automatic: `self.crates` and `self.others` are keyed by the crate or the command string, and `is_whole` (`tools/dev/tests-for.py` line 1013 (`is_whole`)) drops a named function when its target is whole. `self.cases` is not changed. When the table has a fault, `Needed` uses only the rows with no fault and puts each fault line in its notes; the rest maps as the table says.
4. **Output.** `told()` (`tools/dev/tests-for.py` line 1047 (`def told`)) prints one line per matched surface for each changed path that matches it, before the commands, in the order of `self.files` (within a path, the order of the TSV): `surface <id> (<consumers joined with '; '>): <changed path>`. Then the commands and reasons as before (`commands()`, `tools/dev/tests-for.py` line 990 (`def commands`)) and the notes. `--plan` (`tools/dev/tests-for.py` line 1029 (`def plan`)) keeps its four fields and order: the mapped entries appear through `crates`, `whole` and `some`; `others` commands (`docs`, `golden:full`, `tables`, `script:<path>`) are printed by `commands()` (which `told()` calls) and not by `--plan`. The `#` lines of `--plan` are `<name>: needs a database` for each `oracle:` function, `<command>: left to the full test` for each `others` command whose text contains `golden` (`golden:full`), and `three_ways: left to the full test` when there are `three_ways:<names>` or a whole `three_ways` target. `precheck.sh`'s `rules` step runs the docs test binaries (`docs_contents`, `manual_pages`, `design_cases`), the five tool tests (`precheck_test.py`, `ways_test.py`, `tests_for_test.py`, `join_check_test.py`, `branch_check_test.py`) and `python3 tools/dev/precheck.py tables`; `precheck.py text` checks `tests-for.tsv` through its own `sources_without_tests` (it does not call `faults(tree)` yet); `golden:full` is left to the full test of a batch and `oracle:` to a database run. `join_check.py` reads the four-field lines and `#` lines of `--plan` as before, so it sees the mapped cargo entries and the left lines, not the `others` commands.
5. **`--check`.** `tools/dev/tests-for.py --check` (`tools/dev/tests-for.py` line 1073 (`--check`)) prints the faults of `faults(tree)` (`tools/dev/tests-for.py` line 590 (`def faults`)) and exits 1 when there are any, else prints `every source file has its tests`. `faults(tree)` is `Sources.wrong` on `tests-for.tsv` (with the lines of main) plus `unread_tables` plus `Surfaces(tree).faults`; the surfaces faults are:
   - loading: `design/interfaces.tsv:{n}: the header is not surface<TAB>paths<TAB>contract<TAB>consumers<TAB>required<TAB>evidence`; `design/interfaces.tsv:{n}: {k} columns, not 6`; `design/interfaces.tsv:{n}: surface {id} is there twice`; `design/interfaces.tsv:{n}: surface {id} is not lowercase dotted`; `design/interfaces.tsv:{n}: surface {id}: no contract`; `...: no consumer`; `...: no path`; `...: no required selector`; `...: no evidence`; `...: consumer {c} is not one of the consumers of design/interfaces.md`; `...: path {p} matches no file of the tree` (a literal file not in the tree, a directory with no file under it, or a glob with no match); `...: evidence {e} is not a file or a non-empty directory in the tree`;
   - a `required` selector: `design/interfaces.tsv:{n}: surface {id}: required {s} {why}` where `{why}` is one of the following; a selector outside the grammar of the table above, a malformed `test:` shape (no crate name, more than two `:` parts in `<crate>:<target>`, or `::` without a target) and an unknown kind give `is not a selector: {s}`:
     - `test:<crate>`: `names no crate {crate}` when neither `crates/<crate>/Cargo.toml` nor `apps/<crate>/Cargo.toml` is in the tree; `names no tests in {crate}` when the crate has no `tests/<target>.rs`, no `tests/<target>/main.rs` and no `#[test]` item in a `.rs` file under its `src/`;
     - `test:<crate>:<target>`: `names no test target {target} in {crate}` when neither `tests/<target>.rs` nor `tests/<target>/main.rs` exists in that crate;
     - `::<function>`: `names no test {fn} in {file}` (`{file}` is the root file `tests/<target>.rs` or `tests/<target>/main.rs`) unless `<function>` matches `[A-Za-z_][A-Za-z0-9_]*` and is a `#[test]` function of that root file or of a `.rs` file under `tests/<target>/`;
     - `three_ways:<names>`: each name (separated by `,`, trimmed) must be valid as `selection.rs` reads it, or the fault is `names no three_ways name {name}`, with `names no three_ways name (empty)` for an empty name (also for `three_ways:`). `three_ways:*` alone is valid as the whole-binary form; `*` in a comma list is invalid and gives `names no three_ways name *`; `generated::<text>` with non-empty text is valid; a name ending `*` needs `::` before it, an existing test binary named before `::`, and, when the prefix is not empty, a `#[test]` function of that binary which begins with the prefix (with an empty prefix, any `#[test]` function exists); a name with `#` has an 8-lowercase-hex-digit hash after the last `#` and before it one of `<file>::<test>` (existing binary and `#[test]` function), `<path>.cbl` (a `.cbl` file of that path equal to it or ending with `/` plus it under a `tests/` folder), or `<cases>.txt::<id>` (a file under a `tests/` folder named `<cases>.txt` with the block `=== <id> `, the id non-empty and matched exactly as `selection.rs` `Pattern::Program` matches it); `<file>::<test>` needs an existing test binary and a `#[test]` function of it; a name ending `.rs` must name an existing test binary; a name ending `.cbl` or `.txt` must be the basename of a file under a `tests/` folder; any other non-empty text is valid (a case id or row id of `design/cases`, or a `Pattern::Text` text; whether a name finds a program is known only to the `three_ways` test, which fails for a name for which there is nothing). A test binary is named by its path or a path suffix in the tree, by its basename `<target>.rs` or by `<target>`; its `#[test]` functions are those of its root file and of the `.rs` files under `tests/<target>/`. `<file>` may be a full path such as `apps/cobaltite-cli/tests/compile.rs`;
     - `docs`: `names no docs test {t}` for the first of `docs_contents`, `manual_pages`, `design_cases` without `apps/cobaltite-rules/tests/{t}.rs` or `crates/cobaltite-rules/tests/{t}.rs`;
     - `golden:full`: `names no golden test` without `apps/cobaltite-cli/tests/golden.rs`; `script:<path>`: `names no script {path}` unless the file is under `tools/dev/` and in the tree; `oracle:<function>`: `names no oracle test {fn}` unless `fn <fn>(` is in `apps/cobaltite-cli/tests/oracle.rs`; `tables` is accepted by form and the step is checked by `tools/dev/precheck.py tables`, which faults a missing table file (`{path}: the table file is missing` for any of `apps/cobaltite-cli/tests/three_ways/not_yet.tsv`, `messages.tsv`, `differences.tsv` and `apps/cobaltite-cli/tests/reads/not-lowered.tsv`) and passes an empty one;
   - the md-table ids of `design/interfaces.md` against `design/interfaces.tsv`, both ways, when both files exist (and the TSV header is the six columns): the md ids are the lines ``| `id` |`` between `## The surfaces` and the next `## ` heading; `design/interfaces.tsv:{n}: surface {id} has no row in the tables of design/interfaces.md` and `design/interfaces.md:{n}: the table has surface {id}, which design/interfaces.tsv does not have`;
   - `Interfaces touched`: every top-level `design/*.md` file of the tree (not files in subfolders); a block is the lines after a heading containing `Interfaces touched` or after a line whose stripped text starts `Interfaces touched:` (ids on that line after the colon count) until the next heading (a line starting `#`); every backticked id matching `[a-z][a-z0-9_]*(\\.([a-z0-9_]+))+` on those lines must be a surface id of the table, or `design/{file}:{n}: Interfaces touched names surface {id}, which the table does not have`; the check is skipped when `design/interfaces.tsv` is missing. `--check` reads no file under `.claude/ledger/`.
6. **Relation to `tests-for.tsv` and no ledger.** `tests-for.tsv` stays the per-file base (which tests a source file's own tests are). The surfaces add the cross-front checks that no single file's test names: pinned counts, the three-way selection, the message/refusal/not-lowered tables and the three-language document parity. There is no ledger journal file: the interface list is this page and `design/interfaces.tsv`, announcements of changes live in the PM service only keyed by these surface ids, and `tests-for.py --check` reads no file under `.claude/ledger/`.

## How to keep the inventory current

- A surface is added or changed in the same commit as the code or the design that changes it. The tables below are kept in step with `design/interfaces.tsv` by hand; `tests-for.py --check` compares their ids (step 5 above) and refuses a row one side does not have.
- A `paths` entry that moves is corrected in the same commit as the move; `tests-for.py --check` refuses a dead entry.
- A test named in `required` that is renamed or removed is corrected in the same commit; a gap that cannot yet have a test is written in the Known gaps section below and in the surface's `contract`, not left out of the row.

## The surfaces""")
for name, title, intro, ids in AREAS:
    out.append(f"\n### {title}\n")
    for line in intro:
        out.append(line + "\n" if line else "")
    out.append("\n| Surface | Paths | Contract | Consumers | Required tests | Pinned by |\n| --- | --- | --- | --- | --- | --- |")
    for sid in ids:
        out.append(row_md(by[sid]))
out.append("""
## Known gaps

- **The prose numbers in the compatibility notes are not machine-read.** The strict and coverage counts are pinned in `crates/cobaltite-parser/tests/diagrams.rs` (`MF_STRICT`, `MF_COVERAGE`) and the test failure message names note 4 and note 7 of the compatibility README in three languages, but no test reads the numbers in the prose. A change of a pinned count must change the notes in en, zh and ja; the review checks it.
- **No identifier `keep_values` exists.** The behaviour meant by that name today is `object_working_storage` and `shared_by_objects` in `crates/cobaltite-ir/src/objects.rs` lines 1038 (`object_working_storage`) and 1123 (`shared_by_objects`); the Java mirror has `is_shared_by_invocations` and `is_shared_by_objects` in `crates/cobaltite-java/src/objects.rs` lines 147 (`is_shared_by_invocations`) and 158 (`is_shared_by_objects`); the row `ir.objects.storage` names them.
- **The extern C declarations of generated LLVM are not read against `cobaltite-native` by a test.** `crates/cobaltite-llvm/src/emit.rs` and its `emit/` modules declare and call `cbl_*` functions that `crates/cobaltite-native/src` defines; the C compiler does not check the signatures, and no test today compares the declarations with the `pub unsafe extern "C" fn` definitions. The compiled-program tests pin the calls that programs make; a test that reads the declarations against the definitions is not yet written.
- **A `three_ways` selection cannot name a dialect.** `COBALTITE_THREE_WAYS` selects by file, test, case id or text; dialect-scoped rows list file and test names whose programs cover the dialects they name. A finer selection by dialect needs the change in `apps/cobaltite-cli/tests/three_ways/selection.rs` first.
- **Pins that need a machine or a database.** `golden:full`, `three_ways` selections, `oracle:*` and the pool-only tests are left to the full test or a pool machine, as the build rules say; a task precheck runs the selection and names the rest in its report.
- **The inventory is not a proof of every shared behaviour.** Every `.rs`, `.java` and `.kg` source file under `crates/*/src` and `apps/*/src`, including `apps/cobaltite-gui/src-tauri/src` (664), matches at least one surface row, and every `docs/` markdown page (360) matches at least one surface row; a behaviour carried by a type or function of a covered file is covered by that file's row, not by a row of its own. The consumer cells without a pin in a row's `required` selectors are recorded in the self-check matrix as `none: ...`, not hidden.
- **Some consumers have no consumer-side pin selector in `required`.** The matrix of the self-check marks each (surface, consumer) pair `pinned by <selector>` or `none: <why>`; a `none` cell means the contract names that consumer but no test in the row's `required` selectors tests it today (for example `ir.place.size` and `graph`, `messages.not_lowered` and `java`, `test.golden_nist` and `java`).
- **There is no ledger journal file.** The interface list is this page and `design/interfaces.tsv`. Announcements of interface changes are kept in the PM service only, keyed by the surface ids of `design/interfaces.tsv`.
""")
text = "\n".join(out)
# collapse triple newlines at joins
text = text.replace("\n\n\n", "\n\n")
open(ROOT + "/design/interfaces.md", "w", encoding="utf-8").write(text.rstrip() + "\n")
print("wrote interfaces.md lines", len(text.splitlines()))
