# The graph: which program copies which book

**Not yet in the code.** The graph has only the `COPY` statements inside a program. This page is the design for the other forms and places; each row of its table which says `defect` tells what is missing. The chain `copy` of a place is another matter and stands in [copied-text.md](copied-text.md), which this rests on.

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
| `ParseResults::inclusions` in `crates/cobaltite-parser/src/parser.rs`, then `ParseOutcome`, `Retained` (`crates/cobaltite-backend`) and `cobaltite_graph::Source` | The statements which the two stages of the preprocessor parsed, **done or not**, as trees, `is_applied` telling which: those of `CopyInclude` and behind them those of `SqlInclude`, each in the order of the text. Each stage notes a statement where it knows whether it was done: `nxt1` and `library_include` of `CopyInclude`, `nxt1` of `SqlInclude`. `handled_directives` stays as it is for those who count and check |
| A module `inclusions` of `crates/cobaltite-graph`, which is new | `Inclusions::of(tree, model, source, places)`: every inclusion of the file with its form, book, place and program |
| `program` in `crates/cobaltite-graph/src/lib.rs` | Writes the edges and `summary["copybooks"]` from the list of its program. `copy_statements` goes |
| `shared` in `crates/cobaltite-graph/src/calls.rs` | Makes the vertices from the summaries, unchanged |
| `left_as_words(tree)` and `copies_left_in_block(node)` in `crates/cobaltite-core/src/trees.rs` | Without preprocessing: the statements which the grammar left as words. Below, step 2 |
| `analyze_unit`, `UnitState`, `keep_from` in `apps/cobaltite-cli/src/analyze.rs` | Carry `unplaced_copies` through every way a unit is made. Below, [the list in the manifest](#the-list-in-the-manifest) |

`Source` is built in `crates/cobaltite-backend/src/lib.rs`, `crates/cobaltite-backend/examples/loop_phases.rs`, `apps/cobaltite-cli/src/flow_trace.rs` and `apps/cobaltite-cli/tests/three_ways/ways.rs`. The last three do not look at `COPIES`; they give an empty list, and say so in a comment.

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
| Id of the edge | as today: `COPIES` alone where the program has one inclusion of the book, else `COPIES[file:line:column]`. **New: where two of them have the same `file:line:column`, the chain of `copy` stands before it, joined by `>`** | `program:P COPIES[src/P.cbl:5:12>copy/NEST.cpy:1:12] copybook:copy/CV.cpy` |
| Vertex of a book which was found | `copybook:<path>` with `path`, `found: true`, and `builtin: true` for one of Cobaltite, for every form | `copybook:<builtin>/oracle/SQLCA.cpy` |
| Vertex of one which was not | `copybook:?<NAME>` with `name`, `found: false`; a missing `COPY X` and a missing `INCLUDE X` share it | `copybook:?NOPE` |
| `unplaced_copies` of a unit in the manifest | every inclusion of the source which has no edge at its place, each `{"form", "book", "position"}`, `book` being the id which the vertex has or would have, and `position` as in `warnings`. `program` too, where the program is known and stands in the graph as the base has it. Left out where there is none | [below](#the-list-in-the-manifest) |

`FORMAT` rises, as `form`, `outside` and `unplaced_copies` are new: to the number behind that of the last delivery which was pushed. Several changes of one delivery share that number, and the README of the graph has one table for it.

## Steps

1. **One walk over the tree** gathers the tokens in their order, each with the innermost program around it (`model.programs` by the address of the node), and the inclusions which have a node:

   | Node | Form | Taken where |
   | --- | --- | --- |
   | `copyStatement` without `copyResource` | `COPY` | always; `found` as it has a copybook |
   | `execSQLStatement` which is not applied and whose words are `EXEC` or `EXECUTE`, `SQL`, `INCLUDE` | `INCLUDE` | always, so `found: false`. Its name is what stands before `END-EXEC`, without quotation marks and in capitals. The words are asked, not the node `includeStatement`, which a literal such as `'no.pe'` does not make |
   | the statement of `-INC` or `++INCLUDE` of a directive, `inc` or `include` below `mf` | `-INC`, `++INCLUDE` | it has a copybook; or it is not applied, so `found: false`, with the first word behind the keyword as its name. **Applied without a copybook is level 1 of LIBRARIAN or PANVALET, which ignores it: nothing** (HRCDRHCDIR8W, HRCDRHCDIR93) |

   The program is the one around the node. `library_include(directive)` of `trees.rs` answers the last line; `included_by_sql(node) -> Option<String>`, the name of the member, is new beside it for the one before. `is_include` there asks it and keeps its exemption of SQLCA and SQLDA, whose items are known without the file; the graph has none, as with `COPY SQLCA`.
2. **What has no node is added**, each only where no inclusion of step 1 begins at the same place on the same path (step 3):
   - **With preprocessing: `Source::inclusions`.** An INCLUDE which was done has no node. A `COPY` or INCLUDE which was not done stands in the text as words where the grammar has no place for it: in a block of EXEC SQL, EXEC CICS or EXEC DLI, in text which the grammar skips (`88 X COPY M.`, `01 B PIC COPY M.`), in a comment-entry where the dialect does `COPY` there. The stage has parsed it, so its name, library, place and end are known, as for each `Missing copybook` in `warnings`. Behind the place where a source could not be read, no statement has a node.
   - **Without preprocessing** (`expand = false`) the list is empty. Then `left_as_words` looks for `COPY` with a name, and for `EXEC SQL INCLUDE` with one, in the words which are of no block, of no statement which has a node, and of no comment text. It goes on behind the period of a `COPY`, so that a `COPY` in its `REPLACING` is none. `copies_left_in_block` gives each `COPY` in a block, where `copy_left_in_block` gives the first; that one asks it. The name is the word behind `COPY` or `INCLUDE`, the library the one behind `OF` or `IN`; the end is the period.

     The search of the certainty of messages of `check` for the same words (`first_not_done` in `crates/cobaltite-semantics/src/lib.rs`) takes `left_as_words`, with `REPLACE` as a third kind which the graph passes over. So does `statements_not_read` of `left.rs` in place of `in_skipped_text`: its one warning then counts the statements in `01 B PIC COPY M.` and `88 X EXEC SQL INCLUDE M END-EXEC.` too, which it does not count now.

   The program of one is that of the **first token of any kind at its start or behind it**, also a space or the end of a line, as a member can be empty. With the first word instead, an empty member before a nested or a following header goes to the wrong program.
3. **"Behind" is asked on the path of the token**: the starts of its `inclusions`, the outermost first, and then its own start. The INCLUDE has such a path too. Step by step from the outside:
   - another file: not behind, look at the next token. That is so only with BASIS, where lines of two files stand among each other; the end of the line of the INCLUDE is of its own file and is found;
   - the same line and column: go one step inwards. A path which goes on where that of the INCLUDE ends is of a token of its member: behind; one which ends there too is the first token of a statement which was not done: found;
   - a later place, but not behind `Replaced::end` of the statement by which the INCLUDE itself came in: not behind. These are the words of its `REPLACING`;
   - any other later place: behind; an earlier one: not. A word which `REPLACE` writes has the place of its operand, which is earlier, so it is passed over.

   The tokens are gone through **once** for the statements of `SqlInclude`, which has them in the order of the text, so the search for the next one goes on where the last one ended, and once for those of `CopyInclude`.
4. **No program around it** (`outside`): the edge goes to the program of the next token which has one; behind the last program to the last one which is in no other program.
5. **No edge** where a program would be a guess. Then the inclusion goes into `unplaced_copies`:
   - the source could not be parsed to its end (`is_broken`), and nothing at or behind the inclusion is in the tree, or no program follows it;
   - the file has no program, or gives no tree.
6. The inclusions of each program are put in the order of the text, then grouped by book, as today.
7. `++INCLUDE` in a comment line has only a comment token, which `start_token` skips. Its place is that of `raw_start_token`, which is also the step that its text has in `copy`.

### The list in the manifest

`unplaced_copies` is made in `unit_with` and handed on as `Unit::unplaced`; for a source without a tree `graph_shared` in `crates/cobaltite-backend/src/lib.rs` fills it. From there a unit is made, copied, taken from the base or cut, and the list goes with it in each of these places of `analyze.rs`:

| Place | What it does |
| --- | --- |
| `analyze_unit` | Takes it from `Unit`, with paths relative to the project, as `warnings`. A source which is refused as a whole has none: nothing of it was read, as `errors` says |
| `write_base`, and `write_upper` for a unit analysed now, or once more for its names | From `Analyzed` into `UnitState`. `write_upper` also copies an `Analyzed` field by field |
| `write_upper` for **a unit reused from the base** | `old["unplaced_copies"]`, as `warnings`. Without it a unit loses its list in the first upper layer in which it did not change |
| `UnitState::keep_from`, **a program which the error cut and which the base has whole** | What was read of it is taken out, its edges too. Each edge `COPIES` among them becomes an entry with `program`, the id of the program which is kept. All of them, not only the new ones: the edges of the base are of the text of the base, and their lines are not those of the source |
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
| The statements are taken from the stage which tells that a book is missing, not looked for in the tree | Each `Missing copybook` in `warnings` then has its edge or its entry, wherever it stands. The grammar has a node for a `COPY` in some places only |
| A kept program does not get the new edges | Its vertices and edges are of the base as a whole; an edge of the text of now would point to lines which the rest does not have |
| The whole chain only in an id which would be double | An id stays as it was, but where it was double, or where a second inclusion of the book is told now |

## What a reader of the graph has to change

This goes into `docs/ai/graph-export/README.md` ("A graph written by an older version") and `units.md`, in English, Chinese and Japanese. The rows `copy`, `Copybook` and `COPIES` there name all four forms, no longer "COPY statement" alone.

- **Write a new base layer**: a base of the format before is refused. Upper layers then work as before: an edge `COPIES` belongs to the unit of its program and goes with it, so `delete.jsonl` never names one, and an old id needs no deletion.
- **More vertices and edges**: a program with `EXEC SQL INCLUDE SQLCA` has an edge to `copybook:<builtin>/oracle/SQLCA.cpy`. Who wants the `COPY` statements alone asks for `form = 'COPY'`.
- **`outside: true`** is not text of the program at the start of the edge.
- **Ids**: `COPIES` becomes `COPIES[…]` where a second inclusion of the book is told now. Read `file`, `line` and `copy` from the properties, not from the id.
- **`unplaced_copies`** is the list to look at before "no program copies this book" is said: with the edges it has every inclusion of the source, also for a unit with `kept`.
- **A `COPY` which was not done has an edge everywhere**, also in EXEC SQL, EXEC CICS and in text which is not understood, with `found: false` at its vertex.

The format before had two edges with one id where a book which copies another is copied twice in a program. ArcadeDB 26.12.1 imports them, and then `schema.sql` fails at the unique index on the id of `COPIES`: `Found duplicate key in index`. So no upper layer could be applied to such a graph.

## Tests

One new test file of cobaltite-cli, `graph_inclusions`. Each program is analysed as a project of its own, and **every test compares that all ids of the edges of the file differ**.

| Test | Rows | How |
| --- | --- | --- |
| `forms_and_places` | GRI-001 to 006, 010 to 012, 030 to 033, 035 to 039, 040 to 043, 050, 051, 070 | the edges and vertices as a list of id, form, place, `copy` and `outside` |
| `programs_as_with_copy` | GRI-020 to 026 | each file twice, with INCLUDE and with COPY: the programs, lines and `outside` are equal, and the expected program stands in the test too |
| `unplaced` | GRI-034, 060 to 068 | the entry of the unit in the manifest, the edges, and that each place of a `Missing …` in `warnings` has an edge or an entry |
| `each_missing_book_is_told`, over all sources of `tests/graph` and `tests/compile` | | the same comparison; the statements which cannot be parsed are listed with their reason |
| `old_base_format_is_refused` in `graph`, as it is | GRI-080 | |
| `includes_in_an_upper_layer` | GRI-081 | `delete.jsonl`, `upsert.jsonl` |
| `arcadedb_imports_the_base` in `graph`, with GRI-010 in its project | GRI-082 | only with ArcadeDB; `forms_and_places` holds the ids without it |

GRI-083 has no test: a limit of time in a test fails on a busy machine. `copybooks_and_routines` in `graph` and the expected files with a `COPIES` edge get `form`. The counts of `COPIES` in `docs/ai/ai-loop.md` are measured again with `tools/ai-loop/drill.py`, as its programs name SQLCA.

## Measured

With the image which `tools/arcadedb.sh` starts, and a program which copies a book twice that copies another one (GRI-010):

| Graph | `IMPORT DATABASE` | `CREATE INDEX … ON COPIES (id) UNIQUE` |
| --- | --- | --- |
| two edges with one id | done, all edges are there | HTTP error, `DuplicatedKeyException` with the id |
| ids by step 6 and the table above | done | done |

The search of step 3 for 80 INCLUDEs and 377,000 tokens takes 0.09 s with one pass, where the whole analysis takes 6.6 s.

## Refusals

None.

## Known limits

- Without preprocessing a `COPY` or INCLUDE in a comment-entry, also directly behind PROGRAM-ID, is taken as comment and has no edge (GRI-033): whether the dialect does it there is asked only by the preprocessor.
- Without preprocessing a source which gives no tree tells no inclusion: the unit is `incomplete`, and nothing of it is known. With preprocessing the stages have them (GRI-034, GRI-062).
- A `COPY` whose text cannot be parsed, as `COPY.` without a name, has no edge, as it names no book. The unit is `incomplete`, or a warning has its place.
- `find copybooks` and `find copies` have lists of their own, with other gaps.
