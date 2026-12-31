# Where copied text came from

## Purpose and limits

For a place in the text of a program: by which statements that text was copied in, the outermost first. The graph, `run --json`, coverage, the flow trace, `check`, `lint` and the translation to Java all tell or use it, and all ask one function.

- **Every statement which puts the text of a file in its place counts alike**: `COPY`, `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE`. "Each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement" (Pro\*COBOL Programmer's Guide 26, p. 54); OpenESQL has it "the same as the COPY function" (HRDBRHESQL0J, our translation); for `-INC` and `++INCLUDE` see HRLHLHCOMP0H and HRLHLHCOMP0I, for `COPY` HRLHLHCOMP02.
- Not here: which file a statement takes ([copy-replace.md](copy-replace.md)); which books a program copies, the vertices `Copybook` and edges `COPIES` ([graph-and-dataflow.md](graph-and-dataflow.md)); `find copybooks` and `find copies`, which have lists of their own.
- Users read [the positions in JSON](../docs/using/json.md) (row `copy`) and [the positions of the graph](../docs/ai/graph-export/README.md) (row `copy`).
- Cases: [cases/copied-text.tsv](cases/copied-text.tsv).

## Parts

| Place | What it does with the chain |
| --- | --- |
| `Token::inclusions` in `crates/cobaltite-core/src/data.rs` | **The one answer**: the `Replaced` of each statement by which the token came in, the innermost first |
| `copied_at`, `source_place` and `copied_lines` in `crates/cobaltite-ir/src/syntax.rs` | Make the `Position` of the IR with its `copied_at` |
| `position` in `crates/cobaltite-java/src/syntax.rs` | `source_place` of the IR, nothing of its own |
| `Places::of` in `crates/cobaltite-graph/src/lib.rs` | The property `copy` of a vertex and of an edge |
| `each_report` in `apps/cobaltite-cli/src/flow_trace.rs` | `source_place` of the IR |
| `Paths::copy` in `apps/cobaltite-cli/src/json.rs`, `Place::of_token` in `crates/cobaltite-lint/src/lib.rs`, `copied_through` in `crates/cobaltite-backend/src/lib.rs`, `replacing_chain` in `crates/cobaltite-backend/src/convert.rs` | Walk `inclusions` in place of a loop of their own. What they tell does not change |

These read `Position::copied_at` and are not changed: `ir_position` (`json.rs`), `position` (`coverage.rs`), `site` (`flow_trace.rs`), `jacoco_lines.rs`, `compile.rs`, `java.rs`, `same_text` and `Recorder::site` (`crates/cobaltite-interp/src/memory.rs`), `key` (`crates/cobaltite-java/src/lib.rs`). The generated LLVM code has positions of file, line and column only.

These ask something else of `Replaced` and stay: whether a file is being copied (`is_expanded_at`), whether a certain COPY is around a statement (`copied_by_one_of`), `Replaced::copybook`, the formats of lines in `compiler_directives.rs`, and `Analysis::copied_at` of the language server, which looks for the statement in the open file by its offset.

## Data

The preprocessor gives each token of a copied file an `Rc<Replaced>`: where the statement starts and ends, and in `context` the `Replaced` of the text which that statement stands in. One statement which is done makes one `Rc`.

- A word which `REPLACING` or `REPLACE` writes has the place and the chain of its operand, not of the word it replaces.
- A line of the subject program of BASIS has the file and the line it came from and no `Replaced`: BASIS edits the source, it copies no text in. A COPY or INCLUDE in such a line is the first step of the chain of its text.

**No node is added to the syntax tree for an INCLUDE which was done.** A statement `copyStatement` in the tree is asked for by the user functions, AREACHECK and other rules, and one for an INCLUDE stops valid programs there. The chain needs none, as it is on the tokens.

## Steps

1. `Token::inclusions(&self) -> impl Iterator<Item = &Rc<Replaced>>` gives `replaced()` and then each `context`. It stands beside `Token::replaced`.
2. `cobaltite_ir::syntax`:
   - `copied_at(token) -> Option<Rc<Position>>` makes a `Position` of the start of each `Replaced`, from the outermost inwards, so that each has the one around it in `copied_at`.
   - `source_place(node) -> Position` is `position(node)` with `copied_at` of its first token. It has no second parameter any more. `Lowerer::source_place` calls it.
   - `Copies` becomes `CopiedLines` with `at(&Position)` alone, made by `copied_lines(root)`: for each file and line of copied text the chain of the first token which stands there. `with_copies` (`lower.rs`) and `errors` (`prototypes.rs`) use it for an error whose position was made without a token. Both names are `pub(crate)`; the crate exports `source_place` and `end_of_statements`, and no longer `copies` and `Copies`.
3. `cobaltite_java::syntax::position(node)` is `cobaltite_ir::source_place(node)`. The `thread_local` `COPIES` and `copied_at` go.
4. `Places::of` in the graph takes the chain from the first token of the node, each step as `file:line:column` with `file_of`. `Places::copies` and `Places::chain` go; `Places::order` stays, as the order of statements needs it.
5. `is_same` in `coverage.rs`: two records are of the same program only if, besides what it asks today, no statement has an id which the other record has at other positions only. Without this the counts of a file which an older version wrote and those of now stand side by side in one program, each statement of an INCLUDE twice (CPT-030).

The order of these steps does not matter for a user; they are one commit, as 2 changes what 3 and `flow_trace.rs` call.

## Decisions

| Decision | Why |
| --- | --- |
| The chain is read from the token, not found from the nodes before it | "The last COPY of this file before the node" is right for `COPY` alone. For the other forms it is empty, or that of a COPY of the same file. For `COPY` alone the two are equal: 96,294 nodes compared, no difference |
| `copied_lines` keeps the first text of a line | An error in a member which is copied twice is told once, at the first copy, also with two COPY statements. To tell each copy needs a token at every error (Known limits) |
| `FORMAT` of the graph stays | No shape and no value is new, a result is corrected ([units](../docs/ai/graph-export/units.md#units-keys-and-the-manifest)). The key of a unit has the hash of the executable, so an upper layer has all units again |

## Refusals

None is new. **`not supported in Java: two statements at the same place of the source, brought in by the same COPY statements`** (`check_positions` in `crates/cobaltite-java/src/procedures.rs`) stays, with fewer programs: Java finds what a statement means by its position. A member which is included twice has two places now and is translated. What is left is a statement which `REPLACE` or `REPLACING` writes as a whole and which stands twice in one text: both have the place of the operand (CPT-020). There `run` and compiled programs do it; in Java write the statement itself, or COPY it.

## Programs whose result changes

| Program | Gave | Gives |
| --- | --- | --- |
| Java: the same member with a statement, twice by `EXEC SQL INCLUDE` in one program, or by `COPY` and then by `EXEC SQL INCLUDE` | refused, "two statements at the same place" | translated, as `run` does it |
| `run --json`, a message for text of `EXEC SQL INCLUDE` | `copy` was `[]`, or the place of an earlier `COPY` of the same file | the INCLUDE, with all steps around it |
| The graph: the same text, also of `-INC` and `++INCLUDE` | no `copy`, that of an earlier `COPY`, or without the outer step | all steps |
| `run --coverage` and the flow trace: the same text | as `run --json` | the same. A coverage file of an older version keeps its record of such a program, and the new one stands beside it |

No program which runs or is translated today stops, and what a program prints is the same: of 25 programs in up to six settings (150 in all), run, compiled and translated before and after, nine gave another result, all in Java, where they were refused before. `COPY` alone gives the same graph byte for byte.

The guide tells it: a row in `docs/using/other-results.md` for Java and one for `run --json`, coverage and the graph, each with a program to copy; the row `copy` of `docs/using/json.md` names `-INC` and `++INCLUDE` too, and the row `copy` of `docs/ai/graph-export/README.md` names all four forms in place of "COPY statements"; the table of results which changed without a new format in the same README has a row. All in English, Chinese and Japanese.

## Tests

One new test file of cobaltite-cli, `copied_text`, which writes each program with its members into a folder of its own, for Pro\*COBOL unless the row says another dialect:

| Test | Rows | Drives |
| --- | --- | --- |
| `places_of_run` | CPT-001 to 008, 010, 013, 014 | `run --json` for `copy`; `run`, the compiled program and Java for the text of the message. In 013 and 014 `compile` and `java` refuse with the text of `run` |
| `texts_copied_twice` | CPT-015 to 019, 021, 022 | run, compiled, Java: the output |
| `a_statement_which_replace_writes_twice` | CPT-020 | run and compiled give the output, Java refuses with its words. This is the only place which reaches the refusal, so it holds its words |
| `no_node_for_an_include` | CPT-023 | run |
| `places_of_the_graph` | CPT-024 to 027, 029, 033 | `analyze`: `copy` of the vertices and edges named |
| `counts_of_an_older_file` in `coverage` | CPT-030, 031, 035 | run and a compiled program with `--coverage`; `coverage jacoco` |
| a case of `flow_trace` | CPT-032 | `the_graph_has_what_the_runs_show` with the member included twice |
| `places_of_check_and_lint` | CPT-034 | `check --json`, `lint --json` |

A test of the crate `cobaltite-core` holds `inclusions` for a token of no copied text, of one and of two statements.

## Known limits

- An error of `run` before the program starts, in a member which is copied twice, names the first copy alone, by whichever statement (CPT-013, CPT-014).
- CPT-020, above.
