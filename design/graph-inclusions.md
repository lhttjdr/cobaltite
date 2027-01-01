# The graph: which program copies which book

The chain `copy` of a place is another matter and stands in [copied-text.md](copied-text.md), which this rests on.

## Purpose and limits

`Copybook` vertices and `COPIES` edges for every statement which puts the text of a file in its place: `COPY`, `EXEC SQL INCLUDE`, `-INC`, `++INCLUDE`, done or not, in a program or outside every program.

- That they count alike rests on the pages named in [copied-text.md](copied-text.md#purpose-and-limits). The form of the graph is ours.
- Nothing is refused, and `run`, compiled programs and Java do not change.
- Not here: `COPY RESOURCE` of ACUCOBOL-GT, which brings in no text; the BASIS statement, which names the program edited and copies nothing; `find copybooks` and `find copies`.
- Users read [the graph export](../docs/ai/graph-export/README.md) and [units](../docs/ai/graph-export/units.md).
- Cases: [cases/graph-inclusions.tsv](cases/graph-inclusions.tsv).

## Parts

| File | What it does |
| --- | --- |
| `crates/cobaltite-parser/src/preprocessing/sql_include.rs` | Sets the copybook of an INCLUDE which was done, beside `set_applied`. The statement stays out of the tree |
| `ParseResults::inclusions` in `crates/cobaltite-parser/src/parser.rs`, then `ParseOutcome`, `Retained` (`crates/cobaltite-backend`) and `cobaltite_graph::Source` | The statements which the two stages of the preprocessor parsed, **done or not**, as trees, `is_applied` telling which: those of `CopyInclude` and behind them those of `SqlInclude`, each in the order of the text. Each stage notes a statement where it knows whether it was done: `nxt1` and `library_include` of `CopyInclude`, `nxt1` of `SqlInclude`. `handled_directives` is for those who count and check. `Inclusions` of `trees.rs` has them as `parsed`, beside what the search in the text found (`written`, `library`) |
| `crates/cobaltite-graph/src/inclusions.rs` | `Inclusions::of(tree, model, source, places)`: every inclusion of the file with its form, book, place and program |
| `program` in `crates/cobaltite-graph/src/lib.rs` | Writes the edges and `summary["copybooks"]` from the list of its program |
| `shared` in `crates/cobaltite-graph/src/calls.rs` | Makes the vertices from the summaries, unchanged |
| `written_in(tokens, …)` in `crates/cobaltite-core/src/trees.rs`, asked by `statements_written` in `crates/cobaltite-parser/src/preprocessing/left.rs` | The one search in the text for `COPY`, `EXEC SQL INCLUDE` and `REPLACE`, whatever the parser made of them. Below, step 2 |
| `analyze_unit`, `UnitState`, `keep_from` in `apps/cobaltite-cli/src/analyze.rs` | Carry `unplaced_copies` through every way a unit is made. Below, [the list in the manifest](#the-list-in-the-manifest) |

`Source` is built in `crates/cobaltite-backend/src/lib.rs`, `crates/cobaltite-backend/examples/loop_phases.rs`, `apps/cobaltite-cli/src/flow_trace.rs` and `apps/cobaltite-cli/tests/three_ways/ways.rs`. The last three do not look at `COPIES`; they give none, as a comment says.

## Data

One `Inclusion`:

| Field | Value |
| --- | --- |
| `form` | `COPY`, `INCLUDE`, `-INC` or `++INCLUDE` |
| `book` | the id and properties of the vertex, below |
| `at` | the position with `unit`, as `Places::of` gives it |
| `program` | the index of the program which gets the edge, or none |
| `outside` | the statement stands in no program |

### In the graph

| Where | What | Example |
| --- | --- | --- |
| Edge `COPIES`, `form` | always there | `"form":"INCLUDE"` |
| Edge `COPIES`, `outside` | `true` where the statement stands in no program; else left out | `"outside":true` |
| Edge `COPIES`, position | `file`, `line`, `column`, `end_line`, `end_column`, `copy` of the statement. For `EXEC SQL INCLUDE` from `EXEC` to `END-EXEC`, or to its period | |
| Id of the edge | `COPIES` alone where the program has one inclusion of the book, else `COPIES[file:line:column]`. Where two of them have the same `file:line:column`, the chain of `copy` stands before it, joined by `>` | `program:P COPIES[src/P.cbl:5:12>copy/NEST.cpy:1:12] copybook:copy/CV.cpy` |
| Vertex of a book which was found | `copybook:<path>` with `path`, `found: true`, and `builtin: true` for one of Cobaltite, for every form | `copybook:<builtin>/oracle/SQLCA.cpy` |
| Vertex of one which was not | `copybook:?<NAME>` with `name`, `found: false`; a missing `COPY X` and a missing `INCLUDE X` share it | `copybook:?NOPE` |
| `unplaced_copies` of a unit in the manifest | every inclusion of the source which has no edge at its place, each `{"form", "book", "position"}`, `book` being the id which the vertex has or would have, and `position` as in `warnings`. `program` too, where the program is known and stands in the graph as the base has it, and `reason` for one which step 6 cannot explain. Left out where there is none | [below](#the-list-in-the-manifest) |

`FORMAT` rises, as `form`, `outside` and `unplaced_copies` are new: to the number behind that of the last delivery which was pushed. Several changes of one delivery share that number, and the README of the graph has one table for it.

## Steps

1. **One walk over the tree** gathers the tokens in their order, each with the innermost program around it (`model.programs` by the address of the node), and the inclusions which have a node:

   | Node | Form | Taken where |
   | --- | --- | --- |
   | `copyStatement` without `copyResource` | `COPY` | always; `found` as it has a copybook |
   | `execSQLStatement` which is not applied and whose words are `EXEC` or `EXECUTE`, `SQL`, `INCLUDE` | `INCLUDE` | always, so `found: false`. Its name is what stands before `END-EXEC`, without quotation marks and in capitals. The words are asked, not the node `includeStatement`, which a literal such as `'no.pe'` does not make |
   | the statement of `-INC` or `++INCLUDE` of a directive, `inc` or `include` below `mf` | `-INC`, `++INCLUDE` | it has a copybook; or it is not applied, so `found: false`, with the first word behind the keyword as its name. **Applied without a copybook is level 1 of LIBRARIAN or PANVALET, which ignores it: nothing** (HRCDRHCDIR8W, HRCDRHCDIR93) |

   The program is the one around the node. `library_include(directive)` of `trees.rs` answers the last line; `included_by_sql(node) -> Option<String>`, the name of the member, is beside it for the one before. `is_include` there asks it and keeps its exemption of SQLCA and SQLDA, whose items are known without the file; the graph has none, as with `COPY SQLCA`.
2. **One search in the text finds every statement, and each one it finds has an edge or an entry in `unplaced_copies`.** No reader of a single place (a node, a block, skipped text, the text behind an error) can leave one out, as none of them is asked for the list. A statement counts once, by its place on its path (step 3); the node of step 1 is taken first, then what the preprocessor parsed, then what the search found.
   - **The search** (`written_in`) goes once through the tokens of the whole source as the parser got them, also those behind the place of an error. Comments and literals are tokens of their own and no words. It takes:
     - `EXEC SQL INCLUDE` with a name, everywhere: also behind a block whose END-EXEC is missing, and in a comment-entry. That is as `SqlInclude` does it; no page of Pro\*COBOL, OpenESQL or Db2 tells of an INCLUDE there;
     - `COPY` with a name. In a block from EXEC to END-EXEC only with its period, at once or behind a phrase of COPY, as `COPY` is a word there (`LOB COPY`, a table of this name). In a comment-entry only for a dialect whose page does not make it text there ([copy-replace.md](copy-replace.md#decisions)), and with its period;
     - `REPLACE`, whose operands are passed over, as those of `REPLACING` are: a `COPY` in them is none.

     The name is the word behind `COPY` or `INCLUDE`, the library the one behind `OF` or `IN`, the end the period. `-INC` and `++INCLUDE` are among the directives. What IGNOREEXEC makes comments is left out. A source without the words COPY, INCLUDE and REPLACE is not searched.
   - **With preprocessing** the statements which were done are not in that text: `CopyInclude` and `SqlInclude` have parsed them, and have the library and the end of each other one too.
   - **The one warning without preprocessing** (`statements_not_read` in `left.rs`) counts what the search found, also in a source which could not be parsed. INCLUDE of SQLCA and SQLDA is left out, as their items are known; the graph has them. `-INC` and `++INCLUDE` are left out too: each has a message of its own, `not supported: -INC NOPE, as its file was not included`. A `REPLACE` without `==` is a word.
   - `left_as_words`, by which `Order` in `crates/cobaltite-semantics/src/lib.rs` tells how certain a message of `check` is, is the same search in the words which are of no statement of the tree.

   The program of one is that of the **first token of any kind at its start or behind it**, also a space or the end of a line, as a member can be empty. With the first word instead, an empty member before a nested or a following header goes to the wrong program.
3. **"Behind" is asked on the path of the token**: the starts of its `inclusions`, the outermost first, and then its own start. The INCLUDE has such a path too. Step by step from the outside:
   - another file: not behind, look at the next token. That is so only with BASIS, where lines of two files stand among each other; the end of the line of the INCLUDE is of its own file and is found;
   - the same line and column: go one step inwards. A path which goes on where that of the INCLUDE ends is of a token of its member: behind; one which ends there too is the first token of a statement which was not done: found;
   - a later place, but not behind `Replaced::end` of the statement by which the INCLUDE itself came in: not behind. These are the words of its `REPLACING`;
   - any other later place: behind; an earlier one: not. A word which `REPLACE` writes has the place of its operand, which is earlier, so it is passed over.

   The tokens are gone through **once** for the statements of `SqlInclude`, which has them in the order of the text, so the search for the next one goes on where the last one ended, and once for those of `CopyInclude`.

4. **A program begins with its heading.** A statement whose book is missing stays in the text, so the parser takes one before a heading into the program behind it, and makes a program of its own of one which no heading follows. `leave_programs` takes them out again: the tokens before the heading, where nothing but such statements, REPLACE and directives stands before it, and all tokens of a program which has no other word but IDENTIFICATION DIVISION, as before a FUNCTION-ID or CLASS-ID, go to the program around, or to none. So a missing book gives the same program and the same `outside` as one which was found. A program without a heading which has a division or a statement of its own is one.
5. **No program around it** (`outside`): the edge goes to the program of the next token which has one; behind the last program to the last one which is in no other program. A source which has none but that which the parser made of the statement gives the edge to that one.
6. **No edge** where a program would be a guess. Then the inclusion goes into `unplaced_copies`:
   - the source could not be parsed to its end (`is_broken`), and nothing at or behind the inclusion is in the tree, or no program follows it;
   - the file has no program, or gives no tree;
   - the search found it in a source which was parsed to its end, and it is not in the tree: `reason` is `not placed`. No source is known which does this; the entry is there so that a mistake of the parser or of these steps is seen.
7. The inclusions of each program are put in the order of the text, then grouped by book. A statement which `REPLACE` writes in two places of a program stands once in the source, so it is one inclusion of the program.
8. `++INCLUDE` in a comment line has only a comment token, which `start_token` skips. Its place is that of `raw_start_token`, which is also the step that its text has in `copy`.

### The list in the manifest

`unplaced_copies` is made in `unit_with` and handed on as `Unit::unplaced`; for a source without a tree `graph_shared` in `crates/cobaltite-backend/src/lib.rs` asks `unit_without_tree`. From there a unit is made, copied, taken from the base or cut, and the list goes with it in each of these places of `analyze.rs`:

| Place | What it does |
| --- | --- |
| `analyze_unit` | Takes it from `Unit`, with paths relative to the project, as `warnings`. A source which is refused as a whole has none: nothing of it was read, as `errors` says |
| `write_base`, and `write_upper` for a unit analysed now, or once more for its names | From `Analyzed` into `UnitState`. `write_upper` also copies an `Analyzed` field by field |
| `write_upper` for **a unit reused from the base** | `old["unplaced_copies"]`, as `warnings`. Without it a unit loses its list in the first upper layer in which it did not change |
| `UnitState::keep_from`, **a program which the error cut and which the base has whole** | What was read of it is taken out, its edges too. Each edge `COPIES` among them becomes an entry with `program`, the id of the program which is kept (`cobaltite_graph::unplaced`); one of a contained program which the base has not has none. All of them, not only the new ones: the edges of the base are of the text of the base, and their lines are not those of the source |
| `UnitState::entry` | Writes it, if it is not empty |

- `Analyzed` and `UnitState` are built with all their fields, so the compiler names each place but the one which reads the base.
- **Every level has it alike**: `full`, `control` and `summary` have all `COPIES` edges and `Copybook` vertices, and the list is made before a level leaves anything out.
- `--program` writes the whole unit of the program, with the edges of its other programs, and so the whole list.
- The vertex of `book` may be missing where no edge goes to it.

## Decisions

| Decision | Why |
| --- | --- |
| No node for an INCLUDE in the tree | A node beside `copyStatement` stops valid programs: the lists of user functions and AREACHECK do not have it |
| The edge tells the form | Pro\*COBOL reads the text of an INCLUDE and not that of a COPY (26, 2.2.8, GUID-0499C071), so a host variable counts in one and not in the other |
| One vertex for a missing name | It is one file to look for, by whichever statement |
| A statement outside goes to one program, and says so | A reader who asks who copies a book finds it; `outside` keeps it apart from the statements of the program |
| Behind an error nothing is guessed | The last program read may not be the one the statement stands in |
| The statements are taken from the stage which tells that a book is missing and from one search in the text, not looked for in the tree | Each `Missing copybook` in `warnings` then has its edge or its entry, wherever it stands. The grammar has a node for a `COPY` in some places only |
| A kept program does not get the new edges | Its vertices and edges are of the base as a whole; an edge of the text of now would point to lines which the rest does not have |
| The whole chain only in an id which would be double | An id stays as it was, but where it was double, or where a second inclusion of the book is told now |

## What a reader of the graph has to change

[The graph export](../docs/ai/graph-export/README.md) ("A graph written by an older version") and [units](../docs/ai/graph-export/units.md) tell it to users.

- **Write a new base layer**: a base of the format before is refused. Upper layers then work as before: an edge `COPIES` belongs to the unit of its program and goes with it, so `delete.jsonl` never names one, and an old id needs no deletion.
- **More vertices and edges**: a program with `EXEC SQL INCLUDE SQLCA` has an edge to `copybook:<builtin>/oracle/SQLCA.cpy`. Who wants the `COPY` statements alone asks for `form = 'COPY'`.
- **`outside: true`** is not text of the program at the start of the edge.
- **Ids**: `COPIES` becomes `COPIES[…]` where a second inclusion of the book is told now. Read `file`, `line` and `copy` from the properties, not from the id.
- **`unplaced_copies`** is the list to look at before "no program copies this book" is said: with the edges it has every inclusion of the source, also for a unit with `kept`.
- **A `COPY` which was not done has an edge everywhere**, also in EXEC SQL, EXEC CICS and in text which is not understood, with `found: false` at its vertex.

The format before had two edges with one id where a book which copies another is copied twice in a program. ArcadeDB 26.12.1 imports them, and then `schema.sql` fails at the unique index on the id of `COPIES`: `Found duplicate key in index`. So no upper layer could be applied to such a graph.

## Tests

The test file `graph_inclusions` of cobaltite-cli. **Every test compares that all ids of the edges of the file differ**.

| Test | Rows | How |
| --- | --- | --- |
| `forms_of_copy_and_include`, `ids_of_books_in_books`, `books_which_are_missing`, `library_statements`, `basis` | GRI-001 to 013, 030 to 043, 045, 046, 051, 058, 070 | the edges as a list of program, form, place, book, `outside`, `copy` and what the id has; the vertices |
| `programs_as_with_copy`, `an_include_at_the_end_of_the_file` | GRI-020 to 027, 050 | each file twice, with INCLUDE and with COPY: the programs, lines and `outside` are equal, and the expected program stands in the test too |
| `missing_books_outside_every_program` | GRI-052 to 054 | with and without preprocessing |
| `unplaced`, `unplaced_as_written`, `unplaced_in_an_upper_layer` | GRI-034, 055, 056, 060 to 069 | the entry of the unit in the manifest and the edges |
| `each_statement_of_the_case_tables_is_told`, and each project of the file by its helper `analyze` | GRI-047 | a search of the test in the lines of each source finds the same statements as edges and entries together, with and without preprocessing |
| `a_statement_which_is_not_placed_is_told` in `inclusions.rs` | GRI-048 | the lists put together by hand |
| `an_include_behind_a_block_without_end_exec` | GRI-057 | |
| `a_source_which_changes_its_format` | GRI-049 | the edges written out, as the search of the test goes by columns |
| `each_missing_book_is_told` | GRI-044 | each place of a `Missing …` in `warnings` has an edge or an entry, over all sources of `tests/graph` and `tests/compile` |
| `old_base_format_is_refused` in `graph` | GRI-080 | |
| `includes_in_an_upper_layer` | GRI-081 | `changes.json`, `delete.jsonl`, `upsert.jsonl` |
| `arcadedb_imports_the_base` in `graph`, with a book which copies another one and is copied twice | GRI-082 | only with ArcadeDB; `ids_of_books_in_books` holds the ids without it |

GRI-083 has no test: a limit of time in a test fails on a busy machine.

## Measured

With the image which `tools/arcadedb.sh` starts, and a program which copies a book twice that copies another one (GRI-010):

| Graph | `IMPORT DATABASE` | `CREATE INDEX … ON COPIES (id) UNIQUE` |
| --- | --- | --- |
| two edges with one id | done, all edges are there | HTTP error, `DuplicatedKeyException` with the id |
| ids by step 7 and the table above | done | done |

The search of step 3 for 80 INCLUDEs and 377,000 tokens takes 0.09 s with one pass. In a source of 48,000 items the search in the text takes 0.16 s and all of the steps above 0.19 s, on a loaded machine where the whole analysis takes 25 s.

## Refusals

None.

## Known limits

- Where an INCLUDE is missing between two programs, or before one behind a COPY, the parser nests the next program in the one which it makes of the statement. The edge goes to the next program, whose id is then `PROGRAM/PB`.
- A `COPY` whose text cannot be parsed, as `COPY.` without a name, has no edge, as it names no book. The unit is `incomplete`, or a warning has its place.
- `find copybooks` and `find copies` have lists of their own, with other gaps.
