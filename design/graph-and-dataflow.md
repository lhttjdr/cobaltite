# Control flow, data flow and the graph export

## Purpose and limits

How the flow of control and the uses of data are found in a program, how `cobaltite analyze` makes a graph of them, and how a later run writes only what changed.

- The reader is a tool which indexes a project for an AI: it asks which statement may run after which, and which write may give the value of which read. So the graph says "may": an edge stands for at least one path, and what is not known is said in `unknown`, not guessed.
- The format, the ids and each edge: [graph export](../docs/ai/graph-export/README.md). Units and layers: [units](../docs/ai/graph-export/units.md). This page has how it is made.
- Cases of the flow, the export and the incremental run (not yet of each statement's reads and writes): [cases/graph-and-dataflow.tsv](cases/graph-and-dataflow.tsv).

## Parts

| File | What it has |
| --- | --- |
| `crates/cobaltite-semantics/src/flow.rs` | `Flow`: the steps of a program and what follows what, with the `Case`; `Flow::reach`: what can be executed |
| `…/src/uses.rs` | `Program::uses`: each use of an item (`Use`), with its `Access` and step; the remarks on values never used or never given (`Judge`) |
| `…/src/calls.rs` | `Program::calls`, `Program::entries`: programs called, arguments, parameters and what is done with them |
| `…/src/dataflow.rs` | `DataFlow`: transfers between procedures and files, tables, screens and programs. For `cobaltite sql`, the desktop application and the names of tables in the graph; the edges of the graph between statements do not come from here |
| `crates/cobaltite-graph/src/lib.rs` | `unit_with`: the vertices and edges of one source file |
| `…/src/control.rs` | Basic blocks, `FLOWS_TO`, `PERFORMS` (`control`, `Cfg`) |
| `…/src/data.rs` | Items, files, `USES`, and the reaching definitions (`reaches`, `definitions`) |
| `…/src/{sql,cics,mq}.rs` | Tables and columns, containers and transactions, the parameters of IBM MQ |
| `…/src/calls.rs` | `summary` of a program; `links` and `shared`, made from all summaries |
| `…/src/ids.rs` | The names of programs in ids |
| `apps/cobaltite-cli/src/analyze.rs` | The command: `write_base`, `write_upper`, levels, the name cache |
| `…/src/index_cache.rs` | `key_of`, `unchanged_since`; also the index kept by `export` and `find` |
| `…/src/unit_file.rs` | The binary unit file `.cgu` |

Two modules have "data flow" in their name and answer different questions: `dataflow.rs` of the semantics tells what goes in and out of the program by paragraph, `data.rs` of the graph tells which statement gives a value to which.

## Data and states

### The flow

`Flow::steps` has a `Step` for each statement and for four things which are none:

| `StepKind` | What it is |
| --- | --- |
| `Statement` | A statement; one with statements in it (IF, inline PERFORM) is what comes before them |
| `Start`, `End` | Of a section or paragraph |
| `Perform { first, last }` | The PERFORM of a range. Its `next` is only what follows its return |
| `Round` | What a loop does after each round: BY, and the test with TEST AFTER |
| `Finish` | The end of the procedure division |

- `Step::cases` has why each step follows: the branch, the phrase, WHENEVER, HANDLE CONDITION. The names in the graph are those of `Case::name`.
- `Step::after` is where a USE procedure returns to, also where no link goes there.
- `Flow::complete` is false where text is missing or not understood or a name of a procedure is not known: then nothing is said to be never executed.
- `Flow::asynchronous` is set where declaratives or labels of CICS can run at other times than the steps tell.

### The uses

A `Use` has the item, its `Access` (`Read`, `Write`, `Update`, `ReadWrite`, `Length`, `Any`), the program of the statement, the step, and:

- `implicit`: the statement does not name the item (FILE STATUS, SQLCODE, CRT STATUS, a key);
- `argument`: with `Any`, it is passed by reference. The graph writes it as `update`.

### The unit and its key

The unit is one source file. What a later run needs of it is in its entry of the manifest:

| Field | For |
| --- | --- |
| `key` | Whether it must be analysed again. None: always |
| `read` | The folders, files and variables which the analysis asked for, also those which were not there; the next run makes the key from them without parsing |
| `summary` | The links are made from it, so a unit reused is not opened |
| `not_found` | The statements whose CALL has no program in the project |

A unit of an incremental run is in one of these states:

| State | When | What is written |
| --- | --- | --- |
| reused | The key is that of the base | Nothing |
| analysed | No key, another key, or not in the base | The whole unit |
| analysed for its names | A program of the same name came to, or left, another unit | The whole unit |
| linked anew (`relinked`) | Its key is the same, but a program which it calls came or went | The unit file of the base, with the new `not_found` |
| forced | `--whole-callers`, and one of its links changed | The unit file of the base |
| removed | It is no longer in the project | Its deletion |

## Steps

### Of one program

1. `flow::build` numbers the procedures, looks ahead for ALTER and WHENEVER in the order of the source, then links the steps. WHENEVER of Pro\*COBOL comes from the whole source file (`pro_cobol`).
2. `uses::analyze` gives each reference a `Use` by the statement around it (`access`), or by what the grammar says of the place. `file_of` and `embedded` add the implicit ones. Then `Judge` makes the remarks, only where the flow is complete.
3. `cobaltite_graph::unit_with` makes the ids of the programs, then for each program its sections, paragraphs and statements. The number of a statement is its place in its paragraph.
4. `control` walks from each statement through the steps which are none to the next statements (`Walk::follow`). The statements which reach the end of a procedure are kept in `exits`; each PERFORM of a range which ends there gets an edge back from all of them. USE procedures are joined to the statements on their files. Then the statements are put into blocks.
5. `data::build` writes the items, files and `USES`. At the full level `reaches` finds the definitions.
6. The interface summary is kept aside for the links.

### Reaching definitions

1. The writes of a program are put in the order of their storage: the program, the outermost item (that which it redefines), and the place of the item in a walk of the record (`spans`). So the writes of one storage are a range of bits, and those which a write of a group replaces are a range in it.
2. A write replaces earlier ones where `always_stores` and `whole` say so, or where it is implicit.
3. The sets go over the edges of `Cfg` until nothing changes, in reverse postorder.
4. For a read, those writes in its storage count which share bytes by `share_storage`.
5. Each different set of writes of an item is one `Definitions` vertex. Its id is a hash of the ids of the writes.

### A base layer

1. The output folder is removed and made.
2. Each unit is analysed on its thread, which writes its unit file. The key is made after the parse and dropped if a file is newer than the start of the parse.
3. Where two units have a program of one name, those units are analysed again with `@<unit>` in their ids.
4. `shared` and `links` are made from all summaries. Which programs a CALL gets to is asked in one place, `Scopes::reached` of `calls.rs`, by `within` of the summaries: the nearest scope which has the name (HRLHLHCLANU008, HRLHLHPDF804; Enterprise COBOL 6.4 Language Reference, pp. 86, 87), and in it for Micro Focus a program before an ENTRY (ours: as cobaltite run; the pages give no order), as `programs_named` and `find_entry` of the run; for Micro Focus only what has the letters of the CALL is found, by `letters` of the summaries ([mf-names-of-programs.md](mf-names-of-programs.md#check-lint-and-graph), GRF-111, 116 to 121), and where these are not known a program and an ENTRY are both told; CALLS, PASSES, `ambiguous`, `not-found` and `linkage-memory` go by it (GRF-095 to 110). A called program which is not there, or which the caller cannot name, gets `program:<name>`, or `missing:<name>` where a program which is there has that id and no CALL finds it (`S2 AS "EXTY"` with `CALL "S2"`, a call prototype, a program without a PROCEDURE DIVISION).
5. `graph.ndjson` is written from the unit files in the order of the units, then `schema.sql` and last `manifest.json`.

### An upper layer

1. The manifest of the base is read. Another format or level is refused.
2. For each unit in the base the key is made from its `read`, and compared.
3. The other units are analysed; the output folder is removed first.
4. Names in more than one unit are looked at again over all units, reused ones too.
5. Links and shared vertices are made anew from all summaries and compared with those of the base by id.
6. `delete.jsonl` gets the changed and removed units, and the links and shared vertices which are gone or changed. `upsert.jsonl` gets the units written whole, the new and changed links, and every link which touches such a unit, as deleting its vertices took it away.
7. `changes.json` and `manifest.json` are written last.

### When a step fails

- A source which cannot be parsed: its unit has the reason in `errors`, `incomplete` and the programs before the place, it is told on standard error, and the run goes on. A refused source is `incomplete` without programs. `cut_programs` finds the programs which the error cut, those at the end without END PROGRAM; `cut` marks them in the graph, in their summaries and in the unit.
- In an upper layer `UnitState::keep_from` adds to an incomplete unit the programs which only its base entry has, or which are cut now and whole there (what was read of them is taken out): their vertices, edges and summaries, before the links are made, so that no call to them becomes `not-found`. The unit lists them in `kept`. A program which another unit has now is not kept.
- The warnings and errors of reading and preprocessing are in `warnings` of the unit as `check` tells them. So `analyze` reads with the parser of `check`, without preprocessing too (`Session::parse_file_as_check`).
- A unit file or output file which cannot be written or read ends the run. The manifest is written last, so a folder without one is no layer.
- A name cache which cannot be read is made again; one which cannot be written is a warning.
- A key which cannot be made is left out, so the unit is analysed again next time.

## Decisions

| Decision | Why |
| --- | --- |
| The paths go through the end of a procedure back to every PERFORM of it, not only to the one which came in | No reason is recorded. It gives more writes for a read, never fewer |
| `Flow::reach` keeps the PERFORMs apart, with a frame for each range | A remark that something is never executed must not be wrong because of a return which cannot happen |
| Conditions are not looked at | An edge says what may be; the value of a condition is known only when the program runs |
| A statement which may fail or fill only a part replaces no earlier write | The earlier value may still be there |
| Sets of writes are vertices | An edge for each write and read was 82 % of the bytes of the graph |
| The key has the hash of the executable | Any change of the program can change what it finds |
| The key has the files looked for and not found, and the listings | A new copybook can come before the one which was read |
| Links are made anew in every run, from the summaries | They depend on more than one unit; from the summaries no source is parsed |
| `not-found` is put in when a unit file is read | A unit need not be analysed again as another program comes or goes |
| The control level does not compute the definitions | It would compute what it does not write |
| `apply.sql` only on request | Another tool applies `delete.jsonl` and `upsert.jsonl` itself |

### The name of a file in a literal

Rows `GRF-147` to `GRF-155`. **State: designed, not yet in the code.**

**A `File` has the name with which `run` opens the file: the characters of the literal, without the spaces and x"00" at their end.** Today `assign_of` (`graph/src/data.rs`) takes quotation marks off the text of the literal. So `"o.dat"`, `"o.dat "` and `z"o.dat"` are three files, and two programs which work on one file have no `File` in common, without a word.

One function gives the name, `file_name_in(settings, literal)` in `semantics/src/calls.rs`:

1. The characters of the literal: `characters_of` for quotation marks, `Z`, `C` and `X`, and each part of a concatenation. That part of `external_name` in the same file becomes a function, `characters_of_literal`, which both call.
2. A literal whose characters are not known here keeps its text as it is written, as `external_name` has it: `X"82A0"`, and one with `N` or `G`, which is a name or not by the directives (HRCDRHCDIR2I, ED 11.0 ja). Two programs which write the same are still joined.
3. The end of the name, by the rule of the run:
   - without the spaces and x"00" at its end, as `trimmed_name` in `runtime/src/outside.rs`;
   - where `settings.rules.run.variable_contents` is `VariableContents::NotUsed`, which is Hitachi, only up to the first space or x"00", as `name_as_written` in `runtime/src/files.rs`. `describe_file` makes `Mapping::AsWritten` of the same value, so ir and semantics ask one rule. The value is in main and not on every branch: a tree without it has the first rule alone, and the second goes in when the two are joined (`GRF-154`).

`FileName::Literal` holds this name in place of the text of the literal. It is made in three places of `assigned.rs`, all of which take the function: ASSIGN, VALUE OF FILE-ID, and a name behind a device. Its readers:

| Reader | Then |
| --- | --- |
| `assign_of`, for `ASSIGNED_TO` and for the files in the summary of a unit (`graph/src/calls.rs`) | the name; an empty one is `Assign::Item`: no `File`, and `unknown` has `assign`, as `run` opens no file by it |
| `is_named_after_a_device` (`plain_write.rs`, the remark `FIL003`) | the name, without its own call of `characters_in` and its own cut |

- The property `assign` stays the text of the source.
- `FORMAT` stays: only the value of an id changes, not what a line holds. The key of a unit has the hash of the executable, so a base of the older program gives no unit back.
- The names stay apart by capitals and small letters, by a space before them or in them.

**Known limit**: quotation marks in the literal, `'"o.dat"'`, stay in the name of the `File`. `run` takes them off for Micro Focus, but only when it maps the name (`literal_name`), which this graph does not do.

## Refusals

- A base of another format or another level: a new base must be written.
- `--program` with a name which no unit has, or more than one (`NAME@<unit>` tells which), and `--program` with `--base` or another level.
- What the source does not tell is no refusal: the vertex has `unknown` with its reason, and the edges which are not known are left out.

## Known limits

- `analyze -o` removes the output folder whatever it holds, also the project itself or the base: a row of state `defect`.
- An upper layer given as `--base` is not refused, though its folder has neither the files of the units which it reused nor the links: a row of state `defect`.
- HANDLE ABEND: a program check at a statement which is no command of CICS has no edge to the label; the HANDLE ABEND tells it (`abend`).
- USE procedures of an outer program (GLOBAL), USE FOR DEBUGGING and USE BEFORE REPORTING have no edges.
- A CALL carries no data flow into the program called: `PASSES` joins the items, and the reader goes on from there.
- A file changed in the first milliseconds of its parse can have an earlier time and is then not seen.

## To change something

- A new statement: its branches in `Builder::statement` (flow.rs) with a `Case`, its accesses in the grammar or in `uses::access`, and in `always_stores` (data.rs) if it always stores. Each needs a row in the table.
- What a unit's lines hold: raise `FORMAT` in `cobaltite-graph`, so that old bases are refused, and add the old number to `old_base_format_is_refused`.
- Something new which the analysis reads: record it (`cobaltite_core::inputs`), or the key will not see its change.
- Something new which the links need goes into `summary`, not into the unit file.
- The fixtures in `apps/cobaltite-cli/tests/graph` compare whole outputs. `jobs_same_output` holds the output equal for any number of threads.
