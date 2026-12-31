# Where copied text came from

## Purpose and limits

For a place in the text of a program: by which statements that text was copied in, the outermost first. The graph, `run --json`, coverage, the flow trace, `check`, `lint` and the translation to Java all tell or use it, and all ask one function.

- **Every statement which puts the text of a file in its place counts alike**: `COPY`, `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE`. "Each EXEC SQL INCLUDE statement is replaced by a copy of the file named in the statement" (Pro\*COBOL Programmer's Guide 26, p. 54); OpenESQL has it "the same as the COPY function" (HRDBRHESQL0J, our translation); for `-INC` and `++INCLUDE` see HRLHLHCOMP0H and HRLHLHCOMP0I, for `COPY` HRLHLHCOMP02.
- Not here: which file a statement takes ([copy-replace.md](copy-replace.md)); which books a program copies, the vertices `Copybook` and edges `COPIES` ([graph-inclusions.md](graph-inclusions.md)); `find copybooks` and `find copies`, which have lists of their own.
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

These ask something else of `Replaced` and stay: whether a file is being copied (`is_expanded_at`), whether a certain COPY is around a statement (`copied_by_one_of`), `Replaced::copybook`, the outermost COPY which no precompiler did (`Unread` in `crates/cobaltite-rules/src/pro_cobol_text.rs`), the innermost statement alone for the attributes `replaced-…` of the XML of a tree (`crates/cobaltite-core/src/xml.rs`, the form of Koopa), whether two tokens are of one text (`compiler_directives.rs`, `conditional_compilation.rs`, `source_characters.rs`, `notes.rs`, `reserved.rs`), and `Analysis::copied_at` of the language server, which looks for the statement in the open file by its offset.

## Data

The preprocessor gives each token of a copied file an `Rc<Replaced>`: where the statement starts and ends, and in `context` the `Replaced` of the text which that statement stands in. One statement which is done makes one `Rc`.

- A word which `REPLACING` or `REPLACE` writes has the place and the chain of its operand, not of the word it replaces.
- **Tokens which are joined or cut keep the chain**, through one function, `Token::from_pieces`: `join`, `subtoken`, `subtoken_from`, `split`, `without` and `put_around` all make their tokens there. Each range of a token knows by which statement it was copied in (`Ranges::Joined`, only where they differ).
  - **Place and chain are always of the same part, the first one**, and stay so when the token is cut again.
  - Joined are: the rest of a line behind a literal which is closed in column 72 and continued with two quotation marks (`ContinuationOfLines`), the text behind a comment with a quotation mark in EXEC SQL (`SqlComments`), text of one line which `dialects.rs`, `reserved.rs` and `notes.rs` put together to separate it again, and the words of the next three.
  - `REPLACING TRAILING`: the word begins with text of the copied file, so it has its place there and its chain.
  - `REPLACING LEADING`: the word begins with the operand, so it has the place and the chain of the operand: none, where the operand stands in the program. With an empty operand it begins with what is left of the word in the copied file.
  - `RenameNames` (`PREFIXING`, `SUFFIXING` and `JOINING` of Micro Focus): what is put before the word has the place and the chain of its first character, what is put behind it those of its last.
- A line of the subject program of BASIS has the file and the line it came from and no `Replaced`: BASIS edits the source, it copies no text in. A COPY or INCLUDE in such a line is the first step of the chain of its text.

**No node is added to the syntax tree for an INCLUDE which was done.** A statement `copyStatement` in the tree is asked for by the user functions, AREACHECK and other rules, and one for an INCLUDE stops valid programs there. The chain needs none, as it is on the tokens.

## Steps

1. `Token::inclusions(&self) -> impl Iterator<Item = &Rc<Replaced>>` gives `replaced()` and then each `context`. It stands beside `Token::replaced`.
2. `cobaltite_ir::syntax`:
   - `copied_at(token) -> Option<Rc<Position>>` makes a `Position` of the start of each `Replaced`, from the outermost inwards, so that each has the one around it in `copied_at`.
   - `source_place(node) -> Position` is `position(node)` with `copied_at` of its first token. `Lowerer::source_place` calls it.
   - `CopiedLines` with `at(&Position)`, made by `copied_lines(root)`: for each file and line of copied text the chain of the first token which stands there. `with_copies` (`lower.rs`) and `errors` (`prototypes.rs`) use it for an error whose position was made without a token. Both names are `pub(crate)`.
3. `cobaltite_java::syntax::position(node)` is `cobaltite_ir::source_place(node)`.
4. `Places::of` in the graph takes the chain from the first token of the node, each step as `file:line:column` with `file_of`.
5. **Coverage records are of the same program only if their text was copied in by the same statements.** `is_same` asks for the id, file, hash and session, for the ids of the statements by their position, and, in `is_copied_alike`, over **all four lists** `procedures`, `statements`, `branches` and `decisions`, and over the `conditions` of a decision:
   - An entry has a place: its list, `id`, `statement`, `case`, and `file`, `line` and `column` of its position. A condition has that of its decision with its number and its own `file`, `line` and `column`.
   - For each place which both records have, the values of `copy` of its entries are compared, each as often as it is there: those of one record have to be among those of the other. So a record which `coverage jacoco` wrote, and which lacks entries, is still joined.
   - A place which only one of them has says nothing.
6. **One function does it for every writer.** `is_same`, `joined`, `added` and `derived` are in the module `coverage_records` of `cobaltite-runtime`, which `apps/cobaltite-cli/src/coverage.rs` and `crates/cobaltite-native/src/coverage.rs`, for compiled programs, both use.

## What is read back

A place is also compared with one that was written before. Who reads such a file, and what the new chain does there:

| Written before | Read by | Then |
| --- | --- | --- |
| a coverage file | `run --coverage`, `test`, `coverage jacoco`, a compiled program, each when it adds its counts; `coverage merge` and `coverage report` for several files | steps 5 and 6: the old record stays with its counts, the new one stands beside it. The next run adds to the new one |
| a compiled program | it adds its counts to a file, with the chains and the rule of the version which compiled it | on a file which has a record of now the places of included text stand twice. Not to be helped here: `coverage.md` says to compile again, or to start a new file |
| Java classes and the exec file of JaCoCo | `coverage jacoco`, with a translation of now | nothing: the classes are the same, but where the translation was wrong or refused. JaCoCo then takes a class for another one |
| a base layer of `analyze` | `--base` | every unit is analysed again, as its key has the hash of the executable. A program which is `kept`, as its source cannot be read now, has the chains of the base until it can be read |
| the index of `find` and `export`, the names of `analyze` | the same commands | nothing: they have the same key |

## Decisions

| Decision | Why |
| --- | --- |
| The chain is read from the token, not found from the nodes before it | "The last COPY of this file before the node" is right for `COPY` alone. For the other forms it is empty, or that of a COPY of the same file. For `COPY` alone the two are equal: 96,294 nodes compared, no difference |
| `copied_lines` keeps the first text of a line | An error in a member which is copied twice is told once, at the first copy, also with two COPY statements. To tell each copy needs a token at every error (Known limits) |
| `FORMAT` of the graph stays | No shape and no value is new, a result is corrected ([units](../docs/ai/graph-export/units.md#units-keys-and-the-manifest)). The key of a unit has the hash of the executable, so an upper layer has all units again |

## Refusals

None is new. **`not supported in Java: two statements at the same place of the source, brought in by the same COPY statements`** (`check_positions` in `crates/cobaltite-java/src/procedures.rs`) stays, with fewer programs: Java finds what a statement means by its position. A member which is included twice has two places now and is translated. What is left is a statement which `REPLACE` or `REPLACING` writes as a whole and which stands twice in one text: both have the place of the operand (CPT-020). There `run` and compiled programs do it; in Java write the statement itself, or COPY it.

`check_positions` looks at statements alone. **A `WHEN` which had the place of another one was translated with the subject of that one, without a word**: `EVALUATE V` tested `W`. With the chain of the token this is right for each text which is copied in (CPT-041, CPT-042); for a `WHEN` which `REPLACE` writes twice it is still wrong (CPT-044).

## Programs whose result changes

| Program | Gave | Gives |
| --- | --- | --- |
| Java: the same member with a statement, twice by `EXEC SQL INCLUDE` in one program, or by `COPY` and then by `EXEC SQL INCLUDE` | refused, "two statements at the same place" | translated, as `run` does it |
| Java: the same `WHEN` twice in one program by `EXEC SQL INCLUDE`, or by `COPY` and then by `EXEC SQL INCLUDE`, in two `EVALUATE` with other subjects | **another branch than `run`**: the second one tested the subject of the first | the branch of `run`. Translate again |
| `run --json`, a message for text of `EXEC SQL INCLUDE` | `copy` was `[]`, or the place of an earlier `COPY` of the same file | the INCLUDE, with all steps around it |
| The graph: the same text, also of `-INC` and `++INCLUDE` | no `copy`, that of an earlier `COPY`, or without the outer step | all steps |
| `run --coverage` and the flow trace: the same text | as `run --json` | the same. A coverage file of an older version keeps its record of such a program, and the new one stands beside it |

No program which runs or is translated today stops, and what a program prints is the same: of 25 programs in up to six settings (150 in all), run, compiled and translated before and after, nine gave another result, all in Java, where they were refused before; two more, with a `WHEN`, took the wrong branch in Java. `COPY` alone tells the same as by the nodes: in 3,355 programs of the tests with text of `COPY` each of 7.3 million tokens has the same statements, but those of one copybook which was deleted before its program was analysed, and had none. The graphs of the folders of programs in the tests, in three dialects and two formats, and of programs with `REPLACING LEADING` and `TRAILING` and with a closed literal which is continued, are the same byte for byte, and so are the records of coverage, which are added to one of before.

Pages which the code changes, all in English, Chinese and Japanese:

| Page | What |
| --- | --- |
| `docs/using/other-results.md` | a row for Java, refused and wrong branch, and one for `run --json`, coverage and the graph, each with a program to copy |
| `docs/translation/java.md` | statements are found by the place with the statements of all four forms |
| `docs/using/json.md` | row `copy`: `-INC` and `++INCLUDE` too |
| `docs/ai/graph-export/README.md` | row `copy`: all four forms; a row in the table of results which changed without a new format |
| `docs/ai/graph-export/units.md` | `position` of `warnings`: `copy` lists the statements of all four forms, not "the COPY statements" |
| `docs/execution/coverage.md` | "The file": `copy` names all four forms; "The counts of a run are added": the same id, file and hash, **and text which came in by the same statements**; "A file does not tell the format of its ids": the list gets the text of `EXEC SQL INCLUDE` and of `++INCLUDE` in a comment line, whose `copy` was empty or that of a `COPY`, with the advice to compile again; and the sentence "the ids of the graph are the same" stays true |

The comments at the head of `coverage.rs` ("`copy` the COPY statements", "added only to those of the same source"), of `is_same`, and of `Position::copied_at` in `crates/cobaltite-ir/src/lib.rs` say the same.

## Tests

One new test file of cobaltite-cli, `copied_text`, which writes each program with its members into a folder of its own, for Pro\*COBOL unless the row says another dialect:

| Test | Rows | Drives |
| --- | --- | --- |
| `places_of_run` | CPT-001 to 008, 010, 013, 014 | `run --json` for `copy`; `run`, the compiled program and Java for the text of the message. In 013 and 014 `compile` and `java` refuse with the text of `run` |
| `texts_copied_twice` | CPT-015 to 019, 021, 022, 041, 042 | run, compiled, Java: the output |
| `a_statement_which_replace_writes_twice` | CPT-020 | run and compiled give the output, Java refuses with its words. This is the only place which reaches the refusal, so it holds its words |
| `no_node_for_an_include` | CPT-023 | run |
| `places_of_the_graph` | CPT-024 to 027, 029, 033 | `analyze`: `copy` of the vertices and edges named |
| `a_when_which_replace_writes_twice` | CPT-043 | run and compiled. In Java it is a defect (CPT-044), with a line in `three_ways/differences.tsv`, which has to go when Java is right |
| `counts_of_an_older_file` in `coverage` | CPT-030, 036 to 040 | The old file is made from the new one: `copy` of the text in question is emptied. Then run, a compiled program and `coverage merge` in both orders add to it. Expected: two records, no place twice, the counts of each |
| `coverage_of_included_text` in `coverage` | CPT-031, 035 | run and a compiled program with `--coverage`; `coverage jacoco` |
| `a_member_included_twice_has_its_own_sites` in `flow_trace` | CPT-032 | the `copy` of the sites and of the graph; `the_graph_has_what_the_runs_show` runs the same program, `included-twice` |
| `places_of_check_and_lint` | CPT-034 | `check --json`, `lint --json` |
| `the_guide_on_included_files` | CPT-001, 015, 041 | the program of the guide, in the three languages |

`records_of_the_same_statements_are_joined` in `coverage_records` holds the comparison itself, for each list and in both orders. A test of the crate `cobaltite-core` holds `inclusions` for a token of no copied text, of one and of two statements.

## Known limits

- A program which an older version compiled with `--coverage` adds its counts by the rule of that version (What is read back).
- An error of `run` before the program starts, in a member which is copied twice, names the first copy alone, by whichever statement (CPT-013, CPT-014).
- CPT-020 and CPT-044, above: a statement or a `WHEN` which `REPLACE` writes twice, in Java.
- The desktop application shows a word which `REPLACING LEADING` writes, as `NEW-PARA`, as its operand in the `COPY` statement, `NEW-`, as it does with a whole word which `REPLACING` writes: `Builder::tokens` in `crates/cobaltite-backend/src/convert.rs` finds a word written over a copybook by its place, and that is the operand's.
