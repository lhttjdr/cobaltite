# Graph export: units, the upper layer and its levels

English · [简体中文](../../zh/ai/graph-export/units.md) · [日本語](../../ja/ai/graph-export/units.md)

Part of [Graph export: control flow and data flow as JSON lines (format 30)](README.md). Related: [all docs](../../README.md)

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
  for them that were not there: rule files and those they extend, `cobol.dir` in the current folder, it and `cobopt` in `$COBDIR` and `$COBDIR/etc`,
  the file which COBOPT names, `directives.mf` and the `directives.CONFIG.mf` which MFCROW_CONFIG names in the folder of the project and those above it,
  files of directives named by USE or DIRECTIVES;
- the environment variables COBDIR, COBOPT, MFCROW_DISABLE and MFCROW_CONFIG, and those that USE, DIRECTIVES or `directives.mf` name;
- [MF] where a level 78 constant uses DATE-COMPILED (HRLHLHPDF40R), the date it gave: `read.variables` then has
  `SOURCE_DATE_EPOCH` (whose value counts as that of any variable) and `DATE-COMPILED=<YYYYMMDD>`, the date the
  analysis used, which is no variable; a unit whose date is not today's has no key, so it is analysed again;
- [MF] where a class has WITH DATA (HRLHLHOOXT02), the bytes of the programs which were parsed to find that class
  and those it gets data of itself, and of their copybooks; and which programs of the project have classes, with their settings
  and the names of the classes: `read.variables` then has `CLASS-SOURCES=<hash>`, which is no variable. So a change of the
  other class, and a class which is new, was removed or has another name, make the units with WITH DATA be analysed again;
- the preprocessing problems of the unit, where it has any: `read.variables` then has
  `PREPROCESSING-PROBLEMS=<hash>`, which is no variable, so a change of a problem changes the key. The manifest
  and the index of `export` and `find` keep this hash alike;
- the version of cobaltite and the hash of its executable;
- the version of the format. It rises when a shape or a value of the lines is new, not when a result is corrected:
  the hash of the executable already changes every key then. So a reader that keeps units compares `key`, not `format`;
