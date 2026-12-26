# Graph export: speed, tests and sources

English · [简体中文](../../zh/ai/graph-export/speed.md) · [日本語](../../ja/ai/graph-export/speed.md)

Part of [Graph export: control flow and data flow as JSON lines (format 16)](README.md). Related: [all docs](../../README.md)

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

Format 4 writes the units as binary unit files ([Unit files](units.md#unit-files)), not gzip. On the same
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
[The programs of the tests](../ai-loop.md#the-programs-of-the-tests-2026-12-23).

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
  format](README.md#the-line-format)): 13.6% less in `graph.ndjson`.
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
  ([performance.md](../../execution/performance.md#memory-at-real-size-2026-12-22)); NIST NC is the 95 programs NC*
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
- The full level now costs little more than the control level ([Control level](units.md#control-level)).
- What it costs a query: the writes that reach a read are two hops away
  (`in('REACHES').in('DEFINES_INTO')`, [Data flow](README.md#data-flow)).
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
