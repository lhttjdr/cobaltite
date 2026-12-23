# Graph export: control flow and data flow as JSON lines (format 13)

The JSON lines that `cobaltite analyze` writes: control flow and data flow of each program, for a graph database.

Related: [ai-loop](ai-loop.md) · [json](json.md) · [performance](performance.md) · [all docs](README.md)

Status: format 13 (2026-12-23: format 12 with ids of their own for the factory, the object, the `CLASS-OBJECT` and the methods of a class, [Ids](#ids); format 12, 2026-12-22: format 11, which added the calls of IBM MQ, with `REACHES` going through shared `Definitions` vertices, [Data flow](#data-flow)), implemented 2026-12-21 (size and speed: [Compression and speed](#compression-and-speed)). Each part is fixed by a test which pins its output (see
[Tests](#tests)).

`cobaltite analyze` writes, for each program of a project, its statement-level control-flow graph
and its data flow, and, across programs, the calls, files, tables and CICS data that join them. The
output is a graph of typed vertices and typed edges, one JSON object per line, for a graph database.
It is built for ArcadeDB, and its base layer is in the format that ArcadeDB's Neo4j importer reads.

- [The command](#the-command)
- [Layers](#layers)
- [The line format](#the-line-format)
- [Ids](#ids)
- [Positions](#positions)
- [Vertices](#vertices)
- [Edges](#edges)
- [Control flow](#control-flow)
- [Data flow](#data-flow)
- [Between programs](#between-programs)
- [Unknown](#unknown)
- [Units, keys and the manifest](#units-keys-and-the-manifest)
- [The upper layer](#the-upper-layer)
- [Control level](#control-level)
- [Summary level](#summary-level)
- [Drill down to one program](#drill-down-to-one-program)
- [Importing into ArcadeDB](#importing-into-arcadedb)
- [Compression and speed](#compression-and-speed)
- [Tests](#tests)
- [What it is built from](#what-it-is-built-from)

## The command

```
cobaltite analyze --project <dir> -o <base> [--level full|summary] [--compress gzip|none]
cobaltite analyze --project <dir> --base <base>/manifest.json -o <upper> [--whole-callers] [--apply-sql]
```

- `--project <dir>`: the project and its settings, `cobaltite.toml`, as for `export` and `find`:
  sources, dialect, format, encoding, copybook paths, SQL precompiler, CICS.
- `-o <dir>`: the output folder. It is written anew; what was there is removed.
- `--base <manifest>`: write the upper layer: what differs from that base. Without it, the base layer
  is written: the whole project.
- `--whole-callers`: in the upper layer, write each program whose edges to other programs changed
  as a whole unit. Use it when the indexing tool can only replace whole programs.
- `-j, --jobs <n>`: the files analysed together, each on a thread of its own (default: one for each
  CPU, at most 12, as each holds about 128 MB of the parse: within half of the memory available and
  1.5 GB). The output is the same with any number, as for `check`.
- `--compress gzip|none`: `gzip` is the default: `graph.ndjson.gz` and `upsert.jsonl.gz` are gzip
  (members of 8 MB compressed on threads, so the bytes are the same with any `-j`). ArcadeDB
  26.12.1 imports `.gz` by `IMPORT DATABASE`; it does not read `.zst`. `none` writes plain
  `graph.ndjson` and `upsert.jsonl`.
- `--level full|control|summary`: `full` is the default, the whole graph. `control` is the whole
graph except the reaching definitions of data: the `Definitions` vertices and the `DEFINES_INTO`
and `REACHES` edges ([Control level](#control-level)).
`summary` writes only the
  programs, routines, copybooks, files, file descriptions, tables, columns, containers,
  transactions, sections, paragraphs and CALL and EXEC CICS statements, with CONTAINS between the
  programs and their sections and paragraphs, COPIES, ASSIGNED_TO, DEFINES to file descriptions,
  STARTS, CALLS and RUNS: no other statements, basic blocks, data items, `Definitions`,
  DEFINES_INTO, REACHES, USES or PASSES
  ([Summary level](#summary-level)). The manifest records the level, and a base is used only at its
  own level.
- `--apply-sql` (with `--base`): also write `apply.sql`, the ArcadeDB script for `delete.jsonl` and
  `upsert.jsonl`. It is not written without the option.
- `--program <name>`: write a base layer of one program only, the unit of its source file at the
  full level ([Drill down to one program](#drill-down-to-one-program)).
- `--stats`: print the lines and bytes of the graph by vertex and edge type, largest first.
- `--units-plain`: write the unit files as plain `.jsonl`, not as binary `.cgu.gz` (debugging).

The exit status is 0 when the output was written, even if some programs could not be analysed. Those
are listed in the manifest with their reasons; see [Unknown](#unknown).

## Layers

The indexing tool keeps the graph in layers:

- **The base layer** is the whole project, from `analyze -o <base>`. It is loaded once.
- **An upper layer** holds only what differs from one base, from `analyze --base`. It is not a
  difference from the previous run: each upper layer is measured from the base it names. It can be
  dropped, and a new one made from the same base.

Ids are the same in both layers, so that an upper layer replaces vertices and edges of the base by
id.

## The line format

Each line is one JSON object, in the format of the APOC export of Neo4j (`apoc.export.json.all`),
which the Neo4j importer of ArcadeDB reads (ArcadeDB manual 26.11.1, §7.5 "Neo4j Importer" and §7.5.12
"Importing a Neo4j database").

A vertex:

```json
{"type":"node","id":"paragraph:PAYROLL//MAIN","labels":["Paragraph"],"properties":{"unit":"src/payroll.cbl","name":"MAIN","file":"src/payroll.cbl","line":12,"column":8,"end_line":20,"end_column":30}}
```

An edge:

```json
{"type":"relationship","id":"e0a1b2c3d4e5f6a7","label":"PERFORMS","start":{"id":"statement:PAYROLL//MAIN#3","labels":["Statement"]},"end":{"id":"paragraph:PAYROLL//CALC","labels":["Paragraph"]},"properties":{"id":"statement:PAYROLL//MAIN#3 PERFORMS paragraph:PAYROLL//CALC","unit":"src/payroll.cbl","thru":"paragraph:PAYROLL//CALC-END"}}
```

The rules for these lines:

- Each vertex has one label, its type.
- The keys come in the order of APOC: `type`, then `id`, then the rest. ArcadeDB's
  `IMPORT DATABASE` takes a file for a Neo4j export only when it holds the text
  `"type":"node","id":"` (tried on ArcadeDB 26.12.1), so sorted keys would not import.
- The APOC id of a vertex is our id. The importer joins edges to vertices by it and keeps it in the
  vertex property `id`; a vertex therefore has no `id` in `properties` (the importer would rename that
  one `_id`).
- The APOC id of an edge is only a short local key: `e` and the number of the edge in the file
  (`e1`, `e2`, ...), vertices and edges counted as they are written. Our edge id is the property
  `id`; the importer keeps properties on edges as they are. (A unit file keeps 16 hex digits of
  FNV-1a of the edge id instead, [Unit files](#unit-files).) The importer's record ids (RIDs) are
  its own and are not used.
- A property whose value is empty (an empty list, an empty string, or false; `found` and `analysed`
  keep false) is left out.
- Properties are flat: strings, numbers, booleans and lists of strings. APOC exports hold no maps, so
  a position is written as separate properties ([Positions](#positions)).
- A property whose value is empty is left out: an empty list, an empty string, `null`, and `false`
  except for `found` and `analysed` (so a position without COPY statements has no `copy`).
- In a file, all vertices come before all edges, as in an APOC export.
- Every vertex and edge of a program has the property `unit`, the unit it belongs to
  ([Units](#units-keys-and-the-manifest)). Vertices shared by programs (files, tables, columns,
  copybooks, containers) have `"unit":"shared"`.

## Ids

An id is `<kind>:<name>`. The kind keeps the ids of different types apart, as `program:A/B` (a
nested program) from `section:A/B`. Names are written in upper case, as COBOL compares them.

| Kind | Name | Example |
|---|---|---|
| `program` | the PROGRAM-ID; a nested program is `OUTER/INNER`; classes, methods and repeated names in [Names of programs](#names-of-programs) | `program:PAYROLL`, `program:SHOWS/OBJECT/show(V:S9(9):BINARY)` |
| `section` | `PROG/SECTION` | `section:PAYROLL/MAIN-SECTION` |
| `paragraph` | `PROG/SECTION/PARA`; a paragraph in no section has an empty section, `PROG//PARA` | `paragraph:PAYROLL//MAIN` |
| `statement` | `<paragraph name>#<n>`, the n-th statement of the paragraph, from 1, nested statements counted in the order of the text | `statement:PAYROLL//MAIN#3` |
| `block` | the id of its first statement, after `block:`; the entry of a paragraph with no statement is `#0` | `block:PAYROLL//MAIN#3` |
| `data` | `PROG/` and the qualified name, outermost first, with `.`; a FILLER is `FILLER~n`, the n-th of its group, from 1 | `data:PAYROLL/EMP-REC.EMP-NAME` |
| `fd` | `PROG/` and the file name of the SELECT | `fd:PAYROLL/EMP-FILE` |
| `file` | the external name of ASSIGN, as written in the program | `file:EMPFILE` |
| `table` | the table as the SQL names it, with its schema if written | `table:HR.EMPLOYEE` |
| `column` | the table and the column | `column:HR.EMPLOYEE.SALARY` |
| `copybook` | the path of the copybook, relative to the project | `copybook:copy/emprec.cpy` |
| `container` | the channel and the container, from CICS literals | `container:PAYCHAN/RATES` |
| `transaction` | the CICS transaction id | `transaction:PAY1` |
| `definitions` | the name of the data item as in its `data` id, `#`, and 16 hex digits of a hash of the writes of the set ([Data flow](#data-flow)) | `definitions:PAYROLL/EMP-REC.EMP-NAME#3ea514e648d761b4` |

Statements:

- A statement before the first paragraph of the procedure division is in the paragraph with an empty
  name: `PROG//#1`.
- A statement of a declarative section has that section in its paragraph name, as other statements
  do.
- The statement id does not change when another paragraph changes. A change inside a paragraph moves
  the ids of the statements after it in that paragraph only.

An edge id is `<from id> <LABEL> <to id>`. Where two edges of one label join the same vertices, the
case of the edge is added after the label: `block:P//A#1 FLOWS_TO[false] block:P//B#1`.

### Names of programs

The name of a program in its ids is its PROGRAM-ID, CLASS-ID and so on, in upper case, after the
names of the programs which contain it. Programs without such a name, or with the same one, are named
as follows. Coverage of `run` uses the same names ([coverage.md](coverage.md#the-file)).

- The factory, the object and the class object (`CLASS-OBJECT` of Micro Focus, 17.4 of lrooxt in
  Object COBOL 4.1) of a class are `FACTORY`, `OBJECT` and `CLASS-OBJECT`; an indexer of Micro Focus
  is `INDEXER`. A program which nothing names is named by its kind (`PROGRAM`, `METHOD`, `PROPERTY`,
  `ITERATOR`), so no id ends with `/`.
- A method is its name and its signature: the types of its USING parameters, each
  `[V:|O:]<picture>[:<usage>][[n]]` (BY VALUE, BY OUTPUT; a group is `G<bytes>`), as
  `show(V:S9(9):BINARY,V:X)`. RETURNING is no part of it, as in the signature of Enterprise COBOL
  (6.4 Language Reference, "Method signature", p. 111, and "Method overloading", p. 112). So adding,
  removing or moving an overload changes no other id.
- A method name written as a literal keeps its case. Enterprise COBOL processes it "in a
  case-sensitive manner" (p. 111); Micro Focus folds invoked names to lower case only with
  OOCTRL(+F), for Java (HRLHLHOOXT01).
- `%`, `/`, `~`, `,` and `@` in a name are written `%25`, `%2F`, `%7E`, `%2C` and `%40`, so that
  the `@` of `@<unit>` is never part of a name: a literal `PROGRAM-ID. "P@X.CBL".` is `P%40X.CBL`,
  not `P` of the unit `X.CBL`.
- In one source file, a second program with the same name in the same program, or at the top, is
  `NAME~n`, the n-th of that name, from 2. This happens only with two top-level programs with one
  PROGRAM-ID, or two methods with one signature, which Enterprise COBOL does not accept (p. 112).
- In two files of a project, two programs with one PROGRAM-ID get `@<unit>`, as follows.

Two programs of one id in different files of a project are told apart by their unit, the path of
the file: `program:PAYROLL@src/old/payroll.cbl`. A program that no other file has keeps its id.

- Which: the programs in no other program whose id another file of the project has too. All of them
  get `@<unit>`; none keeps the plain id, so no id depends on which file was there first.
- Where: after the name of the outermost program, in every id under it: `paragraph:PAYROLL@src/old/payroll.cbl//MAIN`,
  `data:PAYROLL@src/old/payroll.cbl/EMP-REC`, `program:PAYROLL@src/old/payroll.cbl/INNER`, a method
  with its signature `program:SHOWS@src/shows.cbl/OBJECT/show(V:X)`. Each
  vertex has the unit in `unit`, so taking out `@` and the unit gives the id without it.
- With `~n`: two programs of one name in one file are `NAME` and `NAME~2` (above), and
  `@<unit>` is added for other files only. With two programs `T` in `src/t.cbl` and one in
  `src/t2.cbl` the ids are `T@src/t.cbl`, `T~2` and `T@src/t2.cbl`: `~n` counts within a file,
  `@<unit>` tells files apart.
- The manifest lists them by these ids in `programs`; the summary of such a program has `plain`, its
  id without `@<unit>`.
- A CALL of the name, and a CICS transaction which names it, go to each of them, `ambiguous`
  ([Between programs](#between-programs)).
- Adding a second program of an id changes the unit of the first: its ids get `@<unit>`
  ([The upper layer](#the-upper-layer)). Removing it changes the remaining one back.
- `analyze --program NAME` of such a name is refused, naming the units; `--program NAME@<unit>`
  takes one ([Drill down](#drill-down-to-one-program)).
- `run --coverage --project <dir>` writes the same ids ([coverage.md](coverage.md#the-file)).

## Positions

The vertices that come from source text have these properties:

| Property | Meaning |
|---|---|
| `file` | the file of the text, relative to the project root, with `/`; for text from a copybook, the copybook |
| `line`, `column` | the first character; both counted from 1; the column is the character in the physical line (in fixed format, column 8 is 8), counted in characters, not bytes |
| `end_line`, `end_column` | the last character, included; left out where there is none |
| `copy` | the chain of COPY statements which brought the text in, outermost first, each as `file:line:column` of the COPY statement; `[]` for text which is not from a copybook |

The same notation is used by the JSON of `check`, `run` and `test` and by the coverage output,
written there as an object (`{"file":..., "line":..., ..., "copy":[{"file":...,"line":...,"column":...}]}`).
Only here are the properties flat.

## Vertices

| Type | What | Properties besides `id`, `unit` and the position |
|---|---|---|
| `Program` | a program, a nested one included | `name`, `source` (its file), `dialect`, `entries` (the ENTRY names), `using` (the ids of the formal parameters, in order), `analysed` (false if the analysis failed) |
| `Section` | a section of the procedure division | `name`, `declarative` |
| `Paragraph` | a paragraph | `name` |
| `Statement` | a statement | `verb` (`MOVE`, `EXEC SQL`, `EXEC CICS`, ...), `text` (the source as written, at most 200 characters, from the tokens in order: each run of spaces, line ends and comments between them is one space, tokens with nothing between them stay together, as in `G-1` or `A-1B (3:2)`, a continued word or literal is one piece, and the text of COPY REPLACING or REPLACE stands where it replaces, as `PAYROLL-WEEK` for `(TAG)-WEEK`), `ends` for STOP RUN, GOBACK and EXIT PROGRAM (`stop-run`, `goback`, `exit-program`), `mqi` for a CALL of IBM MQ (`MQOPEN`, ...; [IBM MQ](#ibm-mq)), `bytes` where a character of `text` has a code of the encoding which the text does not tell ([Characters with two codes](#characters-with-two-codes)) |
| `BasicBlock` | statements run one after the other | `statements` (their ids, in order) |
| `DataItem` | a data description entry | `name`, `level`, `section` (`file`, `working-storage`, `local-storage`, `linkage`, ...), `picture`, `usage` (`display`, `binary`, `packed`, `national`, ...), `occurs` (the most), `occurs_depending`, `redefines` (an id), `offset`, `length`, `offset_varies` ([Data flow](#data-flow)) |
| `Definitions` | a set of the writes of a data item that reach a read of it ([Data flow](#data-flow)) | `item` (the id of the data item); no position |
| `FileDescription` | a file of a program, SELECT and FD | `name`, `organization` (`sequential` if none), `access` (`sequential` if none), `assign` (as written), `sort` |
| `File` | an external file, shared by programs | `name` |
| `Table` | an SQL table or view | `name`, `schema` |
| `Column` | a column of a table | `name` |
| `Copybook` | a copybook which a COPY statement names | `path` (relative to the project; `<builtin>/...` for one which comes with cobaltite), `found`, `builtin`; for one which was not found, `name` and `library` as written |
| `Routine` | a routine of the run-time system which a CALL names: of the Micro Focus Unit Testing Framework, of DL/I, of Pro*COBOL; a call of IBM MQ | `name`, `kind` (`unit-test`, `dli`, `oracle`, `mq`), `page` for `mq` (the page of the IBM MQ reference) |
| `Container` | a CICS container | `channel`, `name` |
| `Transaction` | a CICS transaction | `name` |

### Characters with two codes

A `Statement` whose `text` has a character with another code in the source than the one which encoding the text gives has `bytes`: the text in the encodings of its files, as hex (two upper-case digits a byte), with the code of the source. Without such a character there is no `bytes`, so the lines of other programs are what they were.

- In Shift_JIS ≒ is X'8790' (NEC row 13) and X'81E0' (JIS X 0208), 纊 X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension); decoding makes one character of each pair. For Micro Focus the two codes are two characters (HRLHLHDBCS0ZU902; [input.md](input.md#the-encoding-of-the-source)).
- The code which encoding gives is that of the WHATWG Encoding Standard: X'81E0' for ≒, X'FA5C' for 纊. `MOVE '≒' TO A` of X'81E0' has no `bytes`; of X'8790' it has `bytes` `4D4F5645202787902720544F2041`.
- `bytes` covers the same characters as `text` (at most 200), the gaps one space (X'20'). One literal may have both codes; a statement from a copybook has the codes of the copybook.
- No `bytes` either where the code of such a character is not known: a character of a file in another encoding than the rest of its token, or one whose own bytes the reader did not see. Ids and names stay text.
- The key of a unit hashes the bytes of its files ([Units, keys and the manifest](#units-keys-and-the-manifest)), so changing only a code changes the unit; the units not changed keep their keys and lines.

## Edges

| Label | From | To | Properties | Unit |
|---|---|---|---|---|
| `CONTAINS` | Program, Section, Paragraph | Section, Paragraph, Statement, nested Program | `order` | the program |
| `HAS_BLOCK` | Paragraph; Section or Program for statements in no paragraph | BasicBlock | | the program |
| `FLOWS_TO` | BasicBlock | BasicBlock | `case` ([Control flow](#control-flow)) | the program |
| `PERFORMS` | Statement (PERFORM, SORT, MERGE, XML PARSE, EXEC SQL with WHENEVER ... DO PERFORM) | Paragraph or Section | `thru` (an id), `loop` (`once`, `times`, `until`, `varying`), `test` (`before`, `after`; not for `once`) | the program |
| `DEFINES` | Program | DataItem (level 01, 77, 66), FileDescription | | the program |
| `HAS_RECORD` | FileDescription | DataItem | | the program |
| `HAS_PART` | DataItem | DataItem | `order` | the program |
| `REDEFINES` | DataItem | DataItem | | the program |
| `OVERLAPS` | DataItem | DataItem | | the program |
| `USES` | Statement | DataItem | `access` (`read`, `write`, `update`, `length`, `any`), `implicit`, `mq_parameters` ([IBM MQ](#ibm-mq)) | the program |
| `DEFINES_INTO` | Statement (a write) | Definitions | | the program |
| `REACHES` | Definitions | Statement (a read) | | the program |
| `READS`, `WRITES` | Statement | FileDescription, Table, Column, Container | `host` (the ids of the host variables), `into`, `from` | the program |
| `ASSIGNED_TO` | FileDescription | File | | the program |
| `COPIES` | Program | Copybook | the position of the COPY statement (`file`, `line`, `column`, `copy` for one in a copybook) | the program |
| `CALLS` | Statement | Program, Routine | `static` (true for a literal target), `via` (`call`, `link`, `xctl`, `start`) | links |
| `PASSES` | DataItem | DataItem | `order`, `passing` (`reference`, `content`, `value`, `commarea`), `statement` (the id of the CALL) | links |
| `STARTS` | Statement | Transaction | | the program |
| `RUNS` | Transaction | Program | | links |

## Control flow

Each `FLOWS_TO` edge has a `case`:

| Case | Where |
|---|---|
| `next` | the next block in the text, or the block after a statement with branches |
| `true`, `false` | IF |
| `when:<n>`, `when:other` | EVALUATE, the n-th WHEN from 1; SEARCH WHEN |
| `at-end`, `not-at-end` | READ, RETURN, SEARCH |
| `invalid-key`, `not-invalid-key` | READ, WRITE, REWRITE, DELETE, START |
| `size-error`, `not-size-error` | the arithmetic statements |
| `overflow`, `not-overflow` | STRING, UNSTRING, CALL ON OVERFLOW |
| `exception`, `not-exception` | CALL, ACCEPT, DISPLAY, XML, JSON, INVOKE |
| `eop`, `not-eop` | WRITE AT END-OF-PAGE |
| `escape`, `not-escape` | ACCEPT ON ESCAPE |
| `no-data`, `with-data` | RECEIVE |
| `catch`, `finally` | TRY |
| `go-to` | GO TO |
| `go-to:<n>`, `go-to:other` | GO TO DEPENDING ON, the n-th procedure from 1; `other` when the value is out of range |
| `altered` | a GO TO which ALTER may change: one edge for each target that some ALTER sets |
| `perform` | from a PERFORM to the first block of the procedure performed |
| `return` | from the last block of the procedure performed back to the block after the PERFORM |
| `loop`, `loop-exit` | the test of PERFORM TIMES, UNTIL and VARYING: back into the loop, and out |
| `sqlerror`, `sqlwarning`, `notfound` | EXEC SQL, through the WHENEVER in force |
| `cics:<condition>` | EXEC CICS, through HANDLE CONDITION or RESP |
| `declarative` | from a statement to a USE procedure which can run for it |

A block with no `FLOWS_TO` edge out ends the run unit or the program. Its last statement has `ends`.

How the edges are made:

- The cases are those that the flow analysis gives each link when it makes it
  (`cobaltite_semantics::flow::Case`); the export does not guess them from the text.
- A block starts at a statement that more than one edge leads to, at the target of an edge that is
  not `next`, after a statement with more than one edge out, and at each paragraph.
- A paragraph with no statement is a block of its own, `block:P/S/PARA#0`, with no statements; a
  section with none, `block:P/S/#0`.
- WHENs with no statements share those of the next WHEN: one edge for each, `when:1` and `when:2`.
  WHENs at the end with no statements, and a WHEN OTHER without statements or none at all, go on
  after the EVALUATE.
- A statement with a phrase and its NOT phrase, such as ON SIZE ERROR and NOT ON SIZE ERROR, has no
  `next` edge: one of the two is executed.
- PERFORM: `perform` from the PERFORM into the procedure; `return` from each block that reaches the
  end of the last procedure (THRU) to what follows the PERFORM. With TIMES, UNTIL or VARYING, the
  return goes to the test: `loop` back into the procedure, `loop-exit` out. The PERFORM itself
  also goes out with `loop-exit` when the test comes first.
- An inline PERFORM with a loop goes into its statements with `loop` and out with `loop-exit`; its
  last statement goes back to it with `next`.
- The end of a procedure also goes on to the next procedure (`next`), as when it is not performed.
- EXEC SQL keeps the case of its WHENEVER also when it performs (DO PERFORM).
- EXEC CICS goes to the labels of HANDLE CONDITION, AID and ABEND from the command that sets them,
  `cics:<condition>` as written (`cics:NOTFND`; `cics:ABEND` for HANDLE ABEND LABEL). CICS goes there
  at some later command; the edge stands for that.
- `declarative`: from an OPEN, CLOSE, READ, WRITE, REWRITE, DELETE, START or UNLOCK to a USE AFTER
  ERROR section of the program, when the section names one of the files of the statement, or names
  a mode (INPUT, OUTPUT, I-O, EXTEND) that an OPEN of the program opens one of them in. The end of
  the section goes back to what follows the statement, `return`. Declaratives of an outer program
  (GLOBAL), USE FOR DEBUGGING and USE BEFORE REPORTING have no edges yet.

## Data flow

- `USES` joins each statement to each data item it reads or writes, as the analysis of uses finds
  them (`Program::uses`):
  - the items written are those of MOVE (CORRESPONDING too, one edge for each item), COMPUTE and the
    other arithmetic statements, INITIALIZE (the item it names), READ INTO, RETURN INTO, ACCEPT, the
    receiving items of STRING and UNSTRING, SET, and the arguments of CALL BY REFERENCE (`update`:
    the called program may read and write them), except where a call of IBM MQ gives the direction
    of the parameter ([IBM MQ](#ibm-mq));
  - WRITE FROM and REWRITE FROM read the FROM item and write the record;
  - `length`: only the length of the item matters; `any`: its address is used, or it is the key of
    a file;
  - implicit uses (FILE STATUS, SQLCODE and the SQLCA, CRT STATUS, the keys of a file) have
    `implicit: true`;
  - a statement that uses an item in two ways has an edge for each, `USES[read]` and `USES[write]`.
- A write reaches a read when the statement which writes an item may be the last write of it before
  the statement which reads it, on some path through the control flow. It counts storage, not names:
  a write of a group reaches a read of an item in it, and a write of an item reaches a read of the
  item that REDEFINES it or overlaps it (level 66 RENAMES too). It says "may": it holds for at least
  one path.
  - The paths are those of `FLOWS_TO`, with PERFORM, its return, and the declaratives.
  - A write ends the earlier ones only where it surely gives all of their storage a value: MOVE,
    INITIALIZE, SET, and the arithmetic statements without ON SIZE ERROR, of an item that is or holds
    the earlier one, not an element of a table nor a part by reference modification. An `EXEC SQL`
    statement ends the earlier writes of the items it writes implicitly (SQLCODE and the SQLCA). READ
    INTO and ACCEPT may fail and leave the item; STRING and UNSTRING may not reach all of it; a CALL
    may not write it.
- Since format 12 the writes that reach a read go through a `Definitions` vertex, the set of them:
  `write -DEFINES_INTO-> Definitions -REACHES-> read`. Reads of one item that the same writes reach
  share the vertex, so the graph holds each set once instead of an edge for every write and read.
  - A write reaches a read for an item exactly when it has `DEFINES_INTO` to a `Definitions` vertex
    whose `item` is that item and which has `REACHES` to the read. Nothing is lost: joining the two
    edges gives the `REACHES` edges of format 11, triple for triple (tested on every fixture, on the
    NIST programs NC and on the generated programs of [Compression and speed](#compression-and-speed)).
  - `item` is on the vertex: the item read. A read has one `REACHES` for each item it reads that a
    write reaches, from the set of that item. Format 11 had `REACHES[<item id>]` where one write
    reached one read for several items; format 12 has a set for each item instead.
  - The id is `definitions:<item>#<hash>`: the item as in its `data` id, and 16 hex digits of 64-bit
    FNV-1a of the ids of the writes, sorted, each followed by a newline. The same writes of the same
    item give the same id in every run and with any `-j` (tested). Two sets with the same id (not
    seen; 64 bits) are told apart across all programs of the unit, as the sets of a GLOBAL item come
    from every program that reads it: the later one, in the order of the programs and the reads,
    hashes a salt first.
  - An upper layer does not keep the vertices of a changed unit: it deletes all of them and writes
    the unit again (`delete.jsonl`, `apply.sql`). The set ids follow the statement ids, which are
    numbered by position in their paragraph (`<paragraph>#n`):
    - an edit that keeps the statements where they are (a literal changed) keeps every set id;
    - a statement added or removed renumbers the later statements of its paragraph, so every set
      with a write among them gets a new id; the sets whose writes are all before it keep theirs
      (both tested, with `--jobs 1` and `--jobs 4`).
  - A query for the writes that reach a read, in Cypher and in the SQL of ArcadeDB:

    ```cypher
    MATCH (w:Statement)-[:DEFINES_INTO]->(d:Definitions)-[:REACHES]->(r:Statement {id: 'statement:PAYROLL//MAIN#5'})
    RETURN w.id, d.item
    ```

    ```sql
    SELECT expand(in('REACHES').in('DEFINES_INTO')) FROM Statement WHERE id = 'statement:PAYROLL//MAIN#5'
    ```

    and the reads that a write reaches: `out('DEFINES_INTO').out('REACHES')`. The `item` of each set
    is `in('REACHES').item`, from the read.
- `OVERLAPS` joins two items whose storage overlaps when neither contains the other: an item and the
  one it REDEFINES, and a level 66 item and the outermost items it RENAMES. Their parts overlap too.
- A level 66 item has the id of its record, `data:P/REC.ALIAS`, as COBOL qualifies it, and is
  defined by the program: it is no part of the record.
- Where an item is in its record, as `cobaltite layout` shows it, from the same analysis:
  - `offset`: the bytes from the start of its level 01 or 77 item; for an item in a table, of its
    first occurrence;
  - `length`: the bytes of one occurrence (`occurs` tells how many there may be);
  - `offset_varies: true` where an OCCURS DEPENDING ON before the item moves it (the `~` of
    `layout`); the offset is then that for the most occurrences;
  - `assumed: ["layout"]` where rules which are only assumed decide it (the `!` of `layout`);
  - where it cannot be told (the `?` of `layout`, such as in a record with a missing copybook),
    neither is written, and `unknown` has `layout` ([Unknown](#unknown)).
  An item and the one it REDEFINES have the same offset.

## Between programs

The edges between programs depend on more than one program, so they are not in the unit of either.
They are in the links unit. That unit is computed anew on every run, from the interface summary of each
program (see [Units](#units-keys-and-the-manifest)).

- **CALL:**
  - `CALLS` goes from the CALL statement to the program called, with `static` (true for a literal
    target) and `via` (`call`, `link`, `xctl`, `start`);
  - `PASSES` goes from each actual argument to the formal parameter of the same place in the USING of
    the program or ENTRY called, with `order` (from 1), `passing` (`reference`, `content`, `value`,
    `commarea`) and `statement` (the id of the CALL);
  - BY REFERENCE arguments and COMMAREA are passed both ways: the return edge has `back: true`;
  - where a statement is in several CALLS edges, or a pair of items in several PASSES edges, the id
    has it in brackets: `PASSES[<statement id>#<order>]`;
  - a program called that no unit has is a `Program` with `found: false`; the CALLS edge is left
    out and the statement has `unknown`: `not-found`;
  - a name which more than one program enters (two programs of one PROGRAM-ID in the files of the
    project, [Names of programs](#names-of-programs), or an ENTRY name of more than one) gets a CALLS edge to each, with
    `ambiguous: true`, and PASSES to the USING of each: which one the run unit loads depends on how
    it is built and loaded, which the source does not tell.
- **Files:**
  - each `FileDescription` is `ASSIGNED_TO` a `File` by its external name;
  - two programs that assign the same name share the `File` vertex;
  - an ASSIGN to a data item, whose value is known only when the program runs, is
    [unknown](#unknown).
- **SQL:**
  - `READS` and `WRITES` go from the EXEC SQL statement to the tables, and to the columns where the
    statement names them;
  - a literal SQL string in PREPARE or EXECUTE IMMEDIATE is read as the SQL of an EXEC SQL
    statement: its tables and columns get `READS` and `WRITES` from that statement, and it is not
    [unknown](#unknown); a text in a host variable or an expression stays `sql-dynamic`;
  - a `*` select list reads the table, not its columns;
  - host variables are listed in `host`, and are also joined by `USES` (`read` for input, `write` for
    output); `into` lists those written (INTO, VALUES, SET) and `from` those read;
  - an unqualified column of a statement with several tables has no Column edge (it is not guessed
    which table it belongs to); its Table edges remain.
- **CICS:**
  - LINK and XCTL with COMMAREA are `CALLS` (`via`), and `PASSES` from the COMMAREA item to the
    DFHCOMMAREA of the program called, both ways (`back: true`);
  - PUT, DELETE and MOVE (the target) of a CONTAINER are `WRITES`, and GET and MOVE (the source)
    are `READS` of the `Container` (`channel/name` from the literals);
  - RETURN TRANSID and START are `STARTS` of the `Transaction`;
  - `RUNS` joins a transaction to its program, where the project's `[cics.transactions]` table names
    it (in the links unit; a program it names that is in no unit is a `Program` with
    `found: false`; a PROGRAM-ID of programs in more than one file gets a `RUNS` to each, with
    `ambiguous: true`).

### IBM MQ

A CALL of the MQI is shown as such: its statement has `mqi`, and it `CALLS` a `Routine` of kind
`mq`, not a missing program. Where the page of the call gives its parameters, each argument is used
as the parameter's direction says.

- A COBOL program calls IBM MQ with a plain `CALL 'MQxxx'` and the copybooks of IBM MQ (CMQV and
  the others), with no precompiler (IBM MQ 9.4 q023750_, q023730_). The call is known by its literal
  name, or by the one name a data item can hold.
- The calls known are those whose own page of IBM MQ 9.4.x was read (the children of "Function
  calls", q101640_): MQBACK, MQBEGIN, MQBUFMH, MQCB, MQCLOSE, MQCMIT, MQCONN, MQCONNX, MQCRTMH,
  MQDISC, MQGET, MQINQ, MQMHBUF, MQOPEN, MQPUT, MQPUT1, MQSET, MQSUB. Other names are calls of
  programs as before, MQCTL, MQDLTMH, MQDLTMP, MQINQMP, MQSETMP, MQSTAT and MQSUBRQ too: their
  pages are read now ([evidence.md](evidence.md#ibm-mq-calls)), but the export does not use
  them yet.
- Parameters, from the COBOL invocation and the `Type: ... - input` line of each parameter of
  the page of the call; every call ends with CompCode and Reason (output), left out here:

  | Call | Page | Parameters (direction) |
  |---|---|---|
  | MQBACK | 9.4 q101690_ | Hconn (input) |
  | MQBEGIN | 9.4 q101700_ | Hconn (input), BeginOptions (input/output) |
  | MQBUFMH | 9.4 q101710_ | Hconn, Hmsg, BufMsgHOpts (input), MsgDesc (input/output), BufferLength (input), Buffer (input/output), DataLength (output) |
  | MQCB | 9.4 q101720_ | Hconn, Operation, CallbackDesc, Hobj, MsgDesc, GetMsgOpts (input) |
  | MQCLOSE | 9.4 q101740_ | Hconn (input), Hobj (input/output), Options (input) |
  | MQCMIT | 9.4 q101750_ | Hconn (input) |
  | MQCONN | 9.4 q101760_ | QMgrName (input), Hconn (output) |
  | MQCONNX | 9.4 q101770_ | QMgrName (input), ConnectOpts (input/output), Hconn (output) |
  | MQCRTMH | 9.4 q101780_ | Hconn, CrtMsgHOpts (input), Hmsg (output) |
  | MQDISC | 9.4 q101800_ | Hconn (input/output) |
  | MQGET | 9.4 q101830_ | Hconn, Hobj (input), MsgDesc, GetMsgOpts (input/output), BufferLength (input), Buffer, DataLength (output) |
  | MQINQ | 9.4 q101840_ | Hconn, Hobj, SelectorCount, Selectors, IntAttrCount (input), IntAttrs (output), CharAttrLength (input), CharAttrs (output) |
  | MQMHBUF | 9.4 q101860_ | Hconn, Hmsg, MsgHBufOpts, Name (input), MsgDesc (input/output), BufferLength (input), Buffer, DataLength (output) |
  | MQOPEN | 9.4 q101870_ | Hconn (input), ObjDesc (input/output), Options (input), Hobj (output) |
  | MQPUT | 9.4 q101880_ | Hconn, Hobj (input), MsgDesc, PutMsgOpts (input/output), BufferLength, Buffer (input) |
  | MQPUT1 | 9.4 q101890_ | Hconn (input), ObjDesc, MsgDesc, PutMsgOpts (input/output), BufferLength, Buffer (input) |
  | MQSET | 9.4 q101900_ | Hconn, Hobj, SelectorCount, Selectors, IntAttrCount, IntAttrs, CharAttrLength, CharAttrs (input) |
  | MQSUB | 9.4 q101930_ | Hconn (input), SubDesc, Hobj (input/output), Hsub (output) |

- For each call, a `USES` edge of an argument passed by reference has `access` from the direction
  (input `read`, output `write`, input/output `update`) and `mq_parameters`, the names of the
  parameters. `REACHES` follows them: the handle that MQOPEN may set reaches the MQCLOSE that reads
  it, and the CompCode of an earlier call does not reach MQCLOSE, which only writes it. A call may
  still fail and leave an output as it was, so it ends no earlier write.
- With fewer or more arguments than parameters, or one OMITTED, the statement has
  `unknown: ["mq-arguments"]` and its arguments stay `update`.
- Queue names are data: the item passed as the object descriptor (MQOD) holds the name, and
  `REACHES` shows the MOVE that gave it a value. The fields of MQOD are not yet told apart: the
  argument passed as ObjDesc is used as a whole (input/output). ObjectName is PIC X(48) at bytes
  12-59 by the COBOL declaration (q098100_), input except on an MQOPEN of a model queue
  (q098105_); this is recorded in the call table, not yet used.
- A program of the project with the name of a call is the target of `CALLS`, as for the other
  routines. Only `CALLS` changes: each unit is analysed without the rest of the project, so the
  statement still has `mqi`, and `USES` and `REACHES` still follow the directions of the MQI.

## Unknown

What the analysis cannot know is said so, never guessed.

- A vertex whose target or object is not known has `unknown`, a list of reasons; on a `Statement`,
  except `assign` which is on the `FileDescription`:
  - `call-target`: CALL of a data item;
  - `assign`: ASSIGN to a data item;
  - `sql-dynamic`: PREPARE or EXECUTE IMMEDIATE whose text is a host variable, an expression or not
    understood (a literal string is analyzed as static SQL);
  - `cics-dynamic`: PROGRAM, CHANNEL, CONTAINER or TRANSID names that are data items;
  - `alter`: ALTER of a procedure that is not known;
  - `not-found`: a CALL whose program is not in the project;
  - `mq-arguments`: a CALL of IBM MQ whose arguments are not as the parameters of its page.
  The edges that would have been made are left out, except for `mq-arguments`: its arguments keep
  the `USES` (`update`) and `REACHES` of any CALL BY REFERENCE.
- A `DataItem` whose place in its record cannot be told has `unknown: ["layout"]` and no `offset`
  or `length`.
- A called program that is in no unit is a `Program` with `found: false`, unless it is a routine of
  the run-time system (`Routine`).
- A program whose analysis failed has `analysed: false` and the reason in the manifest. Its vertices
  are only those which parsing gave; it has no `FLOWS_TO`, `USES` or `REACHES` edges.
- A copybook that was not found has `found: false`.

## Units, keys and the manifest

The unit is one source file: all its programs, nested ones and those after END PROGRAM included. The
unit id is the path of the file, relative to the project. The links unit has the id `links`, and the
shared vertices are in the unit `shared`.

The key of a unit is the SHA-256 of all of these:

- the bytes of the source;
- the bytes of every copybook read for it, and the paths probed for copybooks that were not found;
- the listing of each folder searched for copybooks; program files (a source extension that is not
  a copybook extension) are left out of it, unless the folder is a copybook path or the directives
  set COPYEXT, so adding or removing a program does not change the key of the other units;
- the settings that apply to the file (from `cobaltite.toml` and its overrides: dialect, format,
  encoding, SQL, CICS, directives);
- the bytes of the files the settings are read from besides `cobaltite.toml`, and the paths probed
  for them that were not there: rule files and those they extend, `cobol.dir`, `$COBDIR/etc/cobopt`,
  files of directives named by USE or DIRECTIVES;
- the environment variables COBDIR and COBOPT, and those that USE or DIRECTIVES name with `$`;
- the version of cobaltite and the hash of its executable;
- the version of the format;
- the names of its programs whose ids have `@<unit>` because another unit has a program of that id
  ([Names of programs](#names-of-programs)); a unit without them has the key it had before.

This is the key of the export index cache (`apps/cobaltite-cli/src/index_cache.rs`), with the format
version. An upper layer first computes the key of each unit from the `read` inputs kept in the base
manifest: a unit whose key is that of the base is not parsed and not written again; its summary is
taken from the base manifest for the links. A changed copybook changes the key of every unit that
copies it.

A key is computed from the files as they are after the parse, so it is kept only if none of them
changed while the unit was parsed; otherwise the unit has no key and is parsed again next time:

- the source, the files read or looked for, the folders listed and the grammar folder must all be
  no newer than the start of the parse;
- not handled: file times lag the clock (Linux: up to one tick, 4 ms at 250 Hz), so an edit in the
  first milliseconds of a parse can carry an earlier time and go unseen;
- this holds for the key in the manifest, for the name cache of drills ([Drill down to one
  program](#drill-down-to-one-program)) and for the export index cache (`.cobaltite/index.json`);
- `index_cache.rs` `unchanged_since_the_parse` and `analyze.rs` `a_file_edited_during_the_parse_is_not_kept`.

Within one run, and in the language server and the desktop application, the rules, the directives
from outside the source and the syntax they give are found once per set of settings, not once per
file. A kept value is used only while the files and variables above are unchanged:

- each file it was read from must have the same size and times (on UNIX also the inode and its
  change time), or still be missing;
- a value found from a file written less than 2 seconds before (or while it was found) is not kept,
  as a later write may leave the same time; it is found again on the next call.

So an edit of `cobol.dir` or a rule file is seen by the next file that is read. With 400 files of
Micro Focus, `crates/cobaltite-project/tests/settings_cache.rs` prints the time with and without
this cache.

The interface summary of a program is what the links depend on:
- its entries and their USING;
- the CALLs it makes, with their arguments;
- its files and their external names;
- its tables;
- its CICS COMMAREA, containers and transactions.

Its hash is in the manifest. When a unit is computed again and the hash of its summary is the same,
no other unit's links change.

`<out>/manifest.json`:

```json
{
  "format": 9,
  "cobaltite": "0.1.0+<hash of the executable>",
  "layer": "base",
  "base": null,
  "units": {
    "src/payroll.cbl": {
      "key": "<sha256>",
      "programs": ["program:PAYROLL"],
      "inputs": [{"path": "src/payroll.cbl", "sha256": "..."}, {"path": "copy/emprec.cpy", "sha256": "..."}, {"path": "copy/missing.cpy", "sha256": null}],
      "interface": "<sha256>",
      "file": "units/src/payroll.cbl.cgu.gz",
      "errors": [],
      "bad_bytes": [],
      "read": {"folders": ["/project/copy"], "files": ["/project/src/payroll.cbl", "/project/copy/emprec.cpy"], "variables": []},
      "summary": [{"program": "program:PAYROLL", "entries": [{"name": "PAYROLL", "using": [], "cics": false}], "calls": [], "files": [], "tables": [], "containers": [], "transactions": []}],
      "not_found": []
    }
  },
  "links": {"file": "links.jsonl"},
  "shared": {"file": "shared.jsonl"},
  "graph": {"file": "graph.ndjson.gz"},
  "level": "full",
  "unit_files": {"form": "cgu", "compression": "gzip"},
  "analyzed": ["src/payroll.cbl"]
}
```

Of a unit entry, `read` is what the key depends on besides the source (the folders, files and
variables read, as absolute paths), `summary` is the interface summary the links are computed from (its hash is
`interface`), and `not_found` lists the statements which name a called program the project does
not have. `analyzed` lists the units parsed on this run; with `--base` those not reused from the
base. `graph` names the graph file. `level` is `full` or `summary` ([Summary level](#summary-level)).
A base manifest of another `format` than that of this cobaltite (12), or of another `level`, is refused, telling to
write a new base layer with `analyze -o`.

`bad_bytes` of a unit entry lists the bytes of the source and of what it includes which are no character of the encoding, each as `{"file", "line", "column", "text", "in"}` at the place of its U+FFFD, `in` being `comment` or `program`; the graph has U+FFFD there ([input.md](input.md#the-encoding-of-the-source)).

The base folder:

- `manifest.json`;
- `units/<unit>.cgu.gz`, one per unit, binary ([Unit files](#unit-files); `--units-plain`: `.jsonl`);
- `shared.jsonl` and `links.jsonl`;
- `graph.ndjson.gz` (or `graph.ndjson` with `--compress none`): all of them in one file, vertices
  first, for the importer. Not `.jsonl`: ArcadeDB takes a file ending in `.jsonl` for its own export
  format, not for a Neo4j one;
- `schema.sql`: the types and the unique indexes on `id` ([Importing](#importing-into-arcadedb)).

### Unit files

`units/<unit>.cgu.gz` holds the lines of a unit in a binary form, for cobaltite itself: `graph.ndjson`
and `upsert.jsonl` are made from it, and an upper layer copies it. Other tools read `graph.ndjson`
or `upsert.jsonl`; `--units-plain` writes the same lines as `units/<unit>.jsonl`.

- The file is gzip, at its fast level. Inside, it begins with `CGU1`, then the number of lines and the number of vertex lines, which come
  first. All numbers are LEB128 varints.
- A line is cut into tokens: a string value, a number, or the text between them with the keys (such
  as `,"line":`). Each token is a number into a string table which the file builds as it goes: 0
  brings a new string (its length and bytes), and n is the n-th string. So each id, file name, COPY
  chain, label and key is written once in a file.
- An edge line is kept by its parts: its label, the ids and labels of its ends, the label part of its
  id, and the tokens of its other properties. Its id and its APOC id (the FNV-1a hash of it) are
  made again when it is read.
- Reading joins slices of the file: the JSON lines come back byte for byte, without parsing. Tests
  compare `graph.ndjson` made from binary and from plain unit files, and the whole output with
  `-j 1`, `4` and `32`.
- Each unit file is written by the thread which analysed the unit. `graph.ndjson` and
  `upsert.jsonl` read the unit files on up to 8 threads and write them in the order of the units.
- The key and the summary of a unit are in the manifest: an upper layer decides what to parse
  without opening a unit file.
- Each unit file is compressed and decompressed by the thread which writes or reads it. The
  manifest says how the unit files of a run are written: `"unit_files": {"form": "cgu", "compression":
  "gzip"}`, or `{"form": "jsonl", "compression": "none"}` with `--units-plain`; the `file` of each
  unit names its own file.
- A unit file holds the lines of its unit as analysed, before the links. The statements whose CALL
  names a program which no unit has get `not-found` when `graph.ndjson` and `upsert.jsonl` are
  written, from the `not_found` of the unit in the manifest; no unit file is written again for them.
- The code: `apps/cobaltite-cli/src/unit_file.rs`.

## The upper layer

`analyze --base <base>/manifest.json -o <upper>` parses only the units whose keys differ from the
base (and those whose `not_found` statements changed), and computes the links from the summaries of
all units. It writes:

- `changes.json`: `{"added":[...], "changed":[...], "removed":[...]}`, lists of units, each as
  `{"unit":"src/payroll.cbl","programs":["program:PAYROLL"]}`, as they differ from the base;
- `delete.jsonl`: what to delete, one per line:
  - `{"type":"delete","unit":"src/payroll.cbl"}`: every vertex of the unit, and so its edges, for
    each changed or removed unit;
  - `{"type":"delete","id":"<id>","label":"<label>"}`: a links edge or a links vertex (a `Program`
    with `found: false`) that is no longer there or has changed, or a shared vertex that no unit
    uses any more or has changed;
- `upsert.jsonl.gz` (or `upsert.jsonl` with `--compress none`), in [the line format](#the-line-format), vertices first:
  - the vertices and edges of each added or changed unit;
  - the shared vertices and links vertices that are new or changed;
  - the links that are new or changed, and every link to or from a vertex of a changed unit, as
    deleting that unit's vertices deleted them;
- `manifest.json`: the manifest of the base with the upper layer applied, `"layer": "upper"`,
  `"base"` the hash of the base manifest, and `"upsert": {"file": "upsert.jsonl.gz"}`;
- `apply.sql`, only with `--apply-sql`: the ArcadeDB script for the two files, one statement a line,
  its lines made from `upsert.jsonl.gz` on threads and written in order;
- `units/<unit>.cgu.gz` (or `.jsonl` with `--units-plain`): the units written whole, as in the
  base, for the units in `upsert.jsonl.gz`.

A unit whose key is that of the base is not parsed and not written. A statement whose CALL names a
program that was removed gets `not-found`, although its own source did not change, and one whose
callee was added loses it: its unit is then changed, but not parsed again. Its unit file is copied
from the base, and its new `not_found` is put in the manifest. `manifest.json` lists in `analyzed`
the units parsed in this run. Write the output folder outside the project: a folder inside it changes the folder listings
that the keys include (the copybook folders and the project folder).

Applying the upper layer: first `delete.jsonl`, then `upsert.jsonl`. Changed links keep their ids, so
they replace those of the base.

With `--whole-callers`, each unit with a link that changed is also written as changed, whole, so the
tool can replace programs and nothing finer.

The ids of a unit can change when another file is added or removed ([Names of programs](#names-of-programs)). Such a unit is
parsed again and is `changed`, as an edited one is, so the lists of `changes.json` stay right:

- adding `src/b2.cbl` with a second `PROGRAM-ID. B` makes `src/b2.cbl` added and `src/b.cbl` changed:
  its vertices are deleted with the unit and written again as `program:B@src/b.cbl`, and its entry
  in `changes.json` lists those ids; the links to `program:B` are deleted and those to both are
  written, `ambiguous`;
- removing `src/b2.cbl` again makes it removed and `src/b.cbl` changed, back to `program:B`, with
  the key it had before;
- a unit which keeps its `@<unit>` is reused as any other;
- the keys and the program ids of an upper layer are those of a base written anew from the same
  files.

## Control level

`analyze --level control` writes the whole graph except the reaching definitions of data, the
`Definitions` vertices and the `DEFINES_INTO` and `REACHES` edges ([Data flow](#data-flow)):
programs, sections, paragraphs, statements, basic blocks, `FLOWS_TO`, `PERFORMS`, data items,
`USES`, files, tables, columns and calls.

- In format 11, `REACHES` was 82% of the bytes of the full graph: on the repository of 1,000
  programs ([Compression and speed](#compression-and-speed)) the control level is 3,925.2 MB of JSON
  lines and 160.1 MB gzipped (12,496,267 lines), against 21,975.8 MB and 684.5 MB for `full`. A full
  run at the default `-j` takes 108.6 s and 1,795 MB of memory, and the unit files are 224.8 MB
  (against 413.6 MB).
- Format 12 writes each set of writes once ([Format 12](#format-12-shared-sets-of-reaching-definitions)),
  so the full level now costs little more than the control level: eight 10,000-line programs take
  4.1 s and 1.83 GB at the full level, 3.4 s and 1.81 GB at the control level.

The control and summary levels do not compute the reaching definitions at all, rather than building
and dropping them: eight 10,000-line programs take 3.4 s and 1.8 GB instead of 7.6 s and 4.8 GB, with
the same output ([performance.md](performance.md#time-of-the-control-and-summary-levels-2026-12-22)).

The schema still has the `Definitions`, `DEFINES_INTO` and `REACHES` types and their indexes. The
edge ids, the property `id`, are those of the full level. In `graph.ndjson` and `upsert.jsonl` the
APOC id of an edge is its number in the file (`e1`, `e2`, ...), so these numbers differ from those of
the full level; the unit files keep the FNV-1a hash of the edge id ([The line
format](#the-line-format)), the same at both levels. The manifest has `"level": "control"`; a base of
another level is refused, and an upper layer of the control level works as the other levels do.

## Summary level

`analyze --level summary` writes the interface of a project and the skeleton of its programs for a
scan of a large repository, not each statement. On the repository of 1,000 programs
([Compression and speed](#compression-and-speed)) it is 118.5 MB of JSON lines and 6.7 MB gzipped,
against 21,975.8 MB and 684.5 MB for `full`. It writes:

- vertices: `Program`, `Routine`, `Copybook`, `File`, `FileDescription`, `Table`, `Column`,
  `Container`, `Transaction`, `Section`, `Paragraph`, and the `Statement`s of `CALL` and `EXEC CICS`;
- edges: `CONTAINS` between programs, sections and paragraphs (and into those statements), `COPIES`,
  `DEFINES` to file descriptions, `ASSIGNED_TO`, `STARTS`, `CALLS` and `RUNS`;
- no other statements, `BasicBlock`, `DataItem`, `REACHES`, `USES`, `PERFORMS`, `FLOWS_TO`, `READS`,
  `WRITES`, `PASSES`, `HAS_PART`, `REDEFINES`, `OVERLAPS` or `HAS_RECORD`.

The unit files hold the summary lines, and `upsert.jsonl.gz` of an upper layer is of the same level.
The manifest has `"level": "summary"`; a base of another level is refused. The output is the same
with any `-j`.

## Drill down to one program

`analyze --project <dir> --program <name> -o <dir>` writes the graph which the `full` level gives
for one program, for a tool which scanned the repository at the `summary` or `control` level and
now opens one program. `<name>` is its PROGRAM-ID, in any case; a nested program is named
`OUTER/INNER`, or by its own name. The layer is a base layer, as `analyze -o` writes it:

- `units/` has the unit (the source file) of the program only: all its programs, nested and later
  ones included, at the `full` level, with statements, basic blocks, data items and `REACHES`;
- `graph.ndjson.gz` (or `graph.ndjson` with `--compress none`) has the lines of that unit, the
  shared vertices which it uses (copybooks, files, tables, columns, containers, transactions) and
  the links made within it: `CALLS` to a program of the same unit or to a `Routine` of the run-time
  system (with the `Routine` vertex), `PASSES` between its data items, `RUNS`;
- no links to programs of other units: a `CALL` of a program in another unit stays as its statement
  in the graph, and its `CALLS` edge, `PASSES` edges and the other program's vertex are not here
  (they are in the `summary` or `control` graph); no `Program` with `found: false` is made for
  them, and the statements have no `not_found` here;
- `manifest.json` is that of a base layer of the one unit, with `"program": "<NAME>"` (the
  PROGRAM-ID in upper case); `links.jsonl`, `shared.jsonl` and `schema.sql` are those of a base
  layer, for the unit.

Only files which hold `PROGRAM-ID` and the name are analyzed, so a drill makes the graph of one unit; a name which
no unit has, or which more than one unit has, is an error, as is `--program` with `--base` or with
`--level control|summary`. The error for a name in more than one unit names the units; `--program
NAME@<unit>` takes the program of that unit, with the ids of [Names of programs](#names-of-programs).

The ids of a drill are those of the full graph. To decide the `@<unit>` of every program of the unit,
a drill needs the names of the programs of every other program file, and takes them from a cache so
that unchanged files are not parsed again:

- the cache is `<root>/.cobaltite-analyze/names.json`, `<root>` being the project folder: for each program file, the names of
  its programs in no other program, the key of the file ([Units, keys and the
  manifest](#units-keys-and-the-manifest), without the shared names) and what was read for it;
- a file whose key is unchanged is not parsed; a changed or new file is parsed for the names of its
  programs (not for its graph); a file no longer in the project leaves the cache;
- a base run which parses every unit (`analyze -o` at any level, without `--program`) writes the
  names of all of them, so drills after a `summary` or `control` scan parse no other file; an upper
  layer does not write the cache;
- `run --coverage --project` takes its names from the same cache;
- the file is written only when something changed, through a temporary file; the keys leave
  `.cobaltite-analyze` out of the listing of a folder, so the cache changes no key;
- an entry whose key matches is taken as it is, without checking its names: a hand-edited entry
  that is still valid JSON is trusted; an unreadable file or one of another form is rebuilt;
- to reset it, delete the folder `.cobaltite-analyze`; the next run finds every name again;
- it belongs in `.gitignore` (`/.cobaltite-analyze/`), as it depends on the machine (the hash of the
  executable, the current folder);
- on a read-only tree the cache cannot be written: each run warns `<path>: <error>; the names of the
  programs are found again in the next run.` on standard error and parses every other file, with
  the same ids;
- `apps/cobaltite-cli/tests/graph.rs` `drill_names_from_the_cache`: an unchanged project writes
  nothing and uses the kept names, a changed file is parsed again, a file which takes the PROGRAM-ID
  of another gives both `@<unit>` as in the full graph, a removed file leaves the cache.

With the cache a drill parses only the files of the name and those that changed; without it, on
1,000 programs, it takes seven times as long (23.70 s against 3.24 s). Measured on 2026-12-23:

- projects made by `parse_speed write-corpus <dir> 100|1000 3000`, without a `cobaltite.toml`
  (default settings);
- the build machine of [Compression and speed](#compression-and-speed), `-j 32`, load average 8 to
  20; one run of `/usr/bin/time` each (wall time, maximum resident set size);
- "one other file changed": a comment line added at the end of `PGM0001.pco`.

| | `proj100` | 1,000 programs |
|---|---:|---:|
| `analyze -o` (full) | 5.90 s, 3,520 MB | |
| `--program PGM0000`, no cache (every file parsed for its names) | 5.54 s, 3,414 MB | 23.70 s, 3,790 MB |
| `--program PGM0000`, cache current | 2.31 s, 1,436 MB | 3.24 s, 1,549 MB |
| `--program PGM0000`, one other file changed | 3.28 s, 1,528 MB | 4.10 s, 1,636 MB |
| `--program PGM0000` after a full run | 2.33 s, 1,436 MB | |
| Output of the drill, all | 0.51 MB | 0.50 MB |

Before drills read the names of the other files, on `proj100` with the settings of [Compression and
speed](#compression-and-speed):

| | `analyze -o` (full) | `--program PGM0000` |
|---|---:|---:|
| Wall time (load average) | 14.0 s (7) | 1.9 s (7) |
| Peak memory | 1,583 MB | 195 MB |
| `graph.ndjson.gz` | 68.06 MB | 0.67 MB |
| `units/` | 41.30 MB | 0.41 MB |
| `manifest.json` | 2.51 MB | 0.02 MB |
| all output | 112.3 MB | 1.13 MB |

## Importing into ArcadeDB

The base layer, into a new database (manual §7.5.3, "Importing via SQL"). `IMPORT DATABASE` reads
`graph.ndjson.gz` directly (the default; `--compress none` gives plain `graph.ndjson`); ArcadeDB
26.12.1 does not read `.zst` (tried). A gzip of several members, as the default writes, reads as
one stream:

```sql
CREATE DATABASE cobol
IMPORT DATABASE file:///path/to/base/graph.ndjson.gz
```

The server has to allow it: ArcadeDB 26.12.1 reads a `file://` URL only when it was started with
`-Darcadedb.server.restoreImportAllowLocalUrls=true` (in `JAVA_OPTS` of the container); without it
`IMPORT DATABASE` answers HTTP 403, `RestoreImportUrlNotAllowedException`. `tools/arcadedb.sh` sets it,
and mounts `COBALTITE_ARCADEDB_IMPORT` (`/tmp/cobaltite-arcadedb` by default) as `/import`. Through the
HTTP API there are two forms:

- `IMPORT DATABASE file:///import/graph.ndjson.gz` on `/api/v1/command/<db>`, into a database which
  `create database <db>` on `/api/v1/server` made, as above;
- `IMPORT DATABASE <db> file:///import/graph.ndjson.gz` on `/api/v1/server`, which makes the database
  itself (HTTP 409 if it is there).

then the unique indexes, from `schema.sql`. An upsert needs a unique index on the property it matches
(manual §14.4, UPDATE, the UPSERT clause; §14.23.18). One block for each type:

```sql
CREATE PROPERTY Paragraph.id IF NOT EXISTS STRING;
CREATE INDEX IF NOT EXISTS ON Paragraph (id) UNIQUE;
CREATE PROPERTY Paragraph.unit IF NOT EXISTS STRING;
CREATE INDEX IF NOT EXISTS ON Paragraph (unit) NOTUNIQUE;
```

An upper layer, as `apply.sql` writes it with `--apply-sql` (without the option a tool applies
`delete.jsonl` then `upsert.jsonl.gz` itself, in one transaction, its lines as they are):

```sql
BEGIN;
-- delete.jsonl: a unit, one DELETE for each vertex type of a program. SQL DELETE deletes a vertex with
-- its edges (manual 26.11.1, 'every path that deletes a vertex with its edges: vertex.delete(), SQL DELETE
-- and DELETE VERTEX'). Shared types (File, Table, Column, Copybook, Container, Transaction) are not
-- deleted by unit.
DELETE FROM Program WHERE unit = 'src/payroll.cbl';
DELETE FROM Statement WHERE unit = 'src/payroll.cbl';
-- ... Section, Paragraph, BasicBlock, DataItem, Definitions, FileDescription
-- delete.jsonl: one edge.
DELETE FROM CALLS WHERE id = 'statement:BILLING//MAIN#4 CALLS program:PAYROLL';
-- upsert.jsonl: a vertex.
UPDATE Paragraph SET id = 'paragraph:PAYROLL//MAIN', unit = 'src/payroll.cbl', name = 'MAIN', file = 'src/payroll.cbl', line = 12, column = 8
  UPSERT WHERE id = 'paragraph:PAYROLL//MAIN';
-- upsert.jsonl: an edge.
CREATE EDGE PERFORMS
  FROM (SELECT FROM Statement WHERE id = 'statement:PAYROLL//MAIN#3')
  TO (SELECT FROM Paragraph WHERE id = 'paragraph:PAYROLL//CALC')
  SET id = 'statement:PAYROLL//MAIN#3 PERFORMS paragraph:PAYROLL//CALC', unit = 'src/payroll.cbl';
COMMIT;
```

Notes on the script:

- ArcadeDB has no UPSERT for edges (manual §14.4). The edges of a unit are created after the unit was
  deleted, so a plain CREATE EDGE is right.
- A changed link was deleted first by its id, so plain CREATE EDGE is right for links too.
- `CREATE EDGE ... IF NOT EXISTS` is not used: it treats two edges of one label between the same
  vertices as one (manual §14.10, CREATE EDGE), and a branch can have two such edges (`true` and
  `false` to one block).

The same in Cypher, for a client that has it:

```cypher
MATCH (n {unit: 'src/payroll.cbl'}) DETACH DELETE n;
MERGE (p:Paragraph {id: 'paragraph:PAYROLL//MAIN'}) SET p.unit = 'src/payroll.cbl', p.name = 'MAIN';
```

Checked:

- the ArcadeDB manual 26.11.1 (the PDF of docs.arcadedb.com, 2026-12-20): §7.5 Neo4j Importer, §14.4
  UPDATE, §14.5 DELETE, §14.10 CREATE EDGE, §14.23.18;
- ArcadeDB 26.12.1 in a container, the image
  `arcadedata/arcadedb:26.12.1@sha256:6d1f66511614d59c8d696963eefb6be176bc65d23986df2c66d99871c02f4892`
  that `tools/arcadedb.sh` starts: `arcadedb_imports_the_base` and `arcadedb_applies_an_upper_layer`
  of `apps/cobaltite-cli/tests/graph.rs` (`bash tools/arcadedb-test.sh`). They found the key order
  and the file name above, and that the importer reads gzip (`graph.ndjson.gz`, the default, a gzip
  of several members included) but not zstd. The first imports the base, runs `schema.sql` and
  checks the ids of every type, edges between the vertices of their ids, positions, and the chain
  of COPY statements as a list. The second imports the base, changes, renames and removes files,
  writes an upper layer with `--apply-sql`, runs its `apply.sql` (a statement at a time, as the
  HTTP API does) and queries the database: the
  removed unit and File are gone, the new PASSES edge and the changed statement are there. The SQL
  of `schema.sql` and `apply.sql` is valid in ArcadeDB; the HTTP API of the server runs one
  statement at a time, so the test sends each line; the script runner of the console takes
  `BEGIN; ... COMMIT;`.

## For the indexing tool: a complete example

This is the whole round trip on a small project, run against ArcadeDB 26.12.1 (the container of
`tools/arcadedb.sh`): the base layer, its import, an edit, the upper layer, `apply.sql` and a query.

The project `demo` has `cobaltite.toml` (`format = "free"`, sources in `src`), `src/payroll.cbl`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. PAYROLL.
DATA DIVISION.
WORKING-STORAGE SECTION.
01 WS-AMOUNT PIC 9(4).
PROCEDURE DIVISION.
    MOVE 100 TO WS-AMOUNT
    CALL "TAX" USING WS-AMOUNT
    DISPLAY WS-AMOUNT
    STOP RUN.
```

and `src/tax.cbl`:

```cobol
IDENTIFICATION DIVISION.
PROGRAM-ID. TAX.
DATA DIVISION.
LINKAGE SECTION.
01 L-AMOUNT PIC 9(4).
PROCEDURE DIVISION USING L-AMOUNT.
    COMPUTE L-AMOUNT = L-AMOUNT * 8 / 10
    GOBACK.
```

The base layer:

```sh
cobaltite analyze --project demo -o out/base
find out/base -type f | sort
```

```
out/base/graph.ndjson.gz
out/base/links.jsonl
out/base/manifest.json
out/base/schema.sql
out/base/shared.jsonl
out/base/units/src/payroll.cbl.cgu.gz
out/base/units/src/tax.cbl.cgu.gz
```

The graph is imported into a new database, and `schema.sql` runs a statement a line (the HTTP API of
ArcadeDB runs one statement at a time; the console script runner takes `BEGIN; ... COMMIT;`).
`/import` is the folder mounted into the container; here `/tmp/cobaltite-arcadedb/demo.ndjson.gz`.

```sh
cp out/base/graph.ndjson.gz /import/demo.ndjson.gz
arcadedb-sql() {   # database, SQL; -u root:cobaltite-test, as tools/arcadedb.sh sets the password
  curl -s -u root:cobaltite-test -X POST -H 'Content-Type: application/json' \
    --data-binary "$(python3 -c 'import json,sys; print(json.dumps({"language":"sql","command":sys.argv[1]}))' "$2")" \
    "http://localhost:2480/api/v1/command/$1"; echo
}
curl -s -u root:cobaltite-test -X POST -H 'Content-Type: application/json' \
  --data-binary '{"command":"create database demo"}' http://localhost:2480/api/v1/server
arcadedb-sql demo 'IMPORT DATABASE file:///import/demo.ndjson.gz'
while IFS= read -r line; do
  case "$line" in ""|--*|"BEGIN;"|"COMMIT;") continue;; esac
  arcadedb-sql demo "${line%;}" >/dev/null
done < out/base/schema.sql
arcadedb-sql demo "SELECT id, text FROM Statement WHERE id = 'statement:PAYROLL//#2'"
arcadedb-sql demo 'SELECT id FROM PASSES ORDER BY id'
arcadedb-sql demo "SELECT id FROM (SELECT expand(in('REACHES').in('DEFINES_INTO')) FROM Statement WHERE id = 'statement:PAYROLL//#3') ORDER BY id"
```

What the server answers (the parts that matter):

```
{"result":"ok"}
{"user":"root","result":[{"operation":"import database","fromUrl":"file:///import/demo.ndjson.gz","parsedRecords":36,"createdRecords":36,"createdVertices":14,"createdEdges":22,"result":"OK"}],"limit":20000,"returned":1,"truncated":false}
{"user":"root","result":[{"id":"statement:PAYROLL//#2","text":"CALL \"TAX\" USING WS-AMOUNT"}],"limit":20000,"returned":1,"truncated":false}
{"user":"root","result":[{"id":"data:PAYROLL/WS-AMOUNT PASSES data:TAX/L-AMOUNT"},{"id":"data:TAX/L-AMOUNT PASSES data:PAYROLL/WS-AMOUNT"}],"limit":20000,"returned":2,"truncated":false}
{"user":"root","result":[{"id":"statement:PAYROLL//#1"},{"id":"statement:PAYROLL//#2"}],"limit":20000,"returned":2,"truncated":false}
```

The last query takes the two hops of the data flow ([Data flow](#data-flow)): the writes that reach
the DISPLAY are the MOVE and the CALL, which may change `WS-AMOUNT` as it passes it by reference.

Then `payroll.cbl` changes (`MOVE 100` to `MOVE 200`) and the upper layer is written and applied:

```sh
sed -i 's/MOVE 100 TO/MOVE 200 TO/' demo/src/payroll.cbl
cobaltite analyze --project demo --base out/base/manifest.json -o out/upper --jobs 4 --apply-sql
cat out/upper/changes.json
cat out/upper/delete.jsonl
cat out/upper/apply.sql   # with --apply-sql: the script for ArcadeDB; a statement a line through the HTTP API
while IFS= read -r line; do
  case "$line" in ""|--*|"BEGIN;"|"COMMIT;") continue;; esac
  arcadedb-sql demo "${line%;}" >/dev/null
done < out/upper/apply.sql
arcadedb-sql demo "SELECT id, text FROM Statement WHERE id = 'statement:PAYROLL//#1'"
```

The upper layer names one changed unit and deletes only it (the PASSES and CALLS links to `TAX` are
written again with it):

```json
{
  "added": [],
  "changed": [{"programs": ["program:PAYROLL"], "unit": "src/payroll.cbl"}],
  "removed": []
}
```

```
{"type":"delete","unit":"src/payroll.cbl"}
```

After `apply.sql` (34 statements), the query shows the new text:

```
{"user":"root","result":[{"id":"statement:PAYROLL//#1","text":"MOVE 200 TO WS-AMOUNT"}],"limit":20000,"returned":1,"truncated":false}
```

## Compression and speed

Format 2 (`analyze` of ae20cda59) against format 1 (635884b31), measured on 2026-12-21. **The output
is 55% smaller and the peak memory 76% lower; an incremental run is 5.6 to 29 times faster**, as it
parses only the changed units. A full run takes 31% longer by default, for gzip of the units; with
`--units-plain` it is 16% faster than format 1.

Format 3 (711a01ce0) writes the units with gzip at its fast level (`Compression::fast()`), not the
default one. On the same machine and project, 2026-12-21, two runs each:

- a full run takes 20.0 s, against 41.9 s at the default level (20.05 and 20.01 s against 41.9 and
  40.9 s);
- the peak memory is the same (3,083 MB against 3,087 MB);
- `units/` is 169 MB, against 118 MB at the default level.

Format 4 writes the units as binary unit files ([Unit files](#unit-files)), not gzip. On the same
machine and project, 2026-12-21, three runs each on a quiet machine (load average under 10), against
format 3:

- a full run takes 15.6 to 16.3 s, against 19.7 to 19.9 s (−20%);
- the peak memory is 3,430 to 3,470 MB, against 3,050 to 3,120 MB (+12%): the threads which read the
  unit files for `graph.ndjson` each hold the lines of one unit;
- `units/` is 215 MB, against 169 MB with gzip at the fast level and 118 MB at the default level;
  `graph.ndjson` is the same, byte for byte;
- an incremental run (one program changed, two runs) takes 2.4 s with both, with a peak memory of
  242 MB against 210 MB.

Format 5 gzips each binary unit file at the fast level. Of the two fast compressors measured on the
215 MB of unit files of format 4, on one thread, deflate at level 1 (flate2, already a dependency)
gives 41.1 MB in 0.60 s, decompressed in 0.33 s; lz4 (the lz4_flex crate) gives 59.4 MB in 0.65 s,
decompressed in 0.20 s. Gzip was chosen: smaller, with no new dependency, and readable by common
tools. On the same project, 2026-12-21, three runs each with a load average under 8 (other work on
the machine makes the wall time vary; the CPU time does not):

| | Format 3 (gzip JSON lines, fast) | Format 4 (`.cgu`) | Format 5 (`.cgu.gz`) |
|---|---:|---:|---:|
| `units/` | 169 MB | 215 MB | 41 MB |
| Output, all | 2,434 MB | 2,480 MB | 2,307 MB |
| Full run, best of three | 20.3 s | 16.0 s | 17.1 s |
| CPU time (user) of a full run | 130.0–130.4 s | 126.9–129.1 s | 130.4–131.3 s |
| Peak memory | 3,080–3,099 MB | 3,406–3,446 MB | 3,456–3,472 MB |
| Incremental run (one program) | 2.4 s, 208 MB | 2.4 s, 241 MB | 2.4 s, 243 MB |

`graph.ndjson` is the same, byte for byte, with the three formats.

Format 6 no longer rewrites the unit files for `not-found`. Format 5 wrote each unit file, then,
when the links were known, decoded and wrote again on one thread every unit with a not-found
statement: 9.0 s of a full run of proj100 (2,512 not-found statements), longer than the analysis
(5.7 s); the links themselves took 0.03 s. Format 6 puts `not-found` in as the threads read the
unit files. Same project, 2026-12-21, three runs each with a load average under 8:

| | Format 5 | Format 6 |
|---|---:|---:|
| Full run | 16.7–18.6 s | 7.7–7.8 s (−55%) |
| CPU time (user) of a full run | 129.6–131.8 s | 121.4–122.1 s |
| Peak memory | 3,448–3,506 MB | 3,383–3,513 MB |
| Incremental run, one program changed | 2.47 s | 2.34 s |
| Incremental run, one program removed (its callers relinked) | 2.52 s, 1 unit parsed | 1.08 s, none parsed |

`graph.ndjson` and `upsert.jsonl` are the same, byte for byte, with the two formats.

### A repository of 1,000 programs

`parse_speed write-corpus ~/corpus 1000 3000` writes 1,000 Pro*COBOL programs of about 3,000 lines
for Micro Focus, 3,004,090 lines in all, with 104 shared copybooks: 100 record copybooks, of which
`REC00` is copied by 57 programs, and 4 error paragraphs which every program copies. Full run, `-j 32`,
on the same machine as above, shared with other work (load average 5 to 16 during the runs):

| | Full run, `-j 32` |
|---|---:|
| Wall time | 52.1 s |
| CPU time (user, sys) | 1,213 s, 83 s |
| Peak memory | 3,972 MB |
| `units/` (1,000 files) | 411.6 MB |
| `graph.ndjson` (62,049,275 lines) | 22,449.5 MB |
| `manifest.json` | 24.0 MB |
| `links.jsonl` | 29.6 MB |
| `shared.jsonl` | 0.04 MB |

Incremental runs from that full run, `analyze --base base/manifest.json -j 32`, the changed file
edited in place:

| Change | Units parsed | Wall time | Peak memory | Output |
|---|---:|---:|---:|---:|
| One program (a comment line) | 1 | 7.4 s | 1,657 MB | 65.7 MB |
| Copybook `REC00` (57 programs) | 57 | 53.2 s | 4,558 MB | 2,382 MB |
| Copybook `ERR00` (every program), 200 programs | 200 | 62.1 s | 3,644 MB | 8,557 MB |

When a copybook copied by every program changes, every unit changes, and the output is as large as
a full run: on 1,000 programs that is `upsert.jsonl` 22.4 GB and `apply.sql` about 20 GB at the rate
of the 200-program run (3,971 MB for 200; one statement a line, written by one thread). The last row was run on the first 200 programs, where the
output is 4,504 MB of `upsert.jsonl`, 3,971 MB of `apply.sql` and 82.5 MB of units; the machine's
load average was 72 to 79 then, so its wall time includes waiting.

The output is the same with any `-j`: a full run of the 1,000 programs with `--compress gzip` at
`-j 32` and at `-j 128` gives the same SHA-256 of `graph.ndjson.gz`, `manifest.json`, `links.jsonl`,
`shared.jsonl` and of each of the 1,000 unit files; 24 of the programs, with `graph.ndjson`, give the
same at `-j 1` and at `-j 32`. Memory grows with `-j`, as each thread holds the parse of its unit:
3,899 MB at `-j 32` against 13,591 MB at `-j 128`.

### The COBOL of the tests

The tests of the interpreter and of the Java run time hold 120 complete programs in their sources
(95 Micro Focus free, 7 Micro Focus fixed, 18 GnuCOBOL; the others are built with `format!` from
fragments), and Pro*COBOL for Oracle has 35 samples in `apps/cobaltite-cli/tests/oracle`: 155 in all.
A full run and a `--base` run of each folder had no crash and no error: with nothing changed no unit
is parsed, and with one program changed only that unit. The unknown reasons were the ones the docs
give: `not-found` for a call of a program which no unit has or of a data item whose value is such a
name, `assign` for ASSIGN to a data item, `call-target` for CALL of a data item whose value is not
known, and a copybook which was not found (the tests write those when they run). A literal SQL string in EXECUTE IMMEDIATE or PREPARE is now analyzed as
static SQL: its tables and columns have `READS` and `WRITES`.

The programs built with `format!` are analyzed by `tools/analyze-test-sources.sh`: see
[The programs of the tests](ai-loop.md#the-programs-of-the-tests-2026-12-23).

The tables below were measured with format 2.

The project: `~/proj100` on the build machine, 100 programs of about 3000 lines (Micro Focus,
Pro*COBOL with EXEC SQL, 104 shared copybooks), made by `parse_speed write-corpus`. The machine: 128
cores, 246 GB; `-j 32`. Each number is one run of `/usr/bin/time -v` (wall time, maximum resident
set size); sizes are `du -sb` and `stat`, in units of 10^6 bytes.

A full run, `analyze --project proj100 -o base -j 32`:

| | Format 1 | Format 2 (default) | Change | Format 2, `--compress gzip` | Format 2, `--units-plain` |
|---|---:|---:|---:|---:|---:|
| Wall time | 29.2 s | 38.1 s | +31% | 64.9 s | 24.5 s |
| Peak memory | 12,571 MB | 3,076 MB | −76% | 3,084 MB | 3,073 MB |
| Output, all | 5,236 MB | 2,383 MB | −55% | 238 MB | 4,527 MB |
| `units/` | 2,617 MB | 118 MB | −95.5% | 118 MB | 2,262 MB |
| `units/`, per program | 26.2 MB | 1.18 MB | −95.5% | 1.18 MB | 22.6 MB |
| `graph.ndjson` | 2,618 MB | 2,262 MB | −13.6% | 118 MB (`.gz`) | 2,262 MB |
| `manifest.json` | 0.22 MB | 2.36 MB | ×10.8 | 2.36 MB | 2.36 MB |

Incremental runs, `analyze --base base/manifest.json -o upper -j 32`, from the full run of the same
format:

| Change | Units parsed (1 → 2) | Wall time (1 → 2) | Peak memory (1 → 2) | Output (1 → 2) |
|---|---:|---:|---:|---:|
| One program (a comment line) | 100 → 1 | 23.8 s → 2.7 s | 7,357 → 235 MB | 71.2 → 45.3 MB |
| One copybook copied by 5 programs | 100 → 5 | 26.0 s → 4.7 s | 7,376 → 538 MB | 338.4 → 207.1 MB |
| Nothing | 100 → 0 | 23.7 s → 0.8 s | 7,184 → 234 MB | 0.22 → 2.36 MB |

What made the difference:

- Each unit is written to its file, gzip (`units/<unit>.jsonl.gz`), as soon as it is analysed, and
  its lines are dropped; `graph.ndjson` and `upsert.jsonl` are streamed from the unit files. Format 1
  kept the lines of all units in memory until the end, and wrote each file from one string.
- An edge's APOC id is a short key, and empty properties are left out ([The line
  format](#the-line-format)): 13.6% less in `graph.ndjson`.
- `--base` computes the keys from the manifest (`read`) and reuses the summaries (`summary`), so an
  unchanged unit is not parsed. The manifest is 10.8 times larger for that, 2.36 MB for 100 programs.
- `graph.ndjson.gz` is what `IMPORT DATABASE` of ArcadeDB 26.12.1 reads directly (tried); it does not
  read zstd, so gzip is the only compression offered.

The time of a full run by default is that of gzip at its default level for the units; `--compress
gzip` adds the same for the graph. The upper layer's `upsert.jsonl` and `apply.sql` stay plain text,
as the indexing tool reads them line by line.


### Format 8: size by type, gzip by default, summary level

`--stats` prints the lines and bytes of the graph by vertex and edge type. For `proj100` (format 7:
6,183,897 lines, 2,263.4 MB) and the 1,000 programs (format 7: 62,049,275 lines, 22,458.4 MB):

| Type | Kind | proj100 lines | proj100 MB | 1,000 programs lines | 1,000 programs MB |
|---|---|---:|---:|---:|---:|
| `REACHES` | edge | 4,941,077 | 1,859.2 | 49,553,008 | 18,447.7 |
| `FLOWS_TO` | edge | 287,500 | 99.9 | 2,875,000 | 987.0 |
| `USES` | edge | 214,355 | 72.4 | 2,143,843 | 715.3 |
| `CONTAINS` | edge | 154,301 | 53.0 | 1,543,000 | 523.4 |
| `Statement` | vertex | 136,601 | 40.5 | 1,366,000 | 393.9 |
| `HAS_BLOCK` | edge | 119,600 | 39.7 | 1,196,000 | 392.2 |
| `BasicBlock` | vertex | 119,600 | 20.9 | 1,196,000 | 204.6 |
| `WRITES` | edge | 40,600 | 18.4 | 406,000 | 182.6 |
| `READS` | edge | 34,800 | 15.6 | 348,000 | 154.7 |
| `PERFORMS` | edge | 40,500 | 14.6 | 405,000 | 144.3 |
| `DataItem` | vertex | 37,076 | 12.5 | 372,546 | 122.8 |
| `HAS_PART` | edge | 35,573 | 11.6 | 357,558 | 115.0 |
| `Paragraph` | vertex | 17,700 | 3.9 | 177,000 | 37.4 |
| `PASSES` | edge | 576 | 0.2 | 56,000 | 21.0 |
| `CALLS` | edge | 288 | 0.1 | 28,000 | 8.6 |
| `DEFINES`, `COPIES` | edges | 2,506 | 0.8 | 24,976 | 7.5 |
| `Program`, `Table`, `Column`, `Copybook` | vertices | 1,244 | 0.2 | 1,344 | 0.3 |

**`REACHES` is 82% of the bytes in both** (each edge 372 bytes, 49.5 million of them for 1,000
programs). What was tried on `proj100` for smaller output (2,263.4 MB of JSON lines with GNU gzip):

- **Edge APOC id as a number, `e1`, `e2`, ...** (now written): gzip -6 124.2 MB → 73.7 MB (−41%),
  gzip -1 164.5 MB → 102.8 MB. The 16 hex digits of FNV-1a were eight bytes of noise per edge, 5.9
  million edges: the one part gzip could not take away.
- **No `labels` in the two ends of an edge** (`"labels":["Statement"]`): with the number id,
  gzip -1 102.8 → 98.5 MB, gzip -6 73.7 → 76.2 MB (worse); not kept.
- **No `id` property on `REACHES`** (it can be made again from start, label, `item` and end): with
  the labels gone, gzip -6 73.7 → 56.3 MB (−24% more); not done, as the schema, the deletes and the
  queries name every edge by its `id`.
- **Short hashes for the ids of vertices**: they would take more off, but the ids
  (`program:PAYROLL`, `statement:PAYROLL//MAIN#3`, ...) are the interface of the export; not done.
  Numbers are already JSON numbers; a position is written once, on its vertex, not on edges; `file`
  equals `unit` on most vertices but was not dropped.

Format 8 writes gzip by default (`graph.ndjson.gz`, `upsert.jsonl.gz`; `--compress none` for plain),
in members of 8 MB compressed on threads at the default level of compression: ArcadeDB reads them,
and the bytes are the same with any `-j` (tested). `--level summary` and `--apply-sql` are above;
re-running the same repository, 2026-12-21, the machine shared with other work (the load average is
given with the time):

| | `proj100` | 1,000 programs |
|---|---:|---:|
| `graph.ndjson.gz` | 68.1 MB (from 124.2 MB at gzip level 6; 164.5 MB at level 1) | 684.5 MB (from 1,694 MB at level 1) |
| `units/` | 41.3 MB | 413.6 MB |
| `manifest.json` | 2.4 MB | 24.0 MB |
| JSON lines of the graph | 2,209.4 MB | 21,975.8 MB (from 22,458.4 MB) |
| Full run, default `-j` (12 here) | 18.6 s (load 362), 1,639 MB, CPU 163 s | 145.1 s (load 310), 1,824 MB, CPU 1,391 s |
| Full run, `-j 32` | | 71.5 s (load 37), 3,940 MB, CPU 1,382 s |
| `--level summary`: graph, units | 0.64 MB, 0.60 MB | 6.67 MB, 6.00 MB (449,332 lines, 118.5 MB) |
| `--level summary`: run, default `-j` | 13.4 s (load 310), 1,257 MB | 105.6 s (load 245), 1,698 MB |

The load average of the machine was high from other work during these runs; the CPU times are the
machine's. Before format 8 a full run of the 1,000 programs took 52.1 s at `-j 32` and 3,972 MB,
with 22,449.5 MB of plain `graph.ndjson`.

The 200-program slice (the first 200 programs of the 1,000, `-j` left to the default), increments
from its full run:

| Change | Format 7 | Format 8, default | Format 8, `--level summary` |
|---|---:|---:|---:|
| One program (a comment line) | | 2.6 s, 315 MB, output 6.1 MB (`upsert.jsonl.gz` 0.67 MB) | |
| Copybook `ERR00` (all 200 programs) | 62.1 s, 3,644 MB, output 8,557 MB (`upsert.jsonl` 4,504 MB, `apply.sql` 3,971 MB, units 82.5 MB) | 28.3 s, 1,721 MB, output 225.2 MB (`upsert.jsonl.gz` 137.3 MB, units 82.9 MB) | 20.9 s, 1,374 MB, output 7.5 MB (`upsert.jsonl.gz` 1.28 MB) |
| The same with `--apply-sql` | (always) | 31.5 s (load 13), 1,945 MB, `apply.sql` 3,973 MB (12,445,198 statements from the 12,443,795 lines of `upsert.jsonl.gz` and the deletes) | |

Its full run: 31.1 s (load 245), 1,667 MB, `graph.ndjson.gz` 137.4 MB, units 82.9 MB; with
`--level summary`: 20.4 s, 1,292 MB, graph 1.29 MB, units 1.20 MB. The loads were 72 to 245 from
other work.

### Format 12: shared sets of reaching definitions

**Format 12 writes the reaching definitions through shared `Definitions` vertices, and nothing is
lost: at 10,000 lines the graph has a tenth of the lines and `analyze` takes 4.1 s and 1.8 GB instead
of 10.0 s and 5.1 GB; at 30,000 lines 14.0 s and 1.5 GB instead of 42.2 s and 10.2 GB.** In format 11
every write that nothing replaced had an edge to every read of its storage, so the `REACHES` edges
grew with the square of the program: 35% of the lines of the NIST programs NC, 93% at 10,000 lines.

- Same information: on each corpus the `REACHES` triples (write, read, item) of format 11 and those
  that `DEFINES_INTO` joined with `REACHES` gives in format 12 were the same, line for line after
  sorting (the column "triples").
- Measured on 2026-12-22 on the build machine (c7a.32xlarge), release builds of c36d31aaa (format 11)
  and of format 12, `analyze` at the default `-j` with gzip, `/usr/bin/time`, one run (10,000 lines:
  two). The generated programs are those of `parse_speed write-corpus`
  ([performance.md](performance.md#memory-at-real-size-2026-12-22)); NIST NC is the 95 programs NC*
  of the COBOL 85 test suite.

| Corpus | Lines of the graph | `graph.ndjson.gz` | Unit files | `analyze` | Triples | Sets, their `REACHES`, `DEFINES_INTO` |
|---|---:|---:|---:|---:|---:|---:|
| NIST NC, 95 programs | 648,275 → 493,233 | 8.3 → 6.9 MB | 7.7 → 7.4 MB | 2.25 s, 841 MB → 2.08 s, 846 MB | 227,651 | 7,968, 16,372, 48,269 |
| 8 × 3,000 lines | 502,857 → 134,122 | 5.5 → 1.7 MB | 3.3 → 1.9 MB | 1.99 s, 896 MB → 1.61 s, 698 MB | 402,477 | 764, 9,397, 23,581 |
| 8 × 10,000 lines | 4,730,874 → 457,207 | 48.8 → 5.4 MB | 22.4 → 6.1 MB | 10.0–10.2 s, 5.1–5.2 GB → 4.1–4.2 s, 1.8 GB | 4,412,482 | 1,446, 31,851, 105,518 |
| 2 × 30,000 lines | 9,738,084 → 394,945 | 97.4 → 4.4 MB | 39.2 → 4.5 MB | 42.2 s, 10.2 GB → 14.0 s, 1.5 GB | 9,502,695 | 844, 23,917, 134,795 |

- The reads share few sets: 84 sets a program in NIST NC, 96, 181 and 422 in the generated programs
  of 3,000, 10,000 and 30,000 lines. The worst case is still quadratic, where every read sees other
  writes.
- The full level now costs little more than the control level ([Control level](#control-level)).
- What it costs a query: the writes that reach a read are two hops away
  (`in('REACHES').in('DEFINES_INTO')`, [Data flow](#data-flow)).
- Searched and decided (2026-12-22): the other encodings measured were an edge line without `id`,
  a side file of the writes of each read, edges between blocks, between records or between
  statement pairs; the coarser ones took off under 5%, as the square is in the set of writes of
  each read, and the side file cannot be imported by ArcadeDB.

## Tests

Each kind of vertex and edge, and each `case`, has a small program whose output is fixed by a test:
the JSON lines, sorted, compared with a file next to the program. The cases:

- control flow:
  - IF;
  - EVALUATE with WHEN OTHER;
  - PERFORM, with and without THRU, and with TIMES, UNTIL, VARYING and TEST AFTER;
  - inline PERFORM;
  - GO TO, GO TO DEPENDING ON, ALTER;
  - AT END, INVALID KEY, ON SIZE ERROR, ON OVERFLOW, ON EXCEPTION, and their NOT phrases;
  - EXEC SQL WHENEVER, as GO TO and as DO PERFORM;
  - CICS HANDLE CONDITION;
  - STOP RUN, GOBACK, EXIT PROGRAM;
  - declaratives;
- data flow:
  - MOVE, and MOVE CORRESPONDING;
  - INITIALIZE;
  - READ INTO, WRITE FROM;
  - ACCEPT;
  - CALL BY REFERENCE, CONTENT and VALUE;
  - REDEFINES, RENAMES, and a group and its items;
  - REACHES through a branch and through a PERFORM;
  - the sets of format 12: one write reaching two reads (one set), two writes reaching one read (a
    set of two), one statement writing two items read by one statement and a group write reaching
    two of its fields (a set for each item, the same hash), the ids the same in another run and
    after an edit which keeps the statements;
  - nothing lost: in every fixture, `DEFINES_INTO` joined with `REACHES` gives the `REACHES` of
    format 11, kept in `reaches.tsv` next to the program;
  - offsets and lengths: a group, COMP, COMP-3, OCCURS and a REDEFINES of it, PIC N, PIC G, an item
    after OCCURS DEPENDING ON, a record with a missing copybook, and a rule which is only assumed,
    each as `cobaltite layout` gives it;
- between programs:
  - static and dynamic CALL;
  - ENTRY USING;
  - two programs on one file;
  - EXEC SQL SELECT, INSERT, UPDATE and DELETE with host variables;
  - CICS LINK with COMMAREA;
  - IBM MQ: MQOPEN and MQCLOSE with the directions of their pages, MQCLOSE with too few arguments, a name that is no call of the MQI;
  - PUT and GET CONTAINER;
  - RETURN TRANSID;
- unknown: the CALL of a data item, ASSIGN to a data item, EXECUTE IMMEDIATE of a host variable;
- literal SQL in EXECUTE IMMEDIATE and PREPARE: the same tables and columns as a static statement,
  a host variable still `sql-dynamic`;
- `--level control`: the full graph without the reaching definitions, the schema keeps their types,
  an upper layer; in every fixture the unit files of the control level are those of the full level
  without those lines, its `links.jsonl` and `shared.jsonl` are those of the full level, and the
  manifests of the control and summary levels differ from that of the full level only in `level`;
- `--program`: the unit's lines as in the full graph (top edge keys aside), its shared vertices,
  no CALLS or PASSES to other units; a name not in the project and another level refused;
- positions and ids:
  - a statement from a copybook copied by a copybook;
  - nested programs;
  - two programs with one PROGRAM-ID in one file (`~n`), and in two files (`@<unit>`, with nested
    programs, data, CALLS and RUNS `ambiguous`, the manifest, `--jobs 4`, `--program` refused and
    `NAME@<unit>`, and the ids of `run --coverage --project`);
  - adding and removing a second program of an id in an upper layer (the first unit changed, its
    key, its links, and equal to a base written anew);
  - a change in one paragraph which leaves the ids of the others;
  - a character with two codes of Shift_JIS (≒ X'8790' and X'81E0'): `bytes` only for the code which encoding does not give, also from a copybook and with both codes in one literal, and an upper layer after changing only a code;
- the upper layer:
  - a changed source;
  - a changed copybook (every unit that copies it, and no other);
  - a removed file;
  - a changed setting;
  - a callee whose interface changed (the links of its callers; with `--whole-callers`, the callers);
  - an unchanged project (empty lists);
- the summary level: no plain statements, blocks or data items, every edge joins vertices of the
  file, an upper layer of the summary level, a base of the other level refused;
- `apply.sql`: not written by default, the same bytes with any `-j`, from the gzip or the plain
  upsert; default gzip of the graph and the upsert, and the same lines with `--compress none`;
  `--stats`;
- the importer: `graph.ndjson.gz` (a gzip of several members) of a sample project into ArcadeDB,
  and `apply.sql` of an upper layer written with `--apply-sql`, with the container of
  `tools/arcadedb.sh` (`bash tools/arcadedb-test.sh`); without COBALTITE_ARCADEDB the tests are
  ignored, with the reason shown.

## What it is built from

The export reuses the analyses there are; it does not write new ones.

- **Control flow:**
  - from the flow of `cobaltite-semantics` (`flow.rs`): a statement graph with PERFORM, GO TO,
    ALTER, SQL WHENEVER and CICS HANDLE;
  - basic blocks are runs of its steps with one way in and one way out;
  - the `case` of an edge is read from the phrase of the statement it leaves.
  - The IR of `cobaltite-ir` has basic blocks, but it is made only for programs it can compile
    whole, so it is not used.
- **Uses:** from `uses.rs` (`Program::uses`, each with its step), its overlap of storage (REDEFINES,
  level 66, groups) and its MOVE CORRESPONDING pairs. The reaching definitions (`Definitions`,
  `DEFINES_INTO`, `REACHES`) are computed over the flow from those
  uses; it is the one new analysis.
- **Between programs:**
  - calls and arguments from `calls.rs`;
  - files, tables and containers from `dataflow.rs` and `embedded.rs`;
  - columns from the SQL parse, where it gives them.
- **Positions and the COPY chain:**
  - from the core positions and the `copyStatement` nodes of the tree;
  - from the `Expansion` and `CopyEntry` of the API for the chain.
- **Keys:** from the export index cache.