- the names of its programs whose ids have `@<unit>` because another unit has a program of that id
  ([Names of programs](README.md#names-of-programs)); a unit without them has the key it had before.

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
- its entries, with their USING and RETURNING;
- the CALLs it makes, with their arguments;
- its files and their external names;
- its tables;
- its CICS COMMAREA, containers and transactions.

Its hash is in the manifest. When a unit is computed again and the hash of its summary is the same,
no other unit's links change.

`<out>/manifest.json`:

```json
{
  "format": 30,
  "cobaltite": "0.1.0+<hash of the executable>",
  "layer": "base",
  "base": null,
  "units": {
    "src/payroll.cbl": {
      "key": "<sha256>",
      "programs": ["program:PAYROLL"],
      "inputs": [{"path": "src/payroll.cbl", "sha256": "..."}, {"path": "copy/emprec.cpy", "sha256": "..."}],
      "interface": "<sha256>",
      "file": "units/src/payroll.cbl.cgu.gz",
      "errors": [],
      "bad_bytes": [],
      "warnings": [],
      "read": {"folders": ["/project/copy"], "files": ["/project/src/payroll.cbl", "/project/copy/emprec.cpy"], "variables": []},
      "summary": [{"program": "program:PAYROLL", "entries": [{"name": "PAYROLL", "using": [], "cics": false}], "calls": [], "files": [], "tables": [], "containers": [], "transactions": []}],
      "linkage_memory": [],
      "not_found": [],
      "unknown_parameters": []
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
`interface`), `linkage_memory` lists the vertices which have `linkage-memory` because something in the project can leave an item of LINKAGE, `unknown_parameters` lists the statements with `parameter`, and `not_found` lists the statements which name a called program the project does not have, or has only where they cannot name it ([Between programs](README.md#between-programs)). `analyzed` lists the units parsed on this run; with `--base` those not reused from the
base. `graph` names the graph file. `level` is `full` or `summary` ([Summary level](#summary-level)).
A base manifest of another `format` than that of this cobaltite, or of another `level`, is refused, telling to
write a new base layer with `analyze -o`.

`bad_bytes` of a unit entry lists the bytes of the source and of what it includes which are no character of the encoding, each as `{"file", "line", "column", "text", "in"}` at the place of its U+FFFD, `in` being `comment` or `program`; the graph has U+FFFD there ([input.md](../../using/input/README.md#the-encoding-of-the-source)).

`warnings` of a unit entry lists the warnings and errors of what was read which the graph does not show, each with the shape of the diagnostic which `check --json` gives for it ([json.md](../../using/json.md)): `severity`, `kind`, `id`, `text` and `position`; a preprocessing problem has the `line` and `column` of its statement, which `check --json` leaves out. `analyze` tells them on standard error too, for the units it parses (with `--base`, a unit reused from the base keeps its warnings in the manifest and is not told again):

- the point of behaviour no manual settles which was accepted for its line endings, `USR001` or `USR002`: `{"severity": "warning", "kind": "unspecified", "id", "name", "class", "level", "source", "text", "position"}`;
- a lone CR with text after it on its line: `{"severity": "warning", "kind": "source", "id": "check.source.lone-cr", "text", "position"}`;
- a problem of preprocessing, such as a missing copybook or a copybook refused: `{"severity": "warning", "kind": "preprocessing", "id": "check.preprocessing.problem", "text", "position"}`. `id` is the code which `check --json` gives it and `text` its message. For a statement which brought no copybook in (`COPY`, `EXEC SQL INCLUDE`, `-INC` or `++INCLUDE` of a missing or a refused one, with `found: false` in the graph), `position` has the `file`, `line` and `column` of its `COPIES` edge or of its entry in [`unplaced_copies`](#copies-without-an-edge), beside its `copybook:?<NAME>` vertex ([Vertices](README.md#vertices)). A file read without preprocessing (`expand = false`) has one such warning for all its statements of COPY, REPLACE and EXEC SQL INCLUDE together, with the text and `position` of the first one and the number of the others; each of them but REPLACE has its own `COPIES` edge.
- a message of the parser, such as a line which is not supported: `{"severity", "kind": "syntax", "id", "text", "position"}`, with `check.syntax.warning`, or with the severity `error` and `check.syntax.error` where the source could not be parsed;
- with `strict`, a word which the dialect does not have: `{"severity": "error", "kind": "dialect", "id": "check.dialect.strict", "text", "position"}`. The graph of the program is there all the same;
- another point of behaviour no manual settles which was accepted while the program was analysed: kind `unspecified`, as for the line endings, with the `file` only.
- a source without a program, text before a program which does nothing, and a unit which is not executed: `{"severity", "kind": "problem" or "uncertain", "id", "text", "position"}` with the IDs `check.program.*`, and `check.syntax.text-behind-comment` for text behind a comment-entry ([sources which execute nothing](../../using/source-units.md)). The graph has all units as they are. Where a unit is told of, `position` has its end too. For a project without any source `analyze` only warns on standard error;
- a condition of which it is not known which branches count: `$IF`, `>>IF`, `>>WHEN` or `>>DEFINE` of Micro Focus with `__unix` or `__windows` where no platform is given, and `EXEC ORACLE IFDEF` or `IFNDEF` with a symbol which Pro\*COBOL may define itself: `{"severity": "warning", "kind": "uncertain", "id": "check.unsupported.feature", "text", "position"}`, with the end of the directive in `position`. The graph has the statements of all branches. If the text of both platforms does not parse side by side, it has that of one, and `text` ends with which was read ([conditions](../../using/directives.md#conditions-of-if-and-if));
- `position` is `{"file", "line", "column", "copy"}`, the file relative to the project. For a message of the parser about a word it has `end_line` and `end_column` too, and `copy` lists the statements which copied the word in (`COPY`, `EXEC SQL INCLUDE`, `-INC` and `++INCLUDE`), the outermost first; for the others `copy` is empty, as in check, as the place is in the file read, copybook or not. `line` and `column` are left out where only the file is known, as for a problem of directives from outside the source (`check --json` gives no line for preprocessing problems).
- A source which could not be parsed has "could not be parsed" in `errors` and the error of the parser with its place in `warnings`; its unit is [incomplete](#incomplete-units).
- A copybook which is a unit, as a source in a folder of `cobcpy`, and cannot be read alone has no error, but is [incomplete](#incomplete-units): `warnings` has one entry with the severity `info` and the ID `check.syntax.copybook-part` ([a copybook which is a part of an entry](../../using/source-units.md#a-copybook-which-is-a-part-of-an-entry)), which is not on standard error. A copybook without a program which can be read has no `check.program.none`.
- Bytes which are no character are in `bad_bytes`, not here. Options which are refused and other findings about the program, such as a name which is not defined, are not here either: see `check`.
- A file refused for its line endings has none: its unit has the refusal in `errors` and no programs ([input.md](../../using/input/README.md#line-endings)).
- A unit whose key and `read.variables` have no `PREPROCESSING-PROBLEMS` is reused from a base as it is, also where it has a problem: its manifest entry keeps the warnings it had. Write a new base layer with `analyze -o` to have the preprocessing warnings of every unit.

The base folder:

- `manifest.json`;
- `units/<unit>.cgu.gz`, one per unit, binary ([Unit files](#unit-files); `--units-plain`: `.jsonl`);
- `shared.jsonl` and `links.jsonl`;
- `graph.ndjson.gz` (or `graph.ndjson` with `--compress none`): all of them in one file, vertices
  first, for the importer. Not `.jsonl`: ArcadeDB takes a file ending in `.jsonl` for its own export
  format, not for a Neo4j one;
- `schema.sql`: the types and the unique indexes on `id` ([Importing](arcadedb.md#importing-into-arcadedb)).

### Copies without an edge

**`unplaced_copies` of a unit entry lists the statements which copy a book (`COPY`, `EXEC SQL INCLUDE`, `-INC`, `++INCLUDE`) and have no `COPIES` edge, as their program would be a guess.** It is left out where there is none. With the edges it has every such statement of the source, at each `--level`, with and without `expand = false`: the text of the source is searched for them, whatever the parser made of it.

```json
{"form": "COPY", "book": "copybook:copy/PAR.cpy", "position": {"file": "src/BRK.cbl", "line": 17, "column": 12, "end_line": 17, "end_column": 20, "copy": []}}
```

- `form` is that of the edge, `book` the id which the [`Copybook`](README.md#vertices) vertex has or would have (`copybook:?<NAME>` for one which was not found), and `position` has the shape of that in `warnings`.
- It has the statements behind the place where the source could not be read, and all of a source which has no program or cannot be read at all. A source refused as a whole, as `errors` says, has none: nothing of it was read.
- `program` is there for a program in `kept` ([Incomplete units](#incomplete-units)): its edges are of the text which the base was written from, and these are the statements of the source as it is now.
- `reason` is `not placed` where nothing else explains the entry: the source was parsed to its end, and the statement is in no program all the same. That is a mistake of Cobaltite.
- A unit reused from the base keeps its list.

### Incomplete units

**A unit with `"incomplete": true` does not have all programs of its file: its source could not be parsed to its end or was refused, as `errors` says, or it is a copybook which cannot be read alone, as `warnings` says.** The entry of a complete unit has no `incomplete`.

- The unit has the programs before the place of the error, which `warnings` gives. The programs after it are missing. A refused source has none.
- `cut` of the unit lists the programs which the error cut, `["program:B"]`, and each has `cut: true` in the graph: what it has after the place of the error is missing, its statements, calls and data. It is the last program read, with the last one in it, as far as their END PROGRAM was not read; without END PROGRAM it cannot be told whether the program was whole, so it is listed too. Do not conclude from a cut program that something is not used or not called.
- Do not take a program which is missing there for one which was removed. In an upper layer, a program which the base has and the source does not give now, or gives only cut, stays as the base has it, with its vertices, its edges and the calls to it. A program which is cut in the base too, or new, is that of the source, and cut. `kept` of the unit lists these programs, `["program:B"]`; their lines are those of the source which the base was written from. What the source now copies in such a program is in [`unplaced_copies`](#copies-without-an-edge). One which another unit has now was moved there and is not kept.
- `changes.json` has `"incomplete": true` for the unit too.
- `analyze` still ends with status 0 and tells the error on standard error. Correct the source, or its settings in `cobaltite.toml`, until `cobaltite check` parses it: the unit is then complete again.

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
  finds no program in any unit get `not-found` when `graph.ndjson` and `upsert.jsonl` are
  written, from the `not_found` of the unit in the manifest, and in the same way `parameter` from `unknown_parameters`; no unit file is written again for them.
- The code: `apps/cobaltite-cli/src/unit_file.rs`.

## The upper layer

`analyze --base <base>/manifest.json -o <upper>` parses only the units whose keys differ from the
base (and those whose `not_found` or `unknown_parameters` statements changed), and computes the links from the summaries of
all units. It writes:

- `changes.json`: `{"added":[...], "changed":[...], "removed":[...]}`, lists of units, each as
  `{"unit":"src/payroll.cbl","programs":["program:PAYROLL"]}`, as they differ from the base;
- `delete.jsonl`: what to delete, one per line:
  - `{"type":"delete","unit":"src/payroll.cbl"}`: every vertex of the unit, and so its edges, for
    each changed or removed unit;
  - `{"type":"delete","id":"<id>","label":"<label>"}`: a links edge or a links vertex (a `Program`
    with `found: false`) that is no longer there or has changed, or a shared vertex that no unit
    uses any more or has changed;
- `upsert.jsonl.gz` (or `upsert.jsonl` with `--compress none`), in [the line format](README.md#the-line-format), vertices first:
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
from the base, and its new `not_found` and `unknown_parameters` are put in the manifest. `manifest.json` lists in `analyzed`
the units parsed in this run. Write the output folder outside the project: a folder inside it changes the folder listings
that the keys include (the copybook folders and the project folder).

Applying the upper layer: first `delete.jsonl`, then `upsert.jsonl`. Changed links keep their ids, so
they replace those of the base.

With `--whole-callers`, each unit with a link that changed is also written as changed, whole, so the
tool can replace programs and nothing finer.

The ids of a unit can change when another file is added or removed ([Names of programs](README.md#names-of-programs)). Such a unit is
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
`Definitions` vertices and the `DEFINES_INTO` and `REACHES` edges ([Data flow](README.md#data-flow)):
programs, sections, paragraphs, statements, basic blocks, `FLOWS_TO`, `PERFORMS`, data items,
`USES`, files, tables, columns and calls.

- In format 11, `REACHES` was 82% of the bytes of the full graph: on the repository of 1,000
  programs ([Compression and speed](speed.md#compression-and-speed)) the control level is 3,925.2 MB of JSON
  lines and 160.1 MB gzipped (12,496,267 lines), against 21,975.8 MB and 684.5 MB for `full`. A full
  run at the default `-j` takes 108.6 s and 1,795 MB of memory, and the unit files are 224.8 MB
  (against 413.6 MB).
- Format 12 writes each set of writes once ([Format 12](speed.md#format-12-shared-sets-of-reaching-definitions)),
  so the full level now costs little more than the control level: eight 10,000-line programs take
  4.1 s and 1.83 GB at the full level, 3.4 s and 1.81 GB at the control level.

The control and summary levels do not compute the reaching definitions at all, rather than building
and dropping them: eight 10,000-line programs take 3.4 s and 1.8 GB instead of 7.6 s and 4.8 GB, with
the same output ([performance.md](../../execution/performance.md#time-of-the-control-and-summary-levels-2026-12-22)).

The schema still has the `Definitions`, `DEFINES_INTO` and `REACHES` types and their indexes. The
edge ids, the property `id`, are those of the full level. In `graph.ndjson` and `upsert.jsonl` the
APOC id of an edge is its number in the file (`e1`, `e2`, ...), so these numbers differ from those of
the full level; the unit files keep the FNV-1a hash of the edge id ([The line
format](README.md#the-line-format)), the same at both levels. The manifest has `"level": "control"`; a base of
another level is refused, and an upper layer of the control level works as the other levels do.

## Summary level

`analyze --level summary` writes the interface of a project and the skeleton of its programs for a
scan of a large repository, not each statement. On the repository of 1,000 programs
([Compression and speed](speed.md#compression-and-speed)) it is 118.5 MB of JSON lines and 6.7 MB gzipped,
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
  them, and the statements have no `not_found` here. `parameter` is there for a program of the same unit;
- `manifest.json` is that of a base layer of the one unit, with `"program": "<NAME>"` (the
  PROGRAM-ID in upper case); `links.jsonl`, `shared.jsonl` and `schema.sql` are those of a base
  layer, for the unit.

Only files which hold `PROGRAM-ID` and the name are analyzed, so a drill makes the graph of one unit; a name which
no unit has, or which more than one unit has, is an error, as is `--program` with `--base` or with
`--level control|summary`. The error for a name in more than one unit names the units; `--program
NAME@<unit>` takes the program of that unit, with the ids of [Names of programs](README.md#names-of-programs).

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
- the build machine of [Compression and speed](speed.md#compression-and-speed), `-j 32`, load average 8 to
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
speed](speed.md#compression-and-speed):

| | `analyze -o` (full) | `--program PGM0000` |
|---|---:|---:|
| Wall time (load average) | 14.0 s (7) | 1.9 s (7) |
| Peak memory | 1,583 MB | 195 MB |
| `graph.ndjson.gz` | 68.06 MB | 0.67 MB |
| `units/` | 41.30 MB | 0.41 MB |
| `manifest.json` | 2.51 MB | 0.02 MB |
| all output | 112.3 MB | 1.13 MB |
