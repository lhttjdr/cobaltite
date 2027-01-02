# Graph export: control flow and data flow as JSON lines (format 30)

The JSON lines that `cobaltite analyze` writes: control flow and data flow of each program, for a graph database.

Related: [ai-loop](../ai-loop.md) · [json](../../using/json.md) · [performance](../../execution/performance.md) · [all docs](../../README.md)

Status: format 30. A base layer of an older format is refused, with exit status 3: write a new one with `analyze -o`. Size and speed:
[Compression and speed](speed.md#compression-and-speed). Each part is fixed by a test which pins its output (see
[Tests](speed.md#tests)).

`cobaltite analyze` writes, for each program of a project, its statement-level control-flow graph
and its data flow, and, across programs, the calls, files, tables and CICS data that join them. The
output is a graph of typed vertices and typed edges, one JSON object per line, for a graph database.
It is built for ArcadeDB, and its base layer is in the format that ArcadeDB's Neo4j importer reads.

- [The command](#the-command)
- [The output folder](#the-output-folder)
- [Layers](#layers)
- [The line format](#the-line-format)
- [Ids](#ids)
- [Positions](#positions)
- [Vertices](#vertices)
- [Edges](#edges)
- [Control flow](#control-flow)
- [Data flow](#data-flow)
- [Between programs](#between-programs)
- [Storage rules not known](#storage-rules-not-known)
- [Data of other classes](#data-of-other-classes)
- [Unknown](#unknown)
- [A graph written by an older version](#a-graph-written-by-an-older-version)
- [Units, keys and the manifest](units.md#units-keys-and-the-manifest)
- [The upper layer](units.md#the-upper-layer)
- [Control level](units.md#control-level)
- [Summary level](units.md#summary-level)
- [Drill down to one program](units.md#drill-down-to-one-program)
- [Importing into ArcadeDB](arcadedb.md#importing-into-arcadedb)
- [Compression and speed](speed.md#compression-and-speed)
- [Tests](speed.md#tests)
- [What it is built from](speed.md#what-it-is-built-from)

## The command

```
cobaltite analyze --project <dir> -o <base> [--level full|summary] [--compress gzip|none]
cobaltite analyze --project <dir> --base <base>/manifest.json -o <upper> [--whole-callers] [--apply-sql]
```

- `--project <dir>`: the project and its settings, `cobaltite.toml`, as for `export` and `find`:
  sources, dialect, format, encoding, copybook paths, SQL precompiler, CICS. The current folder by default.
  Sources and options such as `--dialect` on the command line are refused, as they would have no effect: write them in
  `cobaltite.toml`.
- `-o <dir>`: the output folder: one which is absent, empty or an earlier output of `analyze`. An earlier
  output is written anew. Any other folder is refused ([The output folder](#the-output-folder)).
- `--base <manifest>`: write the upper layer: what differs from that base. Without it, the base layer
  is written: the whole project. The manifest of an upper layer is refused, as its folder has only what
  differs from its base.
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
and `REACHES` edges ([Control level](units.md#control-level)).
`summary` writes only the
  programs, routines, copybooks, files, file descriptions, tables, columns, containers,
  transactions, sections, paragraphs and CALL and EXEC CICS statements, with CONTAINS between the
  programs and their sections and paragraphs, COPIES, ASSIGNED_TO, DEFINES to file descriptions,
  STARTS, CALLS and RUNS: no other statements, basic blocks, data items, `Definitions`,
  DEFINES_INTO, REACHES, USES or PASSES
  ([Summary level](units.md#summary-level)). The manifest records the level, and a base is used only at its
  own level.
- `--apply-sql` (with `--base`): also write `apply.sql`, the ArcadeDB script for `delete.jsonl` and
  `upsert.jsonl`. It is not written without the option.
- `--program <name>`: write a base layer of one program only, the unit of its source file at the
  full level ([Drill down to one program](units.md#drill-down-to-one-program)).
- `--stats`: print the lines and bytes of the graph by vertex and edge type, largest first.
- `--units-plain`: write the unit files as plain `.jsonl`, not as binary `.cgu.gz` (debugging).

The exit status is 0 when the output was written, even if some programs could not be analysed. Those
are listed in the manifest with their reasons; see [Unknown](#unknown).

### The output folder

`analyze` removes only files which it wrote itself. It looks at the folder before it changes anything, and a
refusal ends with status 3, a message which says what is there, and every file as it was. No option forces it.

| `-o` names | What happens |
| --- | --- |
| a folder which is absent or empty | it is written |
| an earlier output, of a base or an upper layer, whole or not finished | the files which `analyze` wrote are removed, and it is written anew |
| an earlier output with files of yours beside it, such as `notes.txt` | they stay |
| an earlier output with a file of yours in `units/`, or under a name which `analyze` uses, such as `schema.sql` | refused |
| a folder with anything else in it | refused |
| the folder of the project, of the base or the working folder, or one which holds them | refused, also by a link or with `..` |
| a folder in the project, such as `out/` | as any other folder; it is not read as source |
| a file | refused |

- While it writes, `analyze` keeps `analyze.unfinished` in the folder, and it removes the old `manifest.json`
  first. A folder with `analyze.unfinished` or without `manifest.json` is no whole layer: the run was stopped or
  ended with an error. Run it again with the same `-o`. Put no file into its `units/`: one with the name of a
  unit file, such as `units/src/payroll.cbl.cgu.gz`, counts as written by that run and is removed.
  So does one with the name of an output file which the run was writing or removing when it was stopped, such as `links.jsonl`.
- Of two runs into one folder at the same time, the second is refused.
- To use a folder which was refused, empty it yourself or give another one:

```
cobaltite analyze --project demo -o out/base
```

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
  FNV-1a of the edge id instead, [Unit files](units.md#unit-files).) The importer's record ids (RIDs) are
  its own and are not used.
- A property whose value is empty (an empty list, an empty string, or false; `found` and `analysed`
  keep false) is left out.
- Properties are flat: strings, numbers, booleans and lists of strings. APOC exports hold no maps, so
  a position is written as separate properties ([Positions](#positions)).
- A property whose value is empty is left out: an empty list, an empty string, `null`, and `false`
  except for `found` and `analysed` (so a position in text which no statement copied in has no `copy`).
- In a file, all vertices come before all edges, as in an APOC export.
- Every vertex and edge of a program has the property `unit`, the unit it belongs to
  ([Units](units.md#units-keys-and-the-manifest)). Vertices shared by programs (files, tables, columns,
  copybooks, containers) have `"unit":"shared"`.

## Ids

An id is `<kind>:<name>`. The kind keeps the ids of different types apart, as `program:A/B` (a
nested program) from `section:A/B`. Names are written in upper case, as COBOL compares them.

| Kind | Name | Example |
|---|---|---|
| `program` | the PROGRAM-ID; a nested program is `OUTER/INNER`; classes, methods and repeated names in [Names of programs](#names-of-programs) | `program:PAYROLL`, `program:SHOWS/OBJECT/show(V:S9(9):BINARY)` |
| `missing` | the name in a `CALL` for which there is no program, where a program of the project has the id `program:` with this name, but no `CALL` finds it: one with `AS` (after `PROGRAM-ID. S2 AS "EXTY".` only `CALL "EXTY"` finds `program:S2`), a call prototype, or one without a `PROCEDURE DIVISION`. A `Program` with `found: false`; where no program has that id, it is `program:` with the name | `missing:S2` |
| `section` | `PROG/SECTION` | `section:PAYROLL/MAIN-SECTION` |
| `paragraph` | `PROG/SECTION/PARA`; a paragraph in no section has an empty section, `PROG//PARA`; a second paragraph of one name in the same section is `PARA~2`, as is a second section of one name | `paragraph:PAYROLL//MAIN` |
| `statement` | `<paragraph name>#<n>`, the n-th statement of the paragraph, from 1, nested statements counted in the order of the text | `statement:PAYROLL//MAIN#3` |
| `block` | the id of its first statement, after `block:`; the entry of a paragraph with no statement is `#0` | `block:PAYROLL//MAIN#3` |
| `data` | `PROG/` and the qualified name, outermost first, with `.`; a FILLER is `FILLER~n`, the n-th of its group, from 1 | `data:PAYROLL/EMP-REC.EMP-NAME` |
| `fd` | `PROG/` and the file name of the SELECT | `fd:PAYROLL/EMP-FILE` |
| `file` | the external name of ASSIGN: a literal as written in the program, a word as [Between programs](#between-programs) tells | `file:EMPFILE` |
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
as follows. Coverage of `run` uses the same names ([coverage.md](../../execution/coverage.md#the-file)).

- The factory, the object and the class object (`CLASS-OBJECT` of Micro Focus, 17.4 of lrooxt in
  Object COBOL 4.1) of a class are `FACTORY`, `OBJECT` and `CLASS-OBJECT`; the `PROCEDURE DIVISION` of a class which uses
  `SELF` or data of the class object, or whose class has a `LOCAL-STORAGE SECTION` and no `CLASS-OBJECT` paragraph, is `INITIALIZATION` in that (`ACCOUNT/CLASS-OBJECT/INITIALIZATION`, 11.4.2 of opclap in Server Express 2.0); an indexer of Micro Focus
  is `INDEXER` with its parameters (below). A program which nothing names is named by its kind (`PROGRAM`, `METHOD`, `PROPERTY`,
  `ITERATOR`), so no id ends with `/`.
- A method is its name and its signature: the types of its parameters, those of USING and those in
  parentheses after its name, each `[V:|O:|PARAMS:]<picture>[:<usage>][[n]]` (BY VALUE, BY OUTPUT, PARAMS, also without AS;
  a group is `G<bytes>`, or `G?` where its size is not known: [Storage rules not known](#storage-rules-not-known), or a missing copybook), as
  `show(V:S9(9):BINARY,V:X)`. `COMP`, `COMP-4` and `BINARY` are `BINARY` there, and `COMP-5` is `COMP-5`; a parameter with a number of bytes has it behind the usage, `show(V:S9(9):BINARY(4))`. RETURNING is no part of it, as in the signature of Enterprise COBOL
  (6.4 Language Reference, "Method signature", p. 111, and "Method overloading", p. 112). So adding,
  removing or moving an overload changes no other id.
  - A parameter with `AS` has the type written there in place of the picture, in upper case, with
    `[n]` or `[ANY]` for each dimension of its OCCURS: `show(V:STRING,O:BINARY-LONG UNSIGNED,PARAMS:STRING[ANY])`.
    The type is as written: `AS TYPE X` and `AS X` have different ids, as `X` alone can be a class-name of the
    REPOSITORY which stands for another type, and so have `BINARY-LONG` and `BINARY-LONG SIGNED`.
  - Without a phrase, a parameter in parentheses is BY VALUE. One of USING is BY REFERENCE, which has no letter,
    but BY VALUE in an `EXTENSION` method (Method Signature of Visual COBOL 12.0). `METHODDEFAULT"value"`, which
    changes this, is refused.
  - A phrase of USING holds until the next phrase. In parentheses it is for its own parameter alone:
    `(REFERENCE A AS STRING B AS STRING)` is `show(STRING,V:STRING)`. The same page can be read both ways
    ([evidence](../../evidence/README.md#micro-focus-a-passing-phrase-in-the-parentheses-of-a-method-header)); this
    decides only the id.
  - With `FOR`, the interface comes at the end: `CHECKALARM(BINARY-LONG) FOR TYPE IALARM1`, also for an indexer
    (`INDEXER(V:BINARY-LONG) FOR TYPE INTERFACE1`) and a property. A class can implement one name and signature for two
    interfaces (Methods, Indexers and Properties of Visual COBOL 12.0).
  - An indexer and an iterator of Micro Focus have their parameters in the id as well, `INDEXER(V:BINARY-LONG)`; one
    without parameters has its name alone, `EVENS`. The parameters are BY VALUE without a phrase too, as neither can
    have reference parameters (COBCH1666).
  - An operator of Micro Focus (`OPERATOR-ID`, HRLHLHPDFX11) is `OPERATOR`, its symbol and its signature,
    `OPERATOR +(V:TYPE C,V:TYPE C)`; `/` is `%2F`. `IMPLICIT` and `EXPLICIT` have the type they return at the end,
    `OPERATOR IMPLICIT(V:TYPE C) RETURNING STRING`, as two conversions can differ only in it. Test:
    `operators_have_their_symbol_and_signature_in_their_ids_hrlhlhpdfx11`.
  - The type parameters of a generic method (`USING T`) are not in the id, as no page tells of two methods which
    differ only in them. If there are two, the second is `~2`.
  - Tests: `overloads_have_the_type_after_as_in_both_headers_guid_c37c8ac1`,
    `using_without_a_phrase_is_by_value_in_an_extension_method_7q_yz3dnyr3rtzvkoxvlja`,
    `members_for_two_interfaces_have_the_interface_in_their_ids_l_sgazftlui2b4yrxcgbda`,
    `indexers_and_iterators_have_their_parameters_in_their_ids_hpb6irkjfz4s1uqblygnuq` and
    `type_parameters_are_not_in_the_id_oyk5_qkmqopv4yhtvyxjdw`.
- A method name written as a literal keeps its case. Enterprise COBOL processes it "in a
  case-sensitive manner" (p. 111); Micro Focus folds invoked names to lower case only with
  OOCTRL(+F), for Java (HRLHLHOOXT01).
- `%`, `/`, `~`, `,` and `@` in a name are written `%25`, `%2F`, `%7E`, `%2C` and `%40`, so that
  the `@` of `@<unit>` is never part of a name: a literal `PROGRAM-ID. "P@X.CBL".` is `P%40X.CBL`,
  not `P` of the unit `X.CBL`.
- In one source file, a second program with the same name in the same program, or at the top, is
  `NAME~n`, the n-th of that name, from 2. This happens only with two top-level programs with one
  PROGRAM-ID, or two methods with one signature, which Enterprise COBOL does not accept (p. 112),
  or with generic methods as above.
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
- A CALL of the name, where no contained program of that name is nearer, and a CICS transaction which names it, go to each of them, `ambiguous`
  ([Between programs](#between-programs)); a CALL of Micro Focus only to the one in the file of that name, if there is one.
- Adding a second program of an id changes the unit of the first: its ids get `@<unit>`
  ([The upper layer](units.md#the-upper-layer)). Removing it changes the remaining one back.
- `analyze --program NAME` of such a name is refused, naming the units; `--program NAME@<unit>`
  takes one ([Drill down](units.md#drill-down-to-one-program)).
- `run --coverage --project <dir>` writes the same ids ([coverage.md](../../execution/coverage.md#the-file)).

## Positions

The vertices that come from source text have these properties:

| Property | Meaning |
|---|---|
| `file` | the file of the text, relative to the project root, with `/`; for text from a copybook, the copybook |
| `line`, `column` | the first character; both counted from 1; the column is the character in the physical line (in fixed format, column 8 is 8), counted in characters, not bytes |
| `end_line`, `end_column` | the last character, included; left out where there is none |
| `copy` | the chain of statements which copied the text in (`COPY`, `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE`), outermost first, each as `file:line:column` of the statement; `[]` for text which is not from a copybook |

The same notation is used by the JSON of `check`, `run` and `test` and by the coverage output,
written there as an object (`{"file":..., "line":..., ..., "copy":[{"file":...,"line":...,"column":...}]}`).
Only here are the properties flat.

## Vertices

| Type | What | Properties besides `id`, `unit` and the position |
|---|---|---|
| `Program` | a program, a nested one included | `name`, `source` (its file), `dialect`, `entries` (the ENTRY names), `using` (the ids of the formal parameters, in order), `analysed` (false if the analysis failed), `cut` (the source could not be read to the end of the program: [Incomplete units](units.md#incomplete-units)), `storage_unknown` (why no data item has an offset or a length: [Storage rules not known](#storage-rules-not-known)), `hands_on_return_code` (it can give its caller a value of RETURN-CODE which no statement of the graph reads: [Data flow](#data-flow)), `refused_options` (why options for it are refused: [Unknown](#unknown)) |
| `Section` | a section of the procedure division | `name`, `declarative` |
| `Paragraph` | a paragraph | `name` |
| `Statement` | a statement | `verb` (`MOVE`, `EXEC SQL`, `EXEC CICS`, ...), `text` (the source as written, at most 200 characters, from the tokens in order: each run of spaces, line ends and comments between them is one space, tokens with nothing between them stay together, as in `G-1` or `A-1B (3:2)`, a continued word or literal is one piece, and the text of COPY REPLACING or REPLACE stands where it replaces, as `PAYROLL-WEEK` for `(TAG)-WEEK`), `ends` for STOP RUN, GOBACK and EXIT PROGRAM (`stop-run`, `goback`, `exit-program`), `mqi` for a CALL of IBM MQ (`MQOPEN`, ...; [IBM MQ](#ibm-mq)), `sets_return_code` (true) for a CALL which can set RETURN-CODE of its program ([Data flow](#data-flow)), `bytes` where a character of `text` has a code of the encoding which the text does not tell ([Characters with two codes](#characters-with-two-codes)) |
| `BasicBlock` | statements run one after the other | `statements` (their ids, in order) |
| `DataItem` | a data description entry | `name`, `level`, `section` (`file`, `working-storage`, `local-storage`, `linkage`, ...), `picture`, `usage` (`display`, `binary`, `packed`, `national`, ..., `index-name`), `occurs` (the most), `occurs_depending`, `index_of` (the id of the table of an index-name), `redefines` (an id), `offset`, `length`, `offset_varies`, `unbounded` ([Data flow](#data-flow); none of the three where the storage rules are not known); for a special register only `name` and `special_register` ([Data flow](#data-flow)) |
| `Definitions` | a set of the writes of a data item that reach a read of it ([Data flow](#data-flow)) | `item` (the id of the data item); no position |
| `FileDescription` | a file of a program, SELECT and FD | `name`, `organization` (`sequential` if none), `access` (`sequential` if none), `assign` (as written), `sort` |
| `File` | an external file, shared by programs | `name` |
| `Table` | an SQL table or view | `name`, `schema` |
| `Column` | a column of a table | `name` |
| `Copybook` | a book which a `COPY`, `EXEC SQL INCLUDE`, `-INC` or `++INCLUDE` names, done or not | `path` (relative to the project; `<builtin>/...` for one which comes with cobaltite), `found`, `builtin`; for one which was not found, `name` in capitals and `library`. A missing name is one vertex, `copybook:?<NAME>`, by whichever statement it is named. The reason why a statement was not done is in `warnings` of the unit in the manifest ([Units](units.md#units-keys-and-the-manifest)) |
| `Routine` | a routine of the run-time system which a CALL names: of the Micro Focus Unit Testing Framework, of DL/I, of Pro*COBOL; a call of IBM MQ; a routine of the compiler's library | `name`, `kind` (`unit-test`, `dli`, `oracle`, `mq`; `mf-library`, `gc-library`, `ibm-library`, `rm-library`, `acu-library`), `page` for `mq` (the page of the IBM MQ reference) and for a library, there with `book` and `executed` (`true` for those which Cobaltite executes, as `CBL_TOUPPER`, and for `X"AF"`, of which some functions are) |
| `Container` | a CICS container | `channel`, `name` |
| `Transaction` | a CICS transaction | `name` |

### Characters with two codes

A `Statement` whose `text` has a character with another code in the source than the one which encoding the text gives has `bytes`: the text in the encodings of its files, as hex (two upper-case digits a byte), with the code of the source. Without such a character there is no `bytes`, so the lines of other programs are what they were.

- In Shift_JIS ≒ is X'8790' (NEC row 13) and X'81E0' (JIS X 0208), 纊 X'ED40' (NEC-selected IBM extension) and X'FA5C' (IBM extension); decoding makes one character of each pair. For Micro Focus the two codes are two characters (HRLHLHDBCS0ZU902; [input.md](../../using/input/README.md#the-encoding-of-the-source)).
- The code which encoding gives is that of the WHATWG Encoding Standard: X'81E0' for ≒, X'FA5C' for 纊. `MOVE '≒' TO A` of X'81E0' has no `bytes`; of X'8790' it has `bytes` `4D4F5645202787902720544F2041`.
- `bytes` covers the same characters as `text` (at most 200), the gaps one space (X'20'). One literal may have both codes; a statement from a copybook has the codes of the copybook.
- No `bytes` either where the code of such a character is not known: a character of a file in another encoding than the rest of its token, or one whose own bytes the reader did not see. Ids and names stay text.
- The key of a unit hashes the bytes of its files ([Units, keys and the manifest](units.md#units-keys-and-the-manifest)), so changing only a code changes the unit; the units not changed keep their keys and lines.

### Passwords

The `text` of an `EXEC SQL CONNECT` has `***` for the password, in every form of the grammar, and such a statement has no `bytes`. So has the `text` of a statement which has the `CONNECT` in it, as an `IF`, an `EVALUATE` or an inline `PERFORM`. What of a `CONNECT` the grammar does not know is `***` too. Tests `passwords_of_connect_are_not_in_the_graph_bcj1764777205979`, `passwords_of_nested_connects_are_not_in_the_graph_bcj1764777205979`.

- The other statements of Oracle with a password have `***` for it too, also in a literal of `EXECUTE IMMEDIATE`, `PREPARE` or a block: `IDENTIFIED BY`, `REPLACE` of `ALTER USER`, and the passwords and secrets of `ADMINISTER KEY MANAGEMENT` and of pluggable databases. Test `passwords_of_statements_of_oracle_are_not_in_the_graph`.
- So have those of SQL Server and Db2, as `CREATE LOGIN`, `SET ENCRYPTION PASSWORD` and `sp_setapprole` ([which](../../using/input/sql.md#passwords-in-statements)). Test `passwords_of_statements_of_sql_server_and_db2_are_not_in_the_graph`. A graph of format 25 which an older version of Cobaltite wrote can hold them: if your programs have such a statement, write a new base layer with `analyze -o`, delete the old graph files, and load the database anew.
- Graphs of format 16 and before can hold the passwords of `CONNECT`, those of format 23 and before the others. Write a new base layer with `analyze -o`: a base of an older format is refused. Delete the old graph files, and load the database anew.
- Only `EXEC SQL` is masked. A password which the program moves to an item is in the `text` of that `MOVE`.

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
| `USES` | Statement | DataItem | `access` (`read`, `write`, `update`, `length`, `any`), `implicit`, `mq_parameters`, `mq_version` ([IBM MQ](#ibm-mq)) | the program |
| `DEFINES_INTO` | Statement (a write) | Definitions | | the program |
| `REACHES` | Definitions | Statement (a read) | | the program |
| `READS`, `WRITES` | Statement | FileDescription, Table, Column, Container | `host` (the ids of the host variables), `into`, `from` | the program |
| `ASSIGNED_TO` | FileDescription | File | | the program |
| `COPIES` | Program | Copybook | one for each statement: `form` (`COPY`, `INCLUDE`, `-INC` or `++INCLUDE`), and its position (`file`, `line`, `column`, `end_line`, `end_column`, `copy` for one in a copybook). `outside: true` where the statement stands in no program: the edge is then from the next program of the source, behind the last one from that | the program |
| `CALLS` | Statement | Program, Routine | `static` (true for a literal target), `via` (`call`, `link`, `xctl`, `start`) | links |
| `PASSES` | DataItem | DataItem | `order`, `passing` (`reference`, `content`, `value`, `commarea`, `returning`), `statement` (the id of the CALL) | links |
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
| `cics:<condition>` | EXEC CICS, to a label of HANDLE CONDITION, AID or ABEND |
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
  also goes out with `loop-exit` when the test comes first. Where the last procedure itself ends with a
  PERFORM, the blocks at the end of the inner one have a `return` to what follows the outer one.
  - The same holds at the end of a performed procedure for whatever else executes one: SORT and MERGE
    (INPUT and OUTPUT PROCEDURE), XML PARSE, EXEC SQL with WHENEVER ... DO PERFORM, and an I/O statement
    with a USE procedure.
  - A GO TO out of an inner range to the end of an outer one counts as the return of the outer one, in
    every dialect. With PERFORM-TYPE"MF" only the innermost range returns (HRCDRHCDIR53), so there the
    graph may have a `return`, and writes that reach a read through it, which no run takes.
- An inline PERFORM with a loop goes into its statements with `loop` and out with `loop-exit`; its
  last statement goes back to it with `next`.
- The end of a procedure also goes on to the next procedure (`next`), as when it is not performed.
- EXEC SQL keeps the case of its WHENEVER also when it performs (DO PERFORM).
- EXEC CICS goes to a label of HANDLE CONDITION, AID or ABEND from each command at which that may be active and which
  can fail so, `cics:<condition>` as written (`cics:NOTFND`; `cics:PF3`; `cics:ABEND` for HANDLE ABEND LABEL), not
  from the HANDLE (CICS TS 5.3 Application Programming Reference SC34-7402-00, pp. 314 to 320, 418, 424):
  - a later HANDLE or IGNORE CONDITION of the same condition, PUSH HANDLE and POP HANDLE are followed along the control flow;
  - with RESP or NOHANDLE a command goes to no label of HANDLE CONDITION or AID;
  - a command goes to the label only for a condition which its section of the reference lists, and to that of ERROR for one which
    nothing names and which ends the task by default. A command which the reference does not have, such as INQUIRE FILE, can have any;
  - of the older conditions, DSIDERR is FILENOTFOUND, also in the case (`cics:FILENOTFOUND`), and INVTSREQ is one of RETRIEVE
    (CICS/MVS 2.1.2 Application Programmer's Reference SC33-0512-1, pp. 98, 283). One which no command has: [Unknown](#unknown);
  - HANDLE AID: from RECEIVE and RECEIVE MAP;
  - HANDLE ABEND: from ABEND without CANCEL, and from each command that has conditions, with RESP too, since the program which LINK
    starts may abend. A program check at another statement goes to the label too: these ways have no edges, and the HANDLE ABEND
    has `unknown: ["abend"]`.
- XML PARSE performs its processing procedure for each event: the end of the procedure goes back to the XML PARSE with `loop`,
  and to what follows it with `return` (Enterprise COBOL 6.4 Language Reference SC27-8713-03, pp. 491, 493).
- `declarative`: from an OPEN, CLOSE, READ, WRITE, REWRITE, DELETE, START or UNLOCK to a USE AFTER
  ERROR section of the program, when the section names one of the files of the statement, or names
  a mode (INPUT, OUTPUT, I-O, EXTEND) that an OPEN of the program opens one of them in. The end of
  the section goes back to what follows the statement, `return`. USE itself is
  never executed (HRLHLHPDFC0C) and sets no FILE STATUS. Declaratives of an outer program
  (GLOBAL), USE FOR DEBUGGING and USE BEFORE REPORTING have no edges yet.
- SORT (HRLHLHPDFC04) and MERGE (HRLHLHPDFA01) open, read, write and close their files themselves, and execute the USE
  procedures for them there. They open USING files as INPUT and GIVING files as OUTPUT; how an OPEN of the program opens
  them does not count.
  - USING: `declarative` from the SORT or MERGE, and `perform` from the end of the section to the output procedure if there
    is one. MERGE reads the files while its output procedure asks for records, and closes them after it: `declarative` also
    from each RETURN of its file and from the end of the output procedure.
  - GIVING: `declarative` from the end of the input procedure, or from the statement if there is none.
  - The end of the section also goes to its start, and from USING to a section for GIVING, `declarative`: more than one of
    these operations can fail.

## Data flow

- `USES` joins each statement to each data item it reads or writes, as the analysis of uses finds
  them (`Program::uses`):
  - the items written are those of MOVE (CORRESPONDING too, one edge for each item), COMPUTE and the
    other arithmetic statements, INITIALIZE (the item it names; with REPLACING, the items in it of the categories named, HRLHLHPDF90B), READ INTO, RETURN INTO, ACCEPT, the
    receiving items of STRING and UNSTRING, SET, and the arguments of CALL and INVOKE BY REFERENCE (`update`:
    the called program or method may read and write them), except where a call of IBM MQ gives the direction
    of the parameter ([IBM MQ](#ibm-mq));
  - the item of `INVOKE A AS C "m"` of Micro Focus is `update`: the method has it as its data and may read and write it, as "setValue" does (clintr0k).
    Which method it is does not count. An object reference there is `read`;
  - the item after RETURNING or GIVING of a CALL or INVOKE is `write`; of Micro Focus it is `update`, as the item in the
    header of the called program or method has its storage (HRLHLHDPF602), or is the first parameter with the call
    convention 1024 (HHMXCHMIXL19): the program can read it, or leave it as it was. For a CALL of RM/COBOL it is `update`
    too: it is as an argument of USING (Language Reference 12, p. 283);
  - the host variables of EXEC SQL are `read` or `write` as their place in the statement says. In a block of
    PL/SQL and in CALL of a stored procedure:
    - the target of INTO and of `:=`, the result of a function and a bind `OUT` are `write`; a bind of USING without a
      word is `IN`, `read`;
    - an argument which is a host variable alone, with its indicator, is `update`, as only the procedure knows its
      direction; so are a bind `IN OUT` and a cursor variable;
    - an argument which is an expression, as in `P(:A + 1)`, and the index of a host table are `read`;
    - the host variables of `EXECUTE ... USING` are `update` if the prepared text can give them a value (Pro*COBOL Programmer's
      Guide 10.2, 9-22): a block of PL/SQL, a CALL, RETURNING, or a text which is not a literal in the file. Else they are `read`,
      and always for Db2. For OpenESQL only a call with `OUT`, `OUTPUT`, `INOUT` or `? =` gives a value (cdz1742952471651 of Visual
      COBOL 12.0), or a text which is not a literal in the file. What `CLOSE` of the cursor of such a call gives to the host
      variables of `OPEN ... USING` is not shown;
    - for OpenESQL a parameter of CALL goes the way its word says and is an input without one, one of EXECSP is an
      output only with OUT or OUTPUT (Visual COBOL 11.0, HRDBRHESQL04, HRDBRHESQL0F);
    - none of these ends an earlier write: the statement may fail, or not get to the assignment;
  - an index-name of INDEXED BY is a `DataItem` of its own, with `usage: index-name`, `index_of` (the id of its table) and no `level`,
    `offset` or `length`, as it is no part of the record (HRLHLHPDF40F). SET, PERFORM VARYING and subscripts use it as an item. SEARCH
    reads and writes the index of the table, or that of VARYING if it is one of the same table, with `implicit`; SEARCH ALL
    does not read the value from before (HRLHLHPDFC01). What a SET gives an index of each call does not reach the next CALL.
  - a group with a table in it reads the item of its DEPENDING ON, with `implicit`: it says how long the group is (HRLHLHPDF40F).
    Not where the group gets a value and the item is in it, nor for one element of the table;
  - WRITE FROM and REWRITE FROM read the FROM item and write the record;
  - READ and RETURN write every 01 record of the file, which share their storage (HRLHLHPDFB02);
  - with FDCLEAR of Micro Focus, which DIALECT"ENTCOBOL" sets too, a WRITE also writes every 01 record of the file after it
    has read the record, so nothing moved there before reaches a later read (HRCDRHCDIR35); not with SAME RECORD AREA. With SAME
    AREA alone, of which the page does not speak, the WRITE only may clear: both values reach the read.
    So they do where the program goes on after a WRITE that failed, which leaves the area as it is (HRLHLHPDFC0E): it has INVALID KEY,
    the file has FILE STATUS, or there is a USE procedure for errors;
  - the pointer of a Micro Focus dereference (`P1::X`, `X AT P1`, `DATA AT P1`) is `read`, also where the storage at its address is
    written (la9sNSuv1cVrJ577_SFSKA);
  - `length`: only the length of the item matters, as in `LENGTH OF X` and `FUNCTION LENGTH(X)` (HRLHLHPDF70O); an item with DYNAMIC
    LENGTH is `read` there; `any`: its address is used, or a clause of a file names it and the
    statement is not known to read or set it;
  - implicit uses (FILE STATUS, SQLCODE and the SQLCA, CRT STATUS, the records and keys of a file, the items of a screen) have
    `implicit: true`;
  - a statement that uses an item in two ways has an edge for each, `USES[read]` and `USES[write]`; one
    that reads and writes a table by one name, as `MOVE T1(I) TO T1(J)`, has one `update`;
  - who reads or writes an item is found by the `USES` edges of the item and of the groups above it (`HAS_PART` upwards): a MOVE of a group, or `VALUES (:GRP)`, has one edge, to the group itself.
- The items which the clauses of a file name are implicit uses of its statements:

  | Clause | `read` | `write` |
  | --- | --- | --- |
  | RECORD KEY | READ at random without KEY (HRLHLHPDFB02), WRITE (HRLHLHPDFC0E), REWRITE (HRLHLHPDFB05), DELETE at random (HRLHLHPDF80B), START without KEY (HRLHLHPDFC05) | |
  | ALTERNATE RECORD KEY | WRITE, REWRITE | |
  | RELATIVE KEY | READ, WRITE, REWRITE and DELETE at random, START without KEY | READ in sequence, WRITE with ACCESS SEQUENTIAL |
  | RECORD VARYING DEPENDING ON (HRLHLHPDF40I) | WRITE, REWRITE, RELEASE | READ, RETURN |
  | LINAGE (HRLHLHPDF40E) | WRITE, OPEN OUTPUT | |

  - At random: ACCESS RANDOM, or ACCESS DYNAMIC and no NEXT or PREVIOUS.
  - With KEY in READ or START the item or split key named there is read, and the other keys are `any`.
  - START with FIRST or LAST and without KEY (ISO 2002 and GnuCOBOL) does not read the key: it is `any`.
  - WRITE FROM and REWRITE FROM fill the record first, so no earlier write reaches the keys in it.
  - A `write` here ends no earlier one, as the statement may fail.
- `READS` and `WRITES` go from a statement that moves records to the `FileDescription`, without `host`, `into` and `from`. A
  GLOBAL file (HRLHLHPDF40A) belongs to the program that describes it.
  - `READS`: READ (HRLHLHPDFB02) and RETURN (HRLHLHPDFB04).
  - `WRITES`: WRITE (HRLHLHPDFC0E), REWRITE (HRLHLHPDFB05), DELETE (HRLHLHPDF80B) and RELEASE.
  - SORT (HRLHLHPDFC04) and MERGE: `READS` of the USING files, `WRITES` of the GIVING files. Their own file (SD) gets `WRITES`
    with USING and `READS` with GIVING.
  - GENERATE and TERMINATE: `WRITES` of the files of the report.
  - OPEN, CLOSE, START, UNLOCK, INITIATE and DELETE FILE (HRLHLHPDF80C) move no record and have neither.
- A write reaches a read when the statement which writes an item may be the last write of it before
  the statement which reads it, on some path through the control flow. It counts storage, not names:
  a write of a group reaches a read of an item in it, and a write of an item reaches a read of the
  item that REDEFINES it or overlaps it (level 66 RENAMES too). It says "may": it holds for at least
  one path.
  - The paths are those of `FLOWS_TO`, with PERFORM, its return, and the declaratives.
  - A PERFORM works after each round, too: it adds the BY value to the item it varies, and tests the condition WITH TEST AFTER
    (HRLHLHPDFB01). A write in the loop reaches these reads, a write before the loop only where it is still there after a round.
    `USES` and `REACHES` have them on the PERFORM statement; the item varied is read and written.
  - It counts bytes: `T(1)` and `T(2)`, `X(1:4)` and `X(5:4)`, and two parts of a REDEFINES which have no byte in common do not
    reach each other. With a variable in the subscript or the reference modifier it can be any element, or any part of the item.
    Where the place of an item is not known, as after a table with DEPENDING ON, all items which share its storage count. What
    is passed BY REFERENCE counts with all elements of its table.
  - A write ends the earlier ones for the bytes to which it surely gives a value: MOVE, INITIALIZE, SET, and the
    arithmetic statements without ON SIZE ERROR. A write of a group reaches a field only until the field is written, and the group
    until each byte is. With a variable in the subscript or the reference modifier a write ends none. INITIALIZE
    leaves FILLER, items with REDEFINES, index data items and, with REPLACING, those of other categories
    (HRLHLHPDF90B); for pointers it ends none. PERFORM VARYING ends those of its
    items with FROM, before its first test, and after each round; with AFTER, after a round only those of the item which
    changes in each one. An `EXEC SQL` statement ends the earlier writes of the items it writes implicitly (SQLCODE and the SQLCA). READ
    INTO and ACCEPT may fail and leave the item; STRING and UNSTRING may not reach all of it; a CALL
    may not write it. After an unsuccessful READ or RETURN the record area is undefined (HRLHLHPDFB02),
    so what was in it before stays a possible source.
  - The count of PERFORM TIMES is read once, before the first round: a write of it in the body does not reach it.
  - A write in statements which nothing reaches, as a paragraph that no PERFORM names behind a STOP RUN, gives nothing to those which
    can be executed.
- A screen of the SCREEN SECTION is no `DataItem`. Its items are implicit uses of the statements which name it or a group around them:
  - DISPLAY reads the items of FROM and USING (HRLHLHPDF50C, HRLHLHPDF50W);
  - ACCEPT writes those of TO and USING (HRLHLHPDF50T), and may leave them. With the directive ACCEPTREFRESH it reads those of USING
    first (HRCDRHCDIR10);
  - both read the items of the other clauses, as LINE and COLUMN.
- An ACCEPT from the screen without UPDATE writes its item, and in Micro Focus programs also has a `read` of it with `implicit`: the field
  shows what is there before anything is typed (HRLHLHPDF801; by default, uiadcf of Server Express 4.0 SP2). With UPDATE it is `update`. Not with
  the directive MS, where the field starts as spaces (HRLHLHDMSO01U909), nor with SECURE or NO-ECHO, which show only spaces (HRLHLHPDF50Q). A setting of ADISCTRL which shows no field first is not read, so
  the `read` is there too.
- The item of CRT STATUS is written by an ACCEPT from the screen (HRLHLHPDF205). In Micro Focus programs that is one of a screen, one with
  a position, FROM CRT, WITH, MODE IS BLOCK or an exception phrase, and any other of format 1 with CONSOLE IS CRT (HRLHLHPDF801). The AT of `F1 AT P1`, P1 a pointer, is no position (la9sNSuv1cVrJ577_SFSKA).
- The special register RETURN-CODE is a `DataItem` with `special_register: true` and no place, `data:PROG/RETURN-CODE`, of the outermost
  program, if that or a program in it names the register, and for Micro Focus of each program which names it. A program which does not has none of it.
  - A CALL writes it, implicitly, and ends what was there: the program gets what the called one leaves in its own (HRLHLHPDF804). With
    RETURNING or GIVING it does not where the item is what the program gives back (Micro Focus, IBM, ILE, Fujitsu, Hitachi, the
    standard from 2002 on); it does in RM/COBOL, where GIVING is one more argument (Language Reference 12, pp. 21, 283), and where the
    rules set `by_value` giving by reference. It does not in GnuCOBOL, ACUCOBOL-GT, NonStop COBOL or the standard of 1985 with their own rules.
  - After a CALL with ON EXCEPTION or ON OVERFLOW, and one whose program is not known, the earlier value is a possible source too. So it
    is after a service of Language Environment with OMITTED for the feedback code, `CALL "CEEDAYS" USING ... OMITTED` (Enterprise COBOL
    6.4 Programming Guide, p. 790).
  - After an EXEC SQL which is executed, in a program for IBM, RETURN-CODE "might not be valid" (the same guide, p. 509): the statement
    writes it, the earlier value is a possible source too, and `return-code` is in `unknown`.
  - The logic routines of Micro Focus, as `CBL_AND`, leave it as it is (HRCLRHCALL0E), and so does a call convention with bit 2
    (HHMXCHMIXL19).
  - GOBACK, EXIT PROGRAM and STOP RUN without a value of their own read it, implicitly. STOP RUN reads it also with RETURNING or
    GIVING in the header; GOBACK and EXIT PROGRAM do not where the item is what the program gives back.
  - A CALL which can set it has `sets_return_code: true` in every program, also where nothing names the register. A CALL without it
    leaves the register alone.
  - A `Program` has `hands_on_return_code: true` where it can give its caller, or the run, a value of the register and no statement of
    the graph reads it: it does not name the register and has such a CALL or EXEC SQL, or it comes to its end without GOBACK, EXIT PROGRAM or
    STOP RUN. So a value can be followed over `CALLS` from the program which sets it to the one which reads it.
  - For Micro Focus a contained program has a register of its own, `data:PROG/INNER/RETURN-CODE` (HRLHLHCLANU020): what it leaves there
    comes to the program around it by the CALL.
  - No page of Micro Focus tells whether the methods of a class have one register. The graph takes it as that of the class, and the item
    has `register` in `unknown` where a method names it or has such a CALL.
- Other special registers are such a `DataItem` too, where a program names them. What a statement does with one is implicit:
  - SORT-RETURN: written by SORT and MERGE of files, read by RELEASE and RETURN; for IBM, SORT reads SORT-CONTROL and the others for it;
  - TALLY: written by EXAMINE; XML-CODE and the registers of an event by XML PARSE; JSON-CODE and JSON-STATUS by JSON GENERATE and JSON PARSE;
  - LINAGE-COUNTER, one for each file with LINAGE: set by OPEN, read and set by WRITE;
  - the fields of the EIB: EIBRESP, EIBRESP2, EIBFN and EIBRCODE by each command of CICS, the others by the commands whose page names them.
  - PAGE-COUNTER and LINE-COUNTER, one for each report: set by INITIATE, read and set by GENERATE and TERMINATE;
  - `register` is in `unknown` of one whose writers are not known, as DEBUG-ITEM. WHEN-COMPILED, CURRENT-DATE and the like are values and no items.
- The fields of a CD are read and written, implicitly, by RECEIVE, SEND, ENABLE, DISABLE, PURGE and ACCEPT MESSAGE COUNT. With FOR INITIAL the
  queues have a value before the first statement: `register` is in their `unknown`.
- GENERATE and TERMINATE read, implicitly, the items of the REPORT SECTION (HRLHLHRWRI10, HRLHLHRWRI11, HRLHLHRWRI17):
  - GENERATE: those of CONTROL, the addends of SUM (with UPON only for that DETAIL), and the items of SOURCE in the headings, the page and
    control footings and the DETAIL which it names. GENERATE of the report itself presents no DETAIL.
  - TERMINATE: the items of SOURCE in the page heading and in all footings. A control there has the value which the last GENERATE saved,
    so it is not read again.
  - A sum counter is no `DataItem`, so nothing shows how it gets its value and where it goes.
- PERFORM of a section with parameters (Micro Focus) reads the argument and writes the parameter. After the section it reads the item of RETURNING
  in the header. An argument for a parameter BY REFERENCE is `update` (GUID-5F718DAC, GUID-7241BE36, GUID-B798A606).
- Pro\*COBOL (Programmer's Guide 10.2):
  - each executed statement reads, implicitly, the context of the CONTEXT USE before it in the source (12-6);
  - with ORACA=YES it reads the flags of the ORACA and writes the fields which tell about it (8-17 to 8-21); without the option the ORACA has none of these;
  - after `SET DESCRIPTOR 'd' ... REF DATA = :A` the EXECUTE, OPEN or FETCH with `'d'` reads or writes A (10-6). That a value goes through a
    descriptor without REF is not shown;
  - an SQLDA is written by DESCRIBE and read by OPEN, EXECUTE and FETCH. The items at its addresses are not known;
  - SELECT, FETCH and RETURNING with INTO a locator of a LOB or an SQL-ROWID have `update`: they need the one which ALLOCATE has put there (4-26,
    5-13, 13-5, 13-6). For a group with locators the group is `write`, and each locator in it `update`, implicitly. In a block of PL/SQL, and
    for GET DESCRIPTOR, EXECUTE and CALL with INTO, the locator is `write`: no page tells whether its value is used.
- An SQLDA of Db2 or OpenESQL, with or without a colon, is `update` for DESCRIBE and PREPARE INTO, which fill it and keep SQLN, and `read` for OPEN,
  FETCH and EXECUTE, also with INTO DESCRIPTOR (Db2 12 for z/OS SQL Reference SC27-8859-02, pp. 1979, 1981, 1985, 2165). What these three use at its
  addresses is not told: `address` in `unknown`.
- A statement which uses a group with a table with OCCURS DEPENDING ON reads the item of DEPENDING ON too, implicitly: it takes the
  occurrences which there are "at the start of the operation" (HRLHLHPDF40F). SEARCH and SORT of the table itself do so as well.
  - So does the subscript ALL at the place of the table, as in `FUNCTION SUM(T(ALL))`, which stands for the occurrences which there are (HRLHLHPDF791;
    Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 503), and in JSON GENERATE and JSON PARSE of Micro Focus a table without its last subscript.
  - Not where that item is in the group and the group only gets a value: then its greatest length is used.
  - An item behind the table in its record reads the item of DEPENDING ON too where the number of occurrences moves it: with ODOSLIDE of Micro Focus (HRLHLHPDF40F),
    for IBM (SC27-8713-03, p. 206) and for Hitachi COBOL2002 (3021-3-605-60, p. 496), each use but for its length. Where the rules of Cobaltite do not tell yet whether the item moves in a dialect (Fujitsu, RM/COBOL, the
    standard of 1985, GnuCOBOL without `-std`) the read is there too, as the number may tell the place. So does an element of a table whose elements have a table with DEPENDING ON.
  - **After a new number of occurrences the item has other bytes, and `REACHES` goes to it from what was written there**, also by another name: `MOVE "3" TO T(3). MOVE 2 TO N. DISPLAY TAIL.` shows what
    the first MOVE wrote, if TAIL is behind T and N counts T. The table has what was written to the item in the same way. No edge goes from the write of N to the item: look at the writes which reach N. There can be an edge which no run shows:
    - the values of N are not followed, only the places where the item can be;
    - within one statement which changes N the order is known only for the receivers of MOVE, SET, INITIALIZE and arithmetic, and for what is sent once; not with CORRESPONDING, and not for the other operands;
    - for GLOBAL and EXTERNAL items the order of the statements is not looked at: each change of N in the file counts for each write and read;
    - where ways meet, as behind an IF or in a loop, and with several such numbers in one record.
    - a record with a SYNCHRONIZED item, an assumed item (an assumed rule or UDT066, not only size), an item with `USAGE BIT`, or an unknown layout: a SYNCHRONIZED item and what follows in its group have no least place, so the room of a moved item behind it stays ANYWHERE and a write before the table still reaches it; an item before it and a group containing it keep their computed least place, and the room of the group is ANYWHERE when the group's own layout is assumed, bit or unknown. An assumed, `USAGE BIT` or unknown-layout item has its room ANYWHERE; an item in a table takes the room of its outermost table, so a `USAGE BIT` table inside a clean outer table gets the outer table's room. A REDEFINES starts at the item it redefines, and if it is longer it extends what follows, so the room is computed.
  - A write of the group with the item outside of it ends the earlier writes up to the least number of occurrences only: the
    others can be ones which the item does not count, and keep what they have.
  - Not for a group passed BY REFERENCE: the called program has a description of its own.
- After SET ADDRESS OF (HRLHLHPDFC03) an item of the linkage section stands for the item whose address it has: a write by one of
  the two names reaches a read by the other, for the bytes which they share.
  - An address is followed through pointers: `SET P TO ADDRESS OF X`, `SET ADDRESS OF LK TO P`. For the pointers the order of
    the statements does not count: one holds every address which the file gives it. After UP or DOWN BY it is somewhere in the
    record.
  - A write by one name does not end the writes by the other.
  - Where the address is not known, as that of a pointer which the caller or a called program sets, the SET statement has
    `address` in `unknown`; so has a CALL or INVOKE which passes ADDRESS OF an item BY REFERENCE,
    and an EXEC CICS which gives it one, as `ADDRESS CWA(ADDRESS OF LK)` or `GETMAIN SET(ADDRESS OF LK)`. Such a command ends
    what SET ADDRESS OF gave before, unless the program goes on after a condition: RESP, RESP2, NOHANDLE, HANDLE CONDITION,
    IGNORE CONDITION.
- What one call of a program leaves is there in the next one (HRLHLHPDF804): a write that is there when the program goes back
  reaches the reads from the start of the program and from its ENTRY statements on.
  - Not for LOCAL-STORAGE. Not for a program that is INITIAL or is in one that is, but for its records with EXTERNAL
    (HRLHLHPDF409).
  - A record of the linkage section which SET ADDRESS OF linked is linked in the next call only with STICKY-LINKAGE
    (HRCDRHCDIR6S): with `"1"` if it is no parameter of the entry which is called, with `"2"` always.
  - What a program leaves in its parameters is in the items which the caller passed: the CALL has it, and the next CALL reads
    it.
  - The edges are there where the source tells that the program is called again: it has an ENTRY statement, RETURNING or
    parameters other than those of CICS (DFHEIBLK, DFHCOMMAREA); or the programs of its file call it from several places, in
    a loop, or from a program that is called again.
  - Where the source does not tell it, and what is left would reach a read, the `Program` has `next-call` in `unknown`.
- A program which calls itself, directly or through others of its file, has one WORKING-STORAGE for all its calls: `REACHES`
  follows these CALLs as those between programs. A program with LOCAL-STORAGE (HRLHLHPDF306) or RECURSIVE could be called while
  it is running: if it, or a program of the file which it calls, calls a program that is not in the file or has an INVOKE, and an
  item that stays is written and read, the `Program` has `next-call` in `unknown`. The same holds for a method with
  LOCAL-STORAGE (HRLHLHOOXT07).
- The data of a class, a class object or an object (HRLHLHOOXT04 to HRLHLHOOXT06) stays between the invocations of its methods, and
  the source does not tell which method is invoked next: what a method leaves when it goes back reaches the reads of every method
  of the class.
  - What is there at an INVOKE, at `OB::Method()`, `OB::Prop` or `NEW`, and at a CALL of a program that is not in the file reaches the other
    methods too, and after it there can be what they wrote.
  - The objects of one class are not told apart: a write to the data of one reaches the reads of that of another.
  - Not between classes: a record which methods of other classes can use has `external` in `unknown` of its `DataItem`. That is
    inherited data (DATA IS PROTECTED or RESTRICTED, and what WITH DATA brings: HRLHLHOOXT02), and an item with PROPERTY, PUBLIC,
    PROTECTED or INTERNAL.
  - An INVOKE which passes such an item by reference to a method of the class that also uses it by its name has `alias` in
    `unknown`.
- Between the programs of one source file `REACHES` follows a CALL for the storage that they share: the items with
  GLOBAL (HRLHLHPDF40A), the records with EXTERNAL of the same external name (HRLHLHPDF409), and the records of the files
  with these clauses.
  - What is there at the CALL reaches the reads of the called program; what is there when it goes back (GOBACK, EXIT
    PROGRAM, the end of the procedure division) reaches the reads after the CALL. What one CALL leaves is there at the next
    one, and what one caller wrote does not come back to another.
  - A write in the called program that is always done ends the earlier ones. They stay possible if the CALL has ON
    EXCEPTION or ON OVERFLOW, or may go to a program which is not in the file.
  - The set is of the item in the program that reads it; its writes are statements of any program of the file.
  - Two descriptions of one EXTERNAL record are compared by their bytes.
  - Not between files: the record of an item with EXTERNAL, or of a file with it, has `external` in `unknown` of its
    `DataItem`, also in a method. Programs of other files can write and read it.
  - A CALL which passes such an item by reference to a program which also uses it by its own name, or calls one that does, has
    `alias` in `unknown`: what is done by one of the two names is not told of the other.
  - So has a CALL or INVOKE which passes one storage by reference at two places, as `USING A A`, `INVOKE A AS C "m" USING A` or a group and an item in it
    (HRLHLHPDF804): what the called program writes by one parameter can be read by the other. It is told too if the called program only
    reads them. Not for parts which literals say to be apart, `T(1) T(2)` and `A(1:4) A(5:4)`, and not a call of IBM MQ. The
    arguments in the parentheses after a method, `OB::M(A A)`, are those of an INVOKE.
- Since format 12 the writes that reach a read go through a `Definitions` vertex, the set of them:
  `write -DEFINES_INTO-> Definitions -REACHES-> read`. Reads of one item that the same writes reach
  share the vertex, so the graph holds each set once instead of an edge for every write and read.
  - A write reaches a read for an item exactly when it has `DEFINES_INTO` to a `Definitions` vertex
    whose `item` is that item and which has `REACHES` to the read. Nothing is lost: joining the two
    edges gives the `REACHES` edges of format 11, but for the triples that later formats correct (tested on every fixture, on the
    NIST programs NC and on the generated programs of [Compression and speed](speed.md#compression-and-speed)).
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
  - The 01 records of a file share their storage (HRLHLHPDFB02), and so do those of the files with SAME RECORD AREA
    (HRLHLHPDF20A): each has the edge to the first of them. SAME AREA without RECORD does the same for
    Micro Focus and RM/COBOL, for IBM only between files with ORGANIZATION INDEXED or RELATIVE, and gives none for the other dialects.
- A level 66 item has the id of its record, `data:P/REC.ALIAS`, as COBOL qualifies it, and is
  defined by the program: it is no part of the record.
- Where an item is in its record, as `cobaltite layout` shows it, from the same analysis:
  - `offset`: the bytes from the start of its level 01 or 77 item; for an item in a table, of its
    first occurrence;
  - `length`: the bytes of one occurrence (`occurs` tells how many there may be);
  - both count a pointer with the size of the settings, for Micro Focus 8 bytes with `platform = "unix"` or `P64`,
    and 4 with `platform = "windows"` or `NOP64`. Without a platform the size is not known, and `unknown` says so
    ([how to set it](../../using/directives.md#the-size-of-pointers-and-return-code));
  - `offset_varies: true` where an OCCURS DEPENDING ON before the item moves it (the `~` of
    `layout`); the offset is then that for the most occurrences;
  - `assumed: ["layout"]` where rules which are only assumed decide it, or the length of a currency string with a character of several bytes
    ([UDT066](../../unspecified-behaviour.md#registered-points)) (the `!` of `layout`);
  - where it cannot be told (the `?` of `layout`, such as in a record with a missing copybook),
    neither is written, and `unknown` has `layout` ([Unknown](#unknown));
  - `unbounded: true` where OCCURS UNBOUNDED leaves no greatest number: on the table, which has `occurs_depending` and no
    `occurs`; on a group with it, which has no `length`; and on an item after it, which has no `offset`;
  - where the storage rules of the version are not known, none of this is written, and `unknown`
    has `storage-rules` ([Storage rules not known](#storage-rules-not-known)).
  An item and the one it REDEFINES have the same offset.

## Between programs

The edges between programs depend on more than one program, so they are not in the unit of either.
They are in the links unit. That unit is computed anew on every run, from the interface summary of each
program (see [Units](units.md#units-keys-and-the-manifest)).

- **CALL:**
  - `CALLS` goes from the CALL statement to the program called, with `static` (true for a literal
    target) and `via` (`call`, `link`, `xctl`, `start`);
  - `PASSES` goes from each actual argument to the formal parameter of the same place in the USING of
    the program or ENTRY called, with `order` (from 1), `passing` (`reference`, `content`, `value`,
    `commarea`) and `statement` (the id of the CALL);
  - `PASSES` also joins the item after RETURNING or GIVING of the CALL with that in the header of the program called, with `order` 0
    and `passing` `returning`. What comes back goes by the dialect of the source; what the rules of the settings say decides whether the item of the header is `returning`: with the rules of another dialect standing in for Micro Focus, `result_of_call` is Storage but `returning` is absent, so no `PASSES` and `parameter` (RIF-107):

    | Dialect | `PASSES` | The header has no such item |
    | --- | --- | --- |
    | Micro Focus | both ways when `returning` is there (the rules of Micro Focus); with another dialect's rules standing in, `returning` is absent: no `PASSES`, `parameter` (RIF-107), as the two are one storage (HRLHLHDPF602) | none, and nothing told: the item gets the RETURN-CODE of the program, or what GOBACK GIVING names (HRLHLHPDF804) |
    | RM/COBOL | both ways: it is one more argument (Language Reference 12, p. 283) | none, and nothing told: the phrase is ignored (p. 190) |
    | IBM, ILE COBOL, Fujitsu, Hitachi, the standard from 2002 on | only from the program to the CALL, with `back: true` (Enterprise COBOL 6.4 Language Reference SC27-8713-03, p. 323) | none, and `parameter` in `unknown` of the CALL |
    | GnuCOBOL, ACUCOBOL-GT, NonStop COBOL, the standard of 1985 | none, and `parameter`: no page tells what comes back | the same |

    - There is none, and `parameter`, for a Micro Focus source with rules of another dialect and `syntax = "MF"`, because `returning` is then absent; and between two programs of dialects which do it in different ways; for Micro Focus with two call conventions, or with the convention 1024 and RETURNING on one side only; and for an ENTRY with RETURNING.
    - A formal parameter of level 01 or 77 of the program called which is in its WORKING-STORAGE or FILE SECTION is a copy: `PASSES` goes one way from the argument to it, with no `back`, and there is no `parameter`. An item after RETURNING or GIVING of the header, or a parameter which is not of level 01 or 77, which is no record of its LINKAGE SECTION gives no `PASSES` and `parameter` in `unknown` of the CALL.
    - A header which is a COPY of a missing copybook gives no `PASSES`, and the CALL has `parameter` if it has an item after RETURNING or GIVING or an item as argument; a CALL without both, or with a literal only, gets nothing.
    - GOBACK has no `USES` of the item of the header: the edge begins at that item. INVOKE has no `PASSES` for it, not yet, as a method is not joined with its INVOKE.
  - BY REFERENCE arguments and COMMAREA are passed both ways: the return edge has `back: true`;
  - a parameter in the WORKING-STORAGE or FILE SECTION is a copy (Micro Focus), so nothing has
    `back: true` for it, also BY REFERENCE;
  - where a statement is in several CALLS edges, or a pair of items in several PASSES edges, the id
    has it in brackets: `PASSES[<statement id>#<order>]`; where a program passes its own parameter to itself, the return edge
    has `<` after the order: `PASSES[<statement id>#<order><]`;
  - which program a name stands for follows the scope of names, as in `cobaltite run` (HRLHLHCLANU008, HRLHLHPDF804; Enterprise COBOL 6.4 Language Reference, pp. 86, 87): first a program
    contained in the caller, then one in each program around it from the inside out, then the separate programs and the ENTRY names; for Micro Focus an ENTRY counts only if no program has the name, as in `cobaltite run`: the manuals allow both names in a CALL (HRLHLHPDF804) and give no order. With `CASE` of Micro Focus (HRCDRHCDIR1R) a separate program or an ENTRY is joined only if it has the letters of the CALL, as in `cobaltite run`; the ids stay in capitals. A `PROGRAM-ID` without quotation marks has its name as written (HRCDRHCDIR1R); no level of `UCA082` changes a `CALL`, and `UCA082` remains only for a capital letter in `SET ... TO ENTRY` or `ADDRESS OF PROGRAM` with `NOCASE` and `FOLD-CALL-NAME"LOWER"`. Between Micro Focus and another dialect each name goes by the rules of its own file. The letters of a name in an item count as those of a literal: with `CASE` of Micro Focus a separate program or an ENTRY is joined only with those letters, and `"sub"` and `"SUB"` in one item are joined to each; `ambiguous` comes only where one spelling finds several. One further
    out counts only with COMMON, or if it is the caller itself; a contained program and what is in it find that program
    only if it is recursive for Micro Focus, always for GnuCOBOL (cobc 3.2); Enterprise COBOL allows no recursive contained program (p. 102). A program contained in another file is therefore never called from outside its container, and a
    separate program of the same name is not `ambiguous` with it. CICS LINK and XCTL reach separate programs only;
  - a program called that no unit has, or that the caller cannot name, is a `Program` with `found: false`; the CALLS edge is left
    out and the statement has `unknown`: `not-found`;
  - a name which more than one program of the same scope enters (two programs of one PROGRAM-ID in the files of the
    project, [Names of programs](#names-of-programs), or an ENTRY name of more than one, or, except for Micro Focus, a program and an ENTRY) gets a CALLS edge to each, with
    `ambiguous: true`, and PASSES to the USING of each: which one the run unit loads depends on how
    it is built and loaded, which the source does not tell. For Micro Focus a CALL of a PROGRAM-ID which several files have goes only to the
    program in the file of that name, as in `cobaltite run` ([a copy of a program](../../using/program-names.md#a-copy-of-a-program));
- **Files:**
  - each `FileDescription` is `ASSIGNED_TO` a `File` by its external name;
  - two programs that assign the same name share the `File` vertex;
  - the name is the one with which `cobaltite run` opens the file, before any mapping of names by the environment:
    - a literal, as written; Micro Focus ignores PRINTER before the name;
    - of several names of Micro Focus, the first;
    - an external name: what follows the last hyphen of the word, in upper case. So it is after EXTERNAL, for every
      word with ASSIGN"EXTERNAL" of Micro Focus, and for IBM: `UT-S-MASTER` is `file:MASTER`;
    - the file-name of the SELECT itself, as written, for Micro Focus without ASSIGN"EXTERNAL";
    - a word which only ASSIGN has, as written, for Micro Focus 2.3 Update 1, 2.3 Update 2 and 6.0, and in other versions
      where `[unspecified]` of the project accepts `UFI027`
      ([execution.md](../../dialects/compatibility/execution.md)); else it is unknown;
  - [unknown](#unknown) is the name in a data item, whose value is known only when the program runs (GnuCOBOL, and Micro
    Focus without ASSIGN"EXTERNAL", make one of a word which is not declared), PRINTER without a name, and several names
    in one ASSIGN of another dialect;
  - the SD of a work file of SORT has neither ASSIGNED_TO nor `unknown`.
- **SQL:**
  - `READS` and `WRITES` go from the EXEC SQL statement to the tables, and to the columns where the
    statement names them;
  - a literal SQL string in PREPARE or EXECUTE IMMEDIATE is read as the SQL of an EXEC SQL
    statement: its tables and columns get `READS` and `WRITES` from that statement, and it is not
    [unknown](#unknown); a text in a host variable or an expression stays `sql-dynamic`;
  - a `*` select list reads the table, not its columns;
  - host variables are listed in `host`, and are also joined by `USES` (`read` for input, `write` for
    output); `into` lists those written (INTO, VALUES, SET) and `from` those read;
  - a column without a qualifier is of the one table which the query or statement around it sees, and of
    none where there are several (the statement has `unknown`: `sql-name`); its Table edges remain;
  - the columns which INSERT lists and which UPDATE and MERGE set or insert are of the table changed, also
    without a qualifier: `INSERT INTO T1 (A) SELECT B FROM T2` writes `T1.A` and reads `T2.B`;
  - each INTO of `INSERT ALL` and `INSERT FIRST` writes its table and the columns it lists; its VALUES and
    WHEN name columns of the query, which are read there;
  - `INSERT ... VALUES` of a record and `UPDATE ... SET ROW` in a block of PL/SQL write their table, without
    columns;
  - the tables in FROM or USING of UPDATE and DELETE are read. Where the statement names the table to change by
    its alias there, as in `UPDATE E SET A = 1 FROM T1 AS E`, the edges are of the table `T1`, not of `E`;
  - `FINAL TABLE` and `OLD TABLE` of Db2 (SQL Reference SC27-8859-02, p. 1055): the statement in them writes its table, and the
    query around it reads that table and its columns;
  - a qualifier is the name which the nearest query or statement gives a table, in the USING of MERGE too;
    a column which a query in FROM, WITH or USING names in its list has no edge, those in its query have. One which
    comes through `*` is of the table there, as `T1.A` in `SELECT S.A FROM (SELECT * FROM T1) S`; where `*` is of
    several tables, or in a UNION, it has no edge, and `sql-name`;
  - table hints of SQL Server, as `WITH (NOLOCK)`, change nothing;
  - a column which a statement reads and writes, as in `SET A = A + 1`, has both edges;
  - names which are no columns have no edge:
    - functions without parentheses (`SYSTIMESTAMP`, `LOCALTIMESTAMP`, `DBTIMEZONE`, …) and pseudocolumns
      (`ORA_ROWSCN`, …) of Oracle, and the date part of `DATEADD(DAY, 1, D)` and the like in SQL Server;
    - `UID`, `LEVEL` in a query without CONNECT BY, `ASC` and `DESC`, which are words of Oracle but possible columns in
      SQL Server or Db2: no edge, and `sql-name`;
    - reserved words, as `NULL` and `DEFAULT`, and the name of an element in `XMLELEMENT`;
    - a word before text which is not read, as `LEADING` in `TRIM(LEADING '0' FROM A)` or `INTERVAL` in `INTERVAL 1 DAY`,
      and a type in `CONVERT(DATETIME, A)`, which CONVERT of Oracle does not have there: no edge, and `sql-name`;
    - what a query names its columns, in ORDER BY and outside of the query;
    - variables, parameters and records of a block of PL/SQL. A variable without a qualifier in a condition or
      in SET can also be a column, which PL/SQL then takes first: no edge, and `sql-name`. In VALUES of INSERT it
      is no column;
    - `CURRENT_USER`, `SESSION_USER`, `CURRENT_TIME` and the like, functions in SQL Server or PostgreSQL but
      possible columns in Oracle: no edge, and `sql-name`.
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
- The calls known are the 25 whose own page of IBM MQ 9.4.x was read (the children of "Function
  calls", q101640_), all in the table below. Other names are calls of programs.
- MQCB_FUNCTION (q101730_) is not a call: "No entry point called MQCB_FUNCTION is provided by the
  queue manager"; the page only describes the parameters passed to the callback that MQCB names. A
  `CALL 'MQCB_FUNCTION'` is the call of a program of that name, `found: false` if the project has
  none. Read in the IBM MQ 9.4 Developing Applications Reference, pp. 622-623
  ([evidence](../../evidence/cics-mq.md#ibm-mq-calls)).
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
  | MQCTL | 9.4 q101790_ | Hconn, Operation, ControlOpts (input) |
  | MQDISC | 9.4 q101800_ | Hconn (input/output) |
  | MQDLTMH | 9.4 q101810_ | Hconn (input), Hmsg (input/output), DltMsgHOpts (input) |
  | MQDLTMP | 9.4 q101820_ | Hconn, Hmsg, DltPropOpts, Name (input) |
  | MQGET | 9.4 q101830_ | Hconn, Hobj (input), MsgDesc, GetMsgOpts (input/output), BufferLength (input), Buffer, DataLength (output) |
  | MQINQ | 9.4 q101840_ | Hconn, Hobj, SelectorCount, Selectors, IntAttrCount (input), IntAttrs (output), CharAttrLength (input), CharAttrs (output) |
  | MQINQMP | 9.4 q101850_ | Hconn, Hmsg (input), InqPropOpts, Name (input/output), PropDesc (output), Type (input/output), ValueLength (input), Value, DataLength (output) |
  | MQMHBUF | 9.4 q101860_ | Hconn, Hmsg, MsgHBufOpts, Name (input), MsgDesc (input/output), BufferLength (input), Buffer, DataLength (output) |
  | MQOPEN | 9.4 q101870_ | Hconn (input), ObjDesc (input/output), Options (input), Hobj (output) |
  | MQPUT | 9.4 q101880_ | Hconn, Hobj (input), MsgDesc, PutMsgOpts (input/output), BufferLength, Buffer (input) |
  | MQPUT1 | 9.4 q101890_ | Hconn (input), ObjDesc, MsgDesc, PutMsgOpts (input/output), BufferLength, Buffer (input) |
  | MQSET | 9.4 q101900_ | Hconn, Hobj, SelectorCount, Selectors, IntAttrCount, IntAttrs, CharAttrLength, CharAttrs (input) |
  | MQSETMP | 9.4 q101910_ | Hconn, Hmsg, SetPropOpts, Name (input), PropDesc (input/output), Type, ValueLength, Value (input) |
  | MQSTAT | 9.4 q101920_ | Hconn, Type (input), Stat (input/output) |
  | MQSUB | 9.4 q101930_ | Hconn (input), SubDesc, Hobj (input/output), Hsub (output) |
  | MQSUBRQ | 9.4 q101940_ | Hconn, Hsub, Action (input), SubRqOpts (input/output) |

- For each call, a `USES` edge of an argument passed by reference has `access` from the direction
  (input `read`, output `write`, input/output `update`) and `mq_parameters`, the names of the
  parameters. `REACHES` follows them: the handle that MQOPEN may set reaches the MQCLOSE that reads
  it, and the CompCode of an earlier call does not reach MQCLOSE, which only writes it. A call may
  still fail and leave an output as it was, so it ends no earlier write.
- With fewer or more arguments than parameters, or one OMITTED, the statement has
  `unknown: ["mq-arguments"]` and its arguments stay `update`.
- Queue names are data: the item passed as the object descriptor (MQOD) holds the name, and
  `REACHES` shows the MOVE that gave it a value. The argument passed as ObjDesc (MQOPEN, MQPUT1)
  is used as a whole (input/output), and each item in it that lies inside one field of MQOD is
  used as that field: `access` from the field's direction, `mq_parameters` `ObjDesc.<field>`.
  - The fields are all of MQOD version 4, at the offsets the COBOL declaration (q098100_) gives
    them, each after the last (no SYNCHRONIZED, so no slack bytes): ObjectName is bytes 12-59.
  - From ObjectRecPtr on the offsets depend on the size of a POINTER. The pages give no one size
    (MQOD_CURRENT_LENGTH "value differs by platform or version"; a pointer is 4 bytes in 32-bit
    and 8 in 64-bit applications). The copybook declares those fields POINTER, so they are as
    long as a POINTER of the program: 4 in the dialect IBM, and in Micro Focus 8 with P64
    or `platform = "unix"`, otherwise 4, also without a platform. An
    MQCHARV (ObjectString, SelectionString, ResObjectString) is a POINTER and 16 bytes (q094690_).
  - Where the storage rules give no size of a POINTER (none of the built-in ones; a rule file of
    your own without `storage.address`), a group with a POINTER in it has no length. No field of
    such a structure is then told apart, those before the POINTER neither; only the edge of the
    argument as a whole is there. A structure without POINTERs, such as MQDMHO, is still split.
  - At a version whose storage rules are not known, such as MF:VC-3.0
    ([Storage rules not known](#storage-rules-not-known)), the fields are told apart with the
    built-in rules of the dialect, so with POINTERs of 4 bytes, though the items have no `offset`.
  - A program may declare the pointer fields as byte strings (MQCHARV, q094690_, p. 238: `COPY
    CMQCHRVV REPLACING POINTER BY ==BINARY PIC S9(9)==`). From the first POINTER on, the fields
    are told apart only while an item of the argument lies exactly where each pointer, or each
    whole MQCHARV, is expected. With byte strings of another length, such as those 4 bytes with
    P64, no field from the first pointer on is told apart.
  - Their directions are those of "Field details for MQOD" (q098105_): KnownDestCount,
    UnknownDestCount, InvalidDestCount, ResolvedQName, ResolvedQMgrName, ResObjectString and
    ResolvedType are output, the others input. The page calls three of them neither input nor
    output; their direction is inferred from its wording (pp. 451-452): SelectionString ("If
    SelectionString is provided"), ResObjectString ("will not be returned, but the length will be
    returned") and ResolvedType ("the type of the resolved (base) object being opened").
  - An MQCHARV that is output (ResObjectString; ObjectString and SubName of MQSTS) returns its
    string into a buffer which the caller describes in the MQCHARV (q094690_, p. 240). Its members
    have their own access: VSPtr, VSOffset and VSBufSize ("must be initialised with the length of
    the buffer provided") `read`, VSLength `write`, VSCCSID `update` (the pages do not say
    whether the call reads the caller's or returns its own), and the whole MQCHARV `update`. So
    `MOVE 100 TO MQOD-RESOBJECTSTRING-VSBUFSIZE` reaches the MQOPEN.
  - ObjectName and ObjectQMgrName are input/output on MQOPEN "when ObjectName is the name of a
    model queue". The source does not tell that, so on MQOPEN they are `update`; on MQPUT1
    `read`.
  - `mq_version`: the field table says "The remaining fields are ignored if Version is less than"
    2 (from RecsPresent), 3 (from AlternateSecurityId) and 4 (from ObjectString). The edge of such
    a field has `mq_version`, the least Version at which the call uses it; a version-1 MQOD ends
    at byte 168. The value of the Version field is data, which the graph does not follow, so the
    edge is there and says when it holds; a field of version 1 has no `mq_version`.
  - `implicit: true`: the CALL names the argument, not the items in it, as for the other
    implicit uses. The edge of the argument itself is not implicit.
  - `REACHES` follows the fields the call reads: the MOVE to ObjectName reaches the MQOPEN under
    ObjectName. The writes of the call are those of the argument as a whole.
  - Not told apart: an item across two fields, such as the group of all.
- The option structures of seven calls are split in the same way, from their COBOL declaration
  and field details (IBM MQ 9.4 Developing Applications Reference):

  | Parameter (call) | Structure, page | Fields told apart | Not told apart, and why |
  |---|---|---|---|
  | ControlOpts (MQCTL) | MQCTLO q095800_, pp. 291-294 | StrucId, Version, Options (input) | Reserved ("The value must be zero"), ConnectionArea ("an input and output field to the callback function", not to MQCTL) |
  | DltMsgHOpts (MQDLTMH) | MQDMHO q096320_, pp. 310-312 | StrucId, Version, Options (input) | none |
  | DltPropOpts (MQDLTMP) | MQDMPO q096430_, pp. 312-315 | StrucId, Version, Options (input) | none |
  | InqPropOpts (MQINQMP) | MQIMPO q097210_, pp. 367-376 | StrucId, Version, Options, RequestedEncoding, RequestedCCSID (input; the last two as Options speaks of their "input value", p. 371), ReturnedEncoding, ReturnedCCSID (output) | from Reserved1 on, as the COBOL declaration (p. 368) gives Reserved1 no PICTURE, ReturnedName three of the five MQCHARV fields and TypeString (MQCHAR8) PIC S9(9) BINARY |
  | SetPropOpts (MQSETMP) | MQSMPO q100270_, pp. 555-559 | StrucId, Version, Options, ValueEncoding, ValueCCSID (input) | none |
  | Stat (MQSTAT) | MQSTS q100520_, pp. 562-571 | StrucId, Version (input), the others (output); ObjectString, SubName (MQCHARV), OpenOptions, SubOptions with `mq_version` 2 | none |
  | SubRqOpts (MQSUBRQ) | MQSRO q100400_, pp. 559-561 | StrucId, Version, Options (input; Options inferred from "One of the following options must be specified"), NumPubs (output) | none |

  - The other structures passed to calls (MQMD, MQPMO, MQGMO, MQCNO, MQSD, MQBO, MQCBD, MQPD and
    the others) are not split: their fields are not in these tables.
- A program of the project with the name of a call is the target of `CALLS`, as for the other
  routines. Only `CALLS` changes: each unit is analysed without the rest of the project, so the
  statement still has `mqi`, and `USES` and `REACHES` still follow the directions of the MQI.

## Storage rules not known

Where the storage rules of the dialect at its version are not known, the graph tells no offsets, lengths or group sizes, and each program says why. `cobaltite layout` and `run` refuse such a version, and the hover of the language server shows no offsets there either.

- Which versions: those without `checked` in `releases/*.toml`, whose pages were not read, such as `dialect = "MF:VC-3.0"`. The rules of a version do not simply carry over: up to 2.2 Update 1 of Micro Focus COMP-X has 8 bytes without `INTLEVEL"4"`, later 16 (HRLHLHCLANU943). `rules` in `cobaltite.toml`, or another dialect, gives the storage rules ([dialect-versions.md](../../dialects/dialect-versions.md)).
- `Program`: `storage_unknown`, the reason as text, as in "The storage rules of ... are not known ... known to hold only at MF:VC-2.1, MF:VC-2.2, ...". Not written where the rules are known.
- `DataItem`: no `offset`, `length`, `offset_varies` or `assumed`; `unknown: ["storage-rules"]` instead. Name, level, picture, usage, OCCURS, REDEFINES and the edges stay.
- Method ids: a group parameter is `G?`, not `G<bytes>`: `show(G?)` at MF:VC-3.0 where MF:VC-11.0 has `show(G5)`.
- Overloads that differ only in the size of a group then have the same signature, and the second in the source is `show(G?)~2` ([Names of programs](#names-of-programs)). Their ids then depend on the order of the methods: moving one swaps them. An indexer that keys on these ids should not take such an id as the same method after a reorder.
- Once the rules are known, by `rules` or by a Cobaltite which knows them for the version (Micro Focus 2.1 to 2.3 Update 2 and 8.0 to 12.0), `show(G?)` is `show(G5)`, and the ids of all in that method change with it. With a base of the same format `analyze --base` has the unit in `changed` and deletes it whole; a base of an older format is refused, and the whole graph is made anew ([units.md](units.md)). Either way nothing old stays in the graph. What you keep outside by such an id has to be made anew.

## Data of other classes

[MF] A class which inherits or extends `WITH DATA` has the items of the other class too, as the Checker inserts them (HRLHLHOOXT02; 11.3.2.1 of "OO Programming with Object COBOL" of Server Express 2.0). The other class is looked for in the programs of the project ([oo-micro-focus.md](../../dialects/compatibility/oo-micro-focus.md#with-data)).

- Each such item is a `DataItem` of the class, `data:SAVINGS/...`, with the `unit` of the class; its `file` and `line` are in the source of the other class. What the methods do with it has the edges of any item.
- Where the data is not known, `warnings` of the unit in the manifest has `check.objects.inherited-data`, as in `check --json`: names of that data then have no edges.

## Unknown

What the analysis cannot know is said so, never guessed.

- A vertex whose target or object is not known has `unknown`, a list of reasons; on a `Statement`,
  except `assign` which is on the `FileDescription`:
  - `call-target`: CALL of a data item, or of a literal whose name is not known: `c""`, hexadecimal digits which are no ASCII (`X"E2E4C2"`), and
    `X"535542"` with CHARSET"EBCDIC";
  - `assign`: ASSIGN to a data item, or in another way which does not tell the name ([Between programs](#between-programs));
  - `sql-dynamic`: PREPARE or EXECUTE IMMEDIATE whose text is a host variable or an expression
    (a literal string is analyzed as static SQL);
  - `sql-text`: something in the SQL statement, or in the literal string of PREPARE or EXECUTE IMMEDIATE, or all of it, is not read by the grammar, so a table or column in it may be
    missing. The edges of the rest are there;
  - `sql-name`: the text does not tell which table a column is of, or which table is changed. The edges of the
    other names are there;
  - `cics-dynamic`: PROGRAM, CHANNEL, CONTAINER or TRANSID names that are data items;
  - `abend`: HANDLE ABEND LABEL. A program check at any statement goes to the label, and only commands of CICS have an edge to it;
  - `abend-program`: HANDLE ABEND PROGRAM. That program gets control when the task ends abnormally, at any statement; there is no edge to it.
    Also HANDLE ABEND RESET, if control can come to it from the start of the program without a HANDLE ABEND with LABEL or PROGRAM before it, or with
    a PUSH or POP HANDLE anywhere in the program: in the program which HANDLE ABEND PROGRAM of another one names, the next abend enters this program
    again, with the COMMAREA as it left it (SC34-7401-00, p. 372);
  - `handle-label`: a HANDLE names a paragraph or section which the program does not have, as when its copybook is missing: no edge goes there;
  - `handle-condition`: HANDLE or IGNORE CONDITION names a condition which no command of the reference has. Each command after it
    without RESP or NOHANDLE has an edge to its label;
  - `option`: FDCLEAR of Micro Focus is refused, as with `"2"`, `"3"` or between the SELECT statements: the WRITE, with `"2"` the
    OPEN too, may clear the record area. Both values reach the read;
  - `pointer`: a Micro Focus dereference whose storage is not known, as `DATA(1:4) AT P1` of a pointer without a type, or a
    TYPEDEF of the containing program. The pointer is `read`; there is no edge to what is there;
  - `alter`: ALTER of a procedure that is not known;
  - `file`: an input-output statement, SORT, MERGE, GENERATE or TERMINATE that names a file, a record or a report which is
    not declared, as when its copybook is missing, or a record name which more than one file has. Its `READS`, `WRITES`,
    `declarative` edges and the `USES` of the items of that file are missing;
  - `use-global`: an input-output statement of a contained program that a USE GLOBAL procedure of a program around it can handle
    (HRLHLHPDFC0C): it has no `declarative` edge to it, and no `REACHES` goes through it;
  - `use-reporting`: a GENERATE or TERMINATE that performs a USE BEFORE REPORTING procedure (HRLHLHRWRI11): it has no edge to it, and no
    `REACHES` goes through it;
  - `not-found`: a CALL whose program is not in the project, or is contained in another one where this CALL cannot name it;
  - `form`: a place of a name in a statement for which nobody has decided what the statement does with it, text which the grammar skipped with a word or a number, or `WRITE FILE` and `REWRITE FILE` whose record the name of the file does not tell, where the dialect has the phrase (GnuCOBOL among them). The `USES` of what the statement does decide are there, and the name has `any`; not inside of EXEC SQL, CICS and HTML, whose reasons are their own; `INVOKE ... USING A NAMED B` of Hitachi has no `form`: NAMED is taken for the name of an item, which `check` says is not defined, and B for one more argument, passed as A is.
  - `parameter`: a CALL that passes an item to a parameter which is a name not defined, an item of a program around it, or an item of the program called which is not of level 01 or 77, or has an item after
    RETURNING or GIVING for that of the header which is no record of the LINKAGE SECTION of the program called (an item of its WORKING-STORAGE
    or FILE SECTION, or one which is not of level 01 or 77). A formal parameter of level 01 or 77 in the WORKING-STORAGE or FILE SECTION is a copy and has `PASSES` one way, no `parameter`. Also a CALL with an item after RETURNING or GIVING or an item as argument of
    a program whose header is a COPY of a missing copybook, and one with an item after RETURNING or GIVING of which it is not known what it
    gets ([Between programs](#between-programs)). What is done with the item is not known, and there is no `PASSES`;
  - `user-function`: a statement that refers to a function of the user (`FUNCTION-ID`, Micro Focus): it has no edge to the function, and
    what the function does with its arguments is not told;
  - `address`: SET ADDRESS OF an item to an address which is not known, a CALL or INVOKE which passes ADDRESS OF an item BY
    REFERENCE, or an EXEC CICS which gives it one: which item is written and read by its name after that is not told ([Data flow](#data-flow)). In Pro\*COBOL also a statement
    with an SQLDA, and one with REF, or a descriptor that can have it, whose name is in an item; for Db2 and OpenESQL OPEN, FETCH and EXECUTE with an SQLDA;
  - `oraca-text`: with ORACA=YES, a statement as OPEN, CLOSE or ROLLBACK, of which no page tells whether the ORACA gets its text (8-20);
  - `alias`: a CALL which passes a GLOBAL or EXTERNAL item to a program that also uses it by its own name, or a CALL or INVOKE
    which passes one storage at two places: something can be written by one name and read by the other, which `REACHES` does not
    have ([Data flow](#data-flow));
  - `inherited-data`: a name in a class with WITH DATA whose data is not known, as when the source of the other class is not
    in the project: the name may be in that data, and the statement has no `USES` and `REACHES` for it;
  - `member`: a name of a class after `TYPE C::` or `C::` (Micro Focus) which is no STATIC item, constant, method or property that
    is found: it may be an item of a class elsewhere, and the statement has no `USES` for it;
  - `return-code`: a statement after which it is not known what RETURN-CODE has, also in a program which does not name it: a CALL of a
    routine of the Micro Focus library which Cobaltite does not have, of SQLLIB ("unpredictable", Pro*COBOL Programmer's Guide 10.2,
    A-2), of OpenTP1, DL/I or IBM MQ, and an EXEC SQL in a program for IBM. Both the value before the statement and one of the statement
    reach a read ([Data flow](#data-flow));
  - `linkage-memory` (Micro Focus): the statement can use bytes which no name of its program tells. It is at
    - a statement with a part of an item of the LINKAGE SECTION which can go beyond the item, as `L(1:N)`;
    - a statement which gives away the storage of an item, and each other item of that storage, before it and behind it, but not one which shares a byte with it. Storage is given away by an argument by reference of `CALL`, `INVOKE`, `PERFORM` of a section or a user function, by the item after `RETURNING`, by the `COMMAREA` of LINK and XCTL, by `INVOKE A AS C` (A), and by `ADDRESS OF` an item, unless the address is only compared, or the item gets or loses its address (`SET ADDRESS OF L TO P`, GETMAIN, FREEMAIN). This only if something in the project can leave an item: such a part, a `CALL` of a program which is not in the project, which is in another program where this `CALL` cannot name it, or whose name is not known, an `INVOKE`, or a user function. Which items are reached is not told, only that they can be;
  - `mq-arguments`: a CALL of IBM MQ whose arguments are not as the parameters of its page;
  - `subscript`: Micro Focus with `NOBOUND` and `NOBOUNDOPT`, and a subscript which is not a literal: it can lead outside its table, to
    another item of the record. `check` and `lint` tell nothing of the values of the items of such a record. With other settings each subscript is
    taken to be in its own range, also in a table in another one, where `BOUND` looks only at the whole table.
  The edges of what is not known are left out, except for `mq-arguments` and `subscript`: the arguments keep
  the `USES` (`update`) and `REACHES` of any CALL BY REFERENCE, and the item with the subscript has its own.
- A `Program` with options which are refused has `refused_options`, the text of `check` for each: the graph is without what they
  would change, such as the length of an item. Those before an earlier program of the source are there too.
- A `DataItem` has `unknown: ["register"]` for a special register of which it is not known whether contained programs share it, or what writes it, and for
  the queues of a CD FOR INITIAL ([Data flow](#data-flow)).
- A `DataItem` whose place in its record cannot be told has `unknown: ["layout"]` and no `offset`
  or `length`.
- A `DataItem` with `STATIC` (Micro Focus) has `unknown: ["static"]` where each object or each call has a copy of its own: whether they share one with this
  word no page tells ([UDT065](../../unspecified-behaviour.md#registered-points)), so a `REACHES` from one to the next can be missing.
- A `DataItem` of level 01 or 77 has `unknown: ["external"]` if it is EXTERNAL, a record of a file with EXTERNAL, or data of a class
  or an object which other classes can use: programs of
  other source files can write and read it, and `REACHES` does not have that ([Data flow](#data-flow)).
- A `Program` has `unknown: ["next-call"]` if what one call of it leaves would reach a read in the next one, and the source does not
  tell whether there is a next one ([Data flow](#data-flow)).
- The `Program` of a property (PROPERTY-ID) has the statements after GETTER and SETTER: each of the two is entered on its own,
  whenever the property is accessed.
- A called program that is in no unit is a `Program` with `found: false`, unless it is a routine of
  the run-time system (`Routine`).
- A program whose analysis failed has `analysed: false` and the reason in the manifest. Its vertices
  are only those which parsing gave; it has no `FLOWS_TO`, `USES` or `REACHES` edges.
- A copybook that was not found has `found: false`; the reason is in `warnings` of its unit in the manifest ([Units](units.md#units-keys-and-the-manifest)).

## A graph written by an older version

**A base layer of an older format is refused, so write a new one with `analyze -o` and load it anew.** The same sources give another graph where they have what this table names (tested by the cases of `apps/cobaltite-cli/tests/graph/cases` and `apps/cobaltite-cli/tests/graph_warnings.rs`).

### Format 30: which program copies which book

**The graph has every statement which copies a book, not only `COPY` in a program.** Write a new base layer with `analyze -o`; upper layers then work as before, and `delete.jsonl` names no `COPIES`, as an edge goes with the unit of its program.

| In the source | Older graph | Graph of format 30 |
| --- | --- | --- |
| `EXEC SQL INCLUDE`, `-INC` (LIBRARIAN), `++INCLUDE` (PANVALET), also of `SQLCA`, `ORACA` and `SQLDA` | nothing told | a `Copybook` vertex, and a `COPIES` edge with `form` |
| `COPY` in a program | `COPIES` without `form` | `COPIES` with `form` `COPY` |
| each of them before the first program, between two programs or behind the last, its book found or missing | nothing told, or an edge from the program which the parser took the statement into | `COPIES` with `outside: true` |
| one whose book is missing, in EXEC SQL, in EXEC CICS or in text which is not understood, as `88 X COPY M.` | the warning in the manifest alone | `COPIES` to a `Copybook` with `found: false` |
| one behind the place where the source could not be read, or in a source without a program | nothing told | an entry in [`unplaced_copies`](units.md#copies-without-an-edge) of the unit |
| a book which copies another one, copied twice in a program | two edges with one id, which the unique index of ArcadeDB refuses | an id for each |
| a second statement of a program for one book is told now | `COPIES` in the id | `COPIES[file:line:column]` |

- The `COPY` statements alone are the edges with `form = 'COPY'`. Pro\*COBOL reads the text of an INCLUDE and not that of a COPY (Programmer's Guide 26, 2.2.8, GUID-0499C071), so a host variable counts in one and not in the other.
- `outside: true` is no text of the program at the start of the edge. A missing book outside every program can give a `Program` of its own, `PROGRAM`, without a heading, which has no such edge if the source has another program; the next program can stand in it, with the id `program:PROGRAM/PB`. It goes when the book is found.
- Read `file`, `line` and `copy` from the properties, not from the id. Where two statements of a program for one book have the same `file:line:column`, as those of a book copied twice, the id has the statements which copied them in before it: `COPIES[src/P.cbl:5:12>copy/NEST.cpy:1:12]`.
- Before you conclude that no program copies a book, look at `unplaced_copies` too: with the edges it has every such statement of the sources.
- Level 1 of LIBRARIAN and PANVALET ignores its statements (HRCDRHCDIR8W, HRCDRHCDIR93): they are not in the graph. `COPY RESOURCE` of ACUCOBOL-GT and the BASIS statement copy no text and are not there either.
- With `expand = false` no book is looked for: each statement has `found: false`, also one which level 1 ignores. A `COPY` in a comment-entry is text for most dialects and has no edge ([which](../../using/copybooks.md#a-copy-in-a-comment-entry)).

### Format 30: the storage rules of Micro Focus 8.0 to 10.0, and flags 128 of `CBL_READ_FILE`

**Two other changes give another graph of format 30 from the same sources.** Write a new base layer with `analyze -o` once, which covers these and the edges of copied books above; what you keep outside the graph by the id of a method or an edge which changes has to be made anew.

- **`MF:VC-8.0`, `MF:VC-9.0` and `MF:VC-10.0` have their storage rules** (levels 22 and 23 too): each `DataItem` has `offset` and `length` instead of `unknown: ["storage-rules"]`, and a method with a group parameter has its size in the id, as `show(G5)` instead of `show(G?)` ([Storage rules not known](#storage-rules-not-known)).
- **`CALL "CBL_READ_FILE"` with the literal `X"80"` for flags has no `USES` edge** from the `CALL` to the buffer, nor to a parameter which passes it on ([byte-stream files](../../using/library-routines.md#byte-stream-files)). With other flags, or flags in an item or a level-78 constant, the edge stays.

### Format 29 and before

The rows on `form` of `unknown` and the answers which changed are new with format 29.

Format 29 adds `form` to the words of `unknown`. An indexer writes a new base layer with `analyze -o`, loads it anew, and takes a name in a statement with `form` as one of which it is not known what is done with it (`any`).

| In the source | Older graph | Graph of format 29 |
| --- | --- | --- |
| a place of a name without an answer (`START ... INDICATORS`, ON EXCEPTION of INVOKE and of START of a thread, REPLY A of Hitachi, PIC ... DEPENDING ON and LOCALE SIZE, ACCEPT ... FROM WINDOW, SET FIELD and SET ... WITH of Hitachi, SERVICE RELOAD, DISPLAY MESSAGE BOX, SORT of a table with USING, a name behind a parameter of a copybook which was not replaced, ON EXCEPTION behind the FROM forms of ACCEPT, CURSOR, PROMPT, BEFORE TIME, TIME-OUT and FIRST FIELD of DISPLAY, STARTING, ROLLING and TERMINAL of START), and text the grammar skips | `any`, or nothing told | `form` in `unknown` of the statement; `any` for the name |
| `ACCEPT A FROM B` with B an item | `write` | `read` |
| `DISPLAY A UPON B` with B an item | `any` | `read` |
| `ACCEPT ... ON EXCEPTION M` | `read` | `write` |
| `ACCEPT ... CURSOR M` | `read` | `update` |
| `SET N TO LENGTH OF A` | no `USES` of A | `length` of A |
| `JSON PARSE ... SUPPRESS X` | `write` | no `USES` of X; the group keeps its write, and a MOVE before reaches a read behind |
| `ENTER "f" OF B`, `CALL N "S"`, `ENTRY N "E1"`, `CALL "S" OF B`, `EXHIBIT A UPON B`, `REPLY A UPON B`, `GENERATE N` | `write` or `any` | no `USES` of the name |
| `SET LENGTH OF ...` and `SET SIZE OF ... TO` on an item with DYNAMIC LENGTH | `read` or `length`, and `write` | `update` |
| `CALL ... BY VALUE LENGTH OF (A)` | `read` | `length` |
| `WRITE FILE F FROM A` and `REWRITE FILE F FROM A` where the dialect has the phrase (GnuCOBOL among them) | `r:A` and nothing told | `form` in `unknown`: the record of the file is not found; `r:A` |
| `PERFORM Q-S (N + 1)`, and A in `FUNCTION UPPER-CASE(A)` as an argument of PERFORM and ENTER | `any` | `read` |
| `RECEIVE ... BEFORE TIME N` (ACUCOBOL-GT) | `any` | `read` |
| `WAIT ... STATUS N` (ACUCOBOL-GT) | `any` | `write` |

The three rows on what a program gives back, the row on a name in an item and the rows on calls by an item are new with format 28, the one on `parameter` with format 27, the one on `CASE` with format 26, the others with format 25.

| In the source | Older graph | Graph of format 28 |
| --- | --- | --- |
| `L(1:N)` of a LINKAGE item which can go beyond it (Micro Focus) | nothing told | `linkage-memory` in `unknown` of the statement |
| an item given to a `CALL`, a method, a section by reference or a user function, or its `ADDRESS OF`, with other items in its storage, if something in the project can leave an item (Micro Focus) | nothing told | `linkage-memory` in `unknown` of the statement and of the other items |
| a reference to a function of the user, `FUNCTION-ID` (Micro Focus) | nothing told | `user-function` in `unknown` of the statement, and its arguments by reference are `update` |
| `INVOKE A AS C "m"`, A no object reference (Micro Focus) | `read` | `update`; `alias` in `unknown` if A is an argument or the item of RETURNING too |
| `CASE`, or files of two dialects, and a `CALL` of a program or an `ENTRY` in other letters (Micro Focus) | `CALLS` and `PASSES` to it | none, and `not-found`; of `"sub"` and `"SUB"` only the one which the run calls |
| an item after RETURNING or GIVING of a header, which is no record of the LINKAGE SECTION of the program called | no `PASSES`, and nothing told | `parameter` in `unknown` of the CALL |
| `CALL ... RETURNING` or `GIVING`, between two programs of dialects which do it in different ways, and Micro Focus where the two sides do not agree | no `PASSES` of the item, and nothing told | `parameter` in `unknown` of the CALL ([Between programs](#between-programs)) |
| a parameter, or an item after RETURNING or GIVING of a header, which is no item of level 01 or 77 of the program called | no `PASSES`, and nothing told | `parameter` in `unknown` of the CALL |
| `CASE`, and a `CALL` of an item with the name in other letters, or in two spellings (Micro Focus) | `CALLS` and `PASSES` to each program of the name in any letters | to the program with the letters of the item, else `not-found`; of `"sub"` and `"SUB"` in the item to each |

| In the source | Dialects | Older graph | Graph of format 28 |
| --- | --- | --- | --- |
| RETURNING or GIVING on both sides | IBM, Fujitsu, Hitachi; ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | no `PASSES` of the item, nothing told | from the program to the CALL |
| the same | RM/COBOL | the same | both ways |
| the same | GnuCOBOL, the standard of 1985 | the same | no `PASSES`, `parameter` |
| the same | ILE COBOL, and ISO:2002, ISO:2014, ISO:2023, with the rules of Micro Focus | both ways | from the program to the CALL only |
| the same | ACUCOBOL-GT, NonStop COBOL, with the rules of Micro Focus | both ways | none, `parameter` |
| a CALL with the phrase, a header without it | IBM, Fujitsu, Hitachi, GnuCOBOL, the standard of 1985, and ILE, ACUCOBOL-GT, NonStop COBOL with the rules of Micro Focus, and ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | no `PASSES` of the item, nothing told | the same, and `parameter` |
| the same | Micro Focus, RM/COBOL | the same | the same |
| a CALL with RETURNING of an ENTRY with RETURNING | Micro Focus | the same | the same, and `parameter` |
| an item of WORKING-STORAGE after RETURNING of the header, a CALL with RETURNING | all | no `PASSES` of it, nothing told | the same, and `parameter` |
| a header which is a COPY of a missing copybook, a CALL with an item | all | no `PASSES`, nothing told | the same, and `parameter` |
| a header with `GIVING Q` alone, `CALL "SUB" USING A` | RM/COBOL, IBM, GnuCOBOL, Fujitsu, Hitachi, the standard of 1985, and ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | `PASSES` between Q and A; `check`: "SUB uses 4 bytes of Q, but A has only 1 byte", status 1 | none; CAL002, a remark, status 0 |
| a header with `GIVING Q` alone, `CALL "SUB" GIVING R` or `CALL "SUB"` | the same | `check`: "SUB uses its parameter Q, which is not given", status 1 | `check` says nothing, status 0; for `CALL "SUB" GIVING R` the PASSES follow the rows above and `parameter` for GnuCOBOL and the standard of 1985; for `CALL "SUB"` nothing told in the graph |
| a header with RETURNING alone, an item of WORKING-STORAGE kept from call to call | RM/COBOL, IBM, GnuCOBOL, Fujitsu, Hitachi, the standard of 1985, and ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | `next-call` | the edges from one call to the next |
| a header with GIVING alone, the same | all | the edges | the edges |
| a header with RETURNING, or with USING and GIVING; GOBACK, EXIT PROGRAM | RM/COBOL, GnuCOBOL, the standard of 1985, and those with the rules of Micro Focus or of IBM | no read of RETURN-CODE | a read, and `REACHES` to it |
| a header with RETURNING or GIVING; the same | ACUCOBOL-GT, NonStop COBOL, with the rules of Micro Focus | no read | a read |
| a header with `GIVING Q` alone; the same | IBM, Fujitsu, Hitachi, ILE and ISO:2002, ISO:2014, ISO:2023 with the rules of IBM | a read, and `REACHES` to it | none |
| a header with `GIVING Q` alone; the same | RM/COBOL, GnuCOBOL | a read | a read |
| a header with `GIVING Q` alone; the same | the standard of 1985, and RM/COBOL, GnuCOBOL, ACUCOBOL-GT, NonStop COBOL with the rules of Micro Focus | no read | a read |
| a program which names no RETURN-CODE, a CALL which may set it, GOBACK or the end | RM/COBOL, GnuCOBOL, the standard of 1985, and ACUCOBOL-GT, NonStop COBOL with rules IBM, with a header with RETURNING Q | `hands_on_return_code` false | true |
| the same | IBM, Fujitsu, Hitachi, ISO:2002, ISO:2014, ISO:2023, and ILE with rules IBM, with a header with GIVING Q | true | false |
| the same | RM/COBOL, GnuCOBOL, the standard of 1985 with a header with GIVING Q; ACUCOBOL-GT, NonStop COBOL with rules IBM with a header with GIVING Q | true | true |

NonStop COBOL and the standard of 1985 have no GOBACK: for them the lines on it hold for EXIT PROGRAM. GnuCOBOL takes RETURNING in a header, but no GIVING ("syntax error, unexpected GIVING", cobc 3.2): Cobaltite reads it, and the lines for GnuCOBOL with a header with GIVING are of a source which cobc refuses.

The older graph read the values of the rules standing in, not those of the source. With `dialect = "ibm"` and `rules = ["MF"]` the source is Micro Focus (the rules give the syntax when `syntax` is not set); with `syntax = "IBM"` and `rules = ["MF"]` the source is IBM and the rules of Micro Focus stand in, so the older graph took the MF line and the graph of format 28 gives one `PASSES` from the program to the CALL, `parameter` for a CALL with the phrase and a header without it, Q to R for `CALL "SUB" GIVING R`, CAL002 status 0 for `GIVING Q` alone, no `next-call`, and no read of RETURN-CODE at GOBACK. With the rules of IBM standing in for ACUCOBOL-GT or NonStop COBOL the older graph took the IBM line and the graph of format 28 gives none with `parameter` for both sides, CAL002 status 0, check says nothing, status 0, and `parameter` for `CALL "SUB" GIVING R`, no `next-call`, and a read of RETURN-CODE at GOBACK with every header. ISO:2002, ISO:2014 and ISO:2023 are read with the rules of IBM (one `PASSES`, CAL002 status 0, no read at GOBACK for `GIVING Q` alone, no next-call); in the older graph `GIVING Q` alone at GOBACK was read for GnuCOBOL and was not read for the standard of 1985; now both read it. A Micro Focus source with the rules of another dialect and `syntax = "MF"` took the rules' line in the older graph; the graph of format 28 has Storage but no `returning`, so result items give `parameter`, `GIVING Q` alone gives CAL002 status 0, `CALL "SUB" GIVING R` gives `parameter` with check status 0, a header with RETURNING has no next-call, and GOBACK with `GIVING Q` alone reads no RETURN-CODE.

The number of the format does not rise when a result is corrected ([Units](units.md#units-keys-and-the-manifest)). So two graphs of format 30 can differ too, by the version of Cobaltite which wrote them; the key of each unit has that version, so an upper layer has the changed units.

| In the source | Older version of Cobaltite | Now |
| --- | --- | --- |
| an SQLDA in EXEC SQL of Db2 or OpenESQL | `any`, or no `USES` without a colon | `update` for DESCRIBE and PREPARE, `read` and `address` in `unknown` for OPEN, FETCH and EXECUTE, also without a colon |
| `EXECUTE ... USING :A` of OpenESQL | `read` | `update` where the text can give a value: a call with `OUT`, `OUTPUT`, `INOUT` or `? =`, or a text which is not a literal ([above](#data-flow)) |
| `SELECT`, `FETCH` or `RETURNING` with INTO a locator or an SQL-ROWID (Pro\*COBOL) | `write` | `update` |
| `ACCEPT X AT 0101` without UPDATE, SECURE and NO-ECHO, and each other such ACCEPT of an item from the screen (Micro Focus) | `write` | `write`, and `read` with `implicit`, and its `REACHES`; `next-call` of the program where a call before can have left the value |
| `FUNCTION SUM(T(ALL))`, T with DEPENDING ON, and T without its last subscript in JSON GENERATE and JSON PARSE (Micro Focus) | no `USES` of the item which counts | `read` with `implicit`, and its `REACHES` |
| an item behind a table with DEPENDING ON, with ODOSLIDE (Micro Focus), for IBM and Hitachi COBOL2002, and where the rules of Cobaltite do not tell yet whether it moves (Fujitsu, RM/COBOL, the standard of 1985, GnuCOBOL) | no `USES` of the item which counts | `read` with `implicit`, and its `REACHES` |
| the same item, where the number changes between a write and a read | no `REACHES` from what was written to its bytes by another name, and a later write to it ended an earlier one at another place | `REACHES` from what is in its bytes then ([Data flow](#data-flow)) |
| an element of a table whose elements have such a table, as `C(2 1)`, beside another description of the record, also where the number never changes | the bytes with the greatest numbers: no `REACHES` to an item at its real place, and a write of it ended an earlier one at the other place | `REACHES` to each item where it can be, and it ends none by its place |
| such an item, GLOBAL or EXTERNAL, written twice, if the number changes anywhere in the file, or is EXTERNAL | only the later write reaches a read | both do |
| [debugging lines](../../using/other-results.md#debugging-lines), `D` in column 7, of a program `WITH DEBUGGING MODE` (not Hitachi) | comments: nothing of them is in the graph | as every other line. The statements behind them in the paragraph have higher numbers `#n`, so other ids |
| `ACCEPT F1 AT P1`, P1 a pointer, with CRT STATUS (Micro Focus) | CRT STATUS is written | it is not |
| HANDLE ABEND RESET in a program which can be the exit program of another one | nothing told | `abend-program` in `unknown` |
| `CALL "INN"` where another program contains INN, and the caller cannot name it | `CALLS` and `PASSES` to the contained INN, `ambiguous` beside a separate INN or an `ENTRY "INN"`; a routine of the library with that name is hidden | never to the contained one: to the separate INN, else to the program with `ENTRY "INN"`, else to the `Routine` of that name, as `CBL_TOUPPER`; where there is none of these, `not-found` in `unknown`, and a `Program` INN with `found: false` |
| `CALL "INN"` in a program which contains INN, with a separate INN or an `ENTRY "INN"` elsewhere | `CALLS` and `PASSES` to each, `ambiguous` | only to the contained one |
| `CALL "INN"` with a separate program INN and an `ENTRY "INN"` in another program (Micro Focus) | `CALLS` and `PASSES` to both, `ambiguous` | only to the program INN |
| `CALL "OLD"` with two programs of the `PROGRAM-ID` OLD, in `OLD.cbl` and `NEW.cbl` (Micro Focus) | `CALLS` and `PASSES` to both, `ambiguous` | only to the program in `OLD.cbl` |
| a program whose literal in `PROGRAM-ID` has a space at its end, as `"INN "`, and `CALL "INN"` | the space is in `entries`, and the CALL has no `CALLS` to it, but `not-found` | `entries` has `INN`, and `CALLS` leads to it, as the run calls it ([calls of contained programs](../../using/contained-calls.md)) |
| `CALL` of an item which gets `MOVE "B" TO I (4:1)`, a part of one place | `CALLS` to a program B | `CALLS` to the programs whose names the item has with the part, as SUBA and SUBB |
| `CALL` of an item which gets parts of two places, or of a group with a prefix and a suffix which both change, also with `VALUE SPACES` | `CALLS` to each program whose name can be put together | no `CALLS`; `call-target` in `unknown` of the statement |
| `CALL` of an item which redefines one with a `VALUE` | no `CALLS` to the program of that `VALUE` | `CALLS` to it too |
| `CALL` of a name in small letters in a table which redefines its values, `NOCASE` (Micro Focus), IBM, GnuCOBOL | `not-found` in `unknown` | `CALLS` to the program of that name in any letters |
| Text of `EXEC SQL INCLUDE`, `-INC` or `++INCLUDE` | No `copy`, that of a `COPY` of the same file before it, or not the statements around it | `copy` with every statement which copied it in |
| `CALL` of a program or an `ENTRY` in other letters (Micro Focus), with `platform = "unix"` in the rules, from level 16 and with `MF` alone, without `CASE` or `NOCASE` | `CALLS` and `PASSES` to it | none, and `not-found`, as `CASE` is [the default there](../../using/program-names.md#the-default-on-unix) |


Format 24 has `***` for the passwords of the statements of Oracle ([Passwords](#passwords)), and the differences of the second table below.

| In the source | Graph of format 22 | Graph of format 23 |
| --- | --- | --- |
| `EXECUTE ... USING :A` of Pro*COBOL | `read` | `update`, unless the prepared text only reads it |
| data of a class or an object | no `REACHES` from one method to another | `REACHES`; `external` in `unknown` of what other classes can use |
| WITH DATA with a digit in the name of a class | the inherited data missing, or that of another class | the data of the class named; `inherited-data` in `unknown` where it is not known |
| statements after GETTER or SETTER | missing | in the graph, with an entry for each |
| `SELF::N`, an item of the object | no `USES` | `USES` and `REACHES` of N |
| `T(1)::E(2)`, `SET OB::P TO 5` | `USES` of T as of E; OB written | only E; OB read |
| a column of JSON_TABLE with a digit in its name | `READS` of a column of another table | none |
| one storage passed at two places, as `USING A A` | nothing told | `alias` in `unknown` |
| an argument in the parentheses after a method, `OB::M(A)` (Micro Focus) | `read` | `update`, unless BY VALUE, BY CONTENT or an expression |
| `C::N`, `N OF C`, `TYPE C::N`: a `STATIC` item of the class C, in it or elsewhere in its file (Micro Focus) | no `USES` | `USES` and `REACHES` of N; `member` in `unknown` where N is not found, is private or C is in another file |
| a `VALUETYPE-ID` (Micro Focus) | `program:PROGRAM` | the id has its name |
| an `OPERATOR-ID` (Micro Focus) | its statements belong to the class | a `Program` of its own, contained in the class, with its statements and data |
| an EXEC CICS which gives an item an address, as `GETMAIN SET(ADDRESS OF LK)` | nothing told | `address` in `unknown` |
| HANDLE CONDITION, AID or ABEND with a label | the way to the label starts at the HANDLE | it starts at each command which can fail so while the HANDLE may be active; `abend`, `abend-program`, `handle-label` or `handle-condition` in `unknown` where a way is not known |
| XML PARSE with a processing procedure | no way back for the next event | `loop` from its end to the XML PARSE, and the `REACHES` through it |
| `P1::X`, `X AT P1`, `DATA AT P1`: a dereference (Micro Focus) | no `read` of the pointer; P1 written by `MOVE 'X' TO DATA(1:4) AT P1` | the pointer is `read`; `pointer` in `unknown` where the storage is not known |
| WRITE with FDCLEAR or DIALECT"ENTCOBOL" (Micro Focus) | the record is only read | every 01 record of the file is written too; `option` in `unknown` where FDCLEAR is refused |
| an option which `check` refuses | nothing told | `refused_options` of the `Program` |
| a file which cannot be parsed to its end | the programs before the place, without a word | the same programs; the unit in the manifest has the error and `incomplete` ([Incomplete units](units.md#incomplete-units)); a copybook which cannot be read alone has information in place of the error, and `incomplete` |
| a program in which the error is | as if it were whole | `cut: true`, and in `cut` of the unit; an upper layer keeps the whole one of its base |
| what the parser warns of, such as a line which is not supported | only `check` tells it | in `warnings` of the unit too |
| `CALL` of a routine of the compiler's library which Cobaltite does not have, as `PC_PRINT_FILE` or `X"91"` | a `Program` with `found: false`, and `not-found` in `unknown` of the statement; nothing for a number | a `Routine` with its page, and `CALLS` |
| `CALL` of a routine which Cobaltite executes, as `CBL_TOUPPER` or `X"F4"` | the same as above, and `USES` with `update` for each argument `BY REFERENCE` | a `Routine` with `executed: true`; `USES` has `read`, `write` or `update` as the page of the routine tells, and `REACHES` follows it. A program of the name in another file is not looked at for `USES` |
| `CALL` of a hexadecimal literal | no program | the program or routine it names |
| `STATIC` on an item of which each object or call has a copy (Micro Focus) | nothing told | `static` in `unknown` |
| the `PROCEDURE DIVISION` of a class which uses `SELF` or data of the class object, or whose class has a `LOCAL-STORAGE SECTION` and no `CLASS-OBJECT` paragraph (Micro Focus) | the statements are of the class, `ACCOUNT` | they are of `ACCOUNT/CLASS-OBJECT/INITIALIZATION`, with the `USES` of the class object's data |

| In the source | Graph of format 23 | Graph of format 24 |
| --- | --- | --- |
| `T(1)` and `T(2)`, parts of an item, REDEFINES and RENAMES; a field written after its group; INITIALIZE of a group with FILLER or with REPLACING | `REACHES` between items without a common byte, and from the write of the group to the field; none past the INITIALIZE | `REACHES` by the bytes ([Data flow](#data-flow)); INITIALIZE with REPLACING has `USES` of the items it sets |
| a group with a table with DEPENDING ON | no `USES` of the item which counts | `read` with `implicit`, and its `REACHES` |
| an index-name of INDEXED BY, as in `SET IX UP BY 1`, `T(IX)`, `PERFORM VARYING IX` or SEARCH | nothing told | a `DataItem` with `usage: index-name`, its `USES` and `REACHES` |
| RETURN-CODE in a program | nothing told | a `DataItem` with `special_register`, `USES` of each CALL, GOBACK, EXIT PROGRAM and STOP RUN, and `REACHES`; `return-code` in `unknown` where it is not known what a CALL or EXEC SQL leaves there; `sets_return_code` of a CALL and `hands_on_return_code` of a `Program` |
| other special registers, the fields of a CD, parameters of sections, contexts and the ORACA of Pro\*COBOL | nothing told, or `any` | their `USES` and `REACHES` |
| GENERATE and TERMINATE | no `USES` | `read` with `implicit` of the items of the report, and `REACHES`; `use-reporting` in `unknown` where they perform a USE procedure |
| an option of EXEC CICS, as ENTRY of LOAD or VALUELENGTH of WEB READ | `any` | `read`, `write` or `update`, as its page tells, and `REACHES` |
| DISPLAY and ACCEPT of a screen | no `USES` of the items of FROM, TO and USING | `read` and `write` with `implicit`, and `REACHES` |
| `ACCEPT X` of format 1 with CRT STATUS (Micro Focus) | CRT STATUS is written | it is not |
| `FUNCTION LENGTH(X)` | `read` of X | `length` |
| PERFORM N TIMES with a write of N in its body | `REACHES` from that write to the PERFORM | none |
| a write in a paragraph which nothing reaches | `REACHES` to statements which can be executed | none |
| an I/O statement of a contained program with a USE GLOBAL procedure around it | nothing told | `use-global` in `unknown` |

A reader of format 22 does not know these values of `unknown`: `abend`, `abend-program`, `handle-condition`, `handle-label`, `inherited-data`, `member`, `option`, `pointer` and `subscript` of a statement, and `static` of a `DataItem`. If it does not look at them, an edge which is not known looks like one that is not there. A reader of format 23 does not know `return-code`, `use-global`, `use-reporting` and `oraca-text` of a statement, and `register` of a `DataItem`.

- [Units, keys and the manifest](units.md#units-keys-and-the-manifest)
- [The upper layer](units.md#the-upper-layer)
- [Control level](units.md#control-level)
- [Summary level](units.md#summary-level)
- [Drill down to one program](units.md#drill-down-to-one-program)
- [Importing into ArcadeDB](arcadedb.md#importing-into-arcadedb)
- [For the indexing tool: a complete example](arcadedb.md#for-the-indexing-tool-a-complete-example)
- [Compression and speed](speed.md#compression-and-speed)
- [Tests](speed.md#tests)
- [What it is built from](speed.md#what-it-is-built-from)
