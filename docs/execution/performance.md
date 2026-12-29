# Speed and memory: what was measured and changed

The measurements of speed and memory behind each optimisation.

Related: [corpus](../ai/corpus.md) · [graph-export](../ai/graph-export/README.md) · [all docs](../README.md)

This records the measurements behind the changes made for speed and memory, so that a later change can be compared with them. Each step was its own commit, measured before and after, and checked to give the same trees and output. The speed of a scan of a whole repository is in [compatibility.md](../dialects/compatibility/sources.md#source-formats-and-embedded-languages), that of the graph export in [graph-export.md](../ai/graph-export/speed.md#compression-and-speed).

All measurements were made on the build machine (128 CPUs, 64 cores with two threads each). The C6 memory was measured on a release build (heaptrack); the unit tests are debug test binaries.

## Memory of a program with many COPY statements (2026-12-21)

**The peak heap of a parse with many copies went from 717.3 MB to 537.4 MB (−25%), about 0.93 KB a word, down from 1.1 KB.** The case came from use on programs from practice ([corpus.md](../ai/corpus.md#programs-from-practice-2026-12-19)): 200 copies of a 150-line copybook, 578,000 words after COPY, took 625 MB.

- Program: `parse_speed generate-copies N` writes it; `parse_speed time copies` parses it.
- Measured with heaptrack (`cobaltite check --preprocess`). Before the steps: peak heap 704 MB, RSS 751 MB (on the merged main, 717 MB and 757 MB).

Where the memory went before the steps:

- leaves of the tree (`TreeBuilder::leaf`, `add_child`): about 190 MB;
- splitting lines into tokens (`subtoken`, `from_parts`) and `ProgramArea`: about 265 MB;
- `WaterTagger`, which copied every token to tag it LAND or WATER (`with_tag_set`): 116 MB;
- `holding_push`: 24 MB; the `Vec`s of `read_all`: about 48 MB.

| Step | Peak heap | RSS | Test |
| --- | --- | --- | --- |
| 1. LAND and WATER in a `Cell` on the token, as `skipped` is, without copying it (`Token::with_island` in `data.rs`) | 717.3 → 656.6 MB | 775.6 → 709.9 MB (heaptrack peak RSS 824.5 → 755.5 MB) | |
| 4. `shrink_to_fit` of the children of a node at `up()`, and exact capacities in `read_all` (the `Vec` of the source gives back its spare room) | 656.6 → 633.8 MB | 709.9 → 688.4 MB | |
| 2. Compact positions: a `Position` is 24 B, not 48; the file and the columns of the line are in a shared `Rc<Place>` (the columns only where they differ, for tabs) | 633.8 → 564.5 MB | 688.4 → 625.0 MB | `position_is_small` |
| 3. Slimmer leaves: a `Tree`, one for each token, is 80 B, not 96; the parent in a `Cell`, not a `RefCell`, and the place among the children an `i32` beside the two flags | 564.5 → 537.4 MB | 625.0 → 598.5 MB | `tree_is_small`, `parent_and_place` |

- The steps are numbered as they were planned and listed in the order in which they were measured.
- Golden full passed after steps 2 and 3.
- The largest part left is the tokens of the lines, split and joined (`subtoken`, `from_parts`). A program of real size needs no more: see [Memory at real size](#memory-at-real-size-2026-12-22).
- The time of 3 to 17 s, over 120 s for 443 KB, came from `EXEC` statements without `END-EXEC`; it is linear now ([compatibility.md](../dialects/compatibility/sources.md#source-formats-and-embedded-languages)).

## Memory at real size (2026-12-22)

**A parse of a program of real size fits: `check` of one program peaks at 92 MB for 3,000 lines, 100 MB for 10,000 and 206 MB for 30,000, of which 68 MB are the grammars.** So the question of C6 is answered and nothing more is needed for the parser; 200 copies of one copybook (537 MB, above) are an extreme. What does not fit is the graph of `analyze` on large programs.

- Programs: made-up Pro\*COBOL repositories for Micro Focus from `parse_speed write-corpus` (`EXEC SQL`, cursors, CALLs, shared copybooks copied with `REPLACING`), release build, peak RSS by `/usr/bin/time`, with `tools/ai-loop/measure.py` ([ai-loop.md](../ai/ai-loop.md#is-reparsing-the-bottleneck-2026-12-22)).
- Without `--project` the same check peaks at 79, 85 and 191 MB: at the time, with it, `check` and `lint` built the grammars a second time. They are built once now: see [Grammars built once for check and lint](#grammars-built-once-for-check-and-lint-2026-12-22).

| What | 3,000 lines | 10,000 lines | 30,000 lines |
| --- | --- | --- | --- |
| `check --project` of one program | 92 MB | 100 MB | 206 MB |
| `check` of one program by options | 79 MB | 85 MB | 191 MB |
| `check --project` of all programs, one thread each | 4.5 GB (64) | 685 MB (8) | 444 MB (2) |
| `analyze` of the project | 1.5 GB (64) | 5.3 GB (8) | 12.3 GB (2) |
| `analyze --base`, one program changed | 238 MB | 738 MB | 5.1 GB |
| a process with the files open and changed (`loop_phases`) | 306 MB (16 files) | 942 MB (4) | 2.6 GB (1); peak 5.1 GB |

- At the time, each thread of `check --project` built grammars of its own, about 68 MB each: hence 4.5 GB for 64 programs, 1.3 GB now.
- The last row is an upper bound for what is kept of open files: the process also made their graphs, and freed memory is not always given back to the system.
- heaptrack was not used: the peak RSS answers whether it fits.

## Grammars built once for check and lint (2026-12-22)

**`check` and `lint` with `--project` build the grammars once for all their threads: a check of one 3,000-line program takes 0.74 s and 80 MB instead of 1.09 s and 92 MB, and of 64 such programs on 64 threads 1.55 s and 1.3 GB instead of 4.13 s and 4.5 GB.** With `--project` a check now costs what one by the options of the command line costs.

- Before: the grammars were built once in `cmd_semantic` for the options, which `--project` does not use, and again in the `Session::default()` of each thread.
- Now `reading::Shared` builds one set: by the options, or with `--project` for the settings of the project for the first file. Each thread parses with it. A thread builds grammars of its own only for a file whose settings ask for other ones (another grammar folder or other word rules).
- Test: `reading::tests::threads_share_the_grammars_built_once` (apps/cobaltite-cli/src/reading.rs) checks that the parsers of two threads use the one set, with and without `--project`.
- Measured on the corpora of [Memory at real size](#memory-at-real-size-2026-12-22), release build, `/usr/bin/time`, best of 3 runs (1 for all programs), two rounds of each binary.

| Command | 3,000 lines | 10,000 lines | 30,000 lines |
| --- | --- | --- | --- |
| `check --json --project .` of one program | 1.09 → 0.74 s, 92 → 80 MB | 2.09 → 1.75 s, 97 → 86 MB | 5.53 → 5.26 s, 204 → 191 MB |
| `lint --json --project .` of one program | 1.12 → 0.78 s | 2.22 → 1.86 s | 6.01 → 5.65 s |
| `check --json --project .` of all programs | 4.13 → 1.55 s, 4.5 → 1.3 GB (64) | 2.42 → 1.94 s, 683 → 537 MB (8) | 5.71 → 5.41 s, 443 → 419 MB (2) |
| `check --json` of one program by the options (unchanged) | 0.74 s, 79 MB | 1.74 s, 85 MB | 5.23 s, 191 MB |

- The 1.3 GB of 64 programs are the parses of their threads, about 20 MB each, above the one set of grammars.

## Time of the graph's reaching definitions (2026-12-22)

**The REACHES of the graph no longer grow with the cube of the program: the graph unit of a 30,000-line program takes 21 s, down from 509 s, and `analyze` of two such programs 43 s, down from 539 s.** What is left grows with the graph itself, whose REACHES edges grow with the square of the program (60,000, 571,000 and 4.8 million lines of graph for 3,000, 10,000 and 30,000 lines); it costs about 3 to 4 µs a line of graph at every size, mostly building and compressing the JSON.

- What changed, in `cobaltite_graph::data::reaches`: the writes are ordered by the storage they are in (program, then the level 01 or 77 item after REDEFINES) and in it by their place in a walk of the record. The writes of one storage are a range of bits, and those which a write of a whole item replaces are a range inside it, so the kill sets no longer compare every pair of writes. The data flow takes the nodes in reverse postorder; a read looks only at the bits of its own storage.
- Same output: the graph of `analyze` was byte for byte the same as before for the 3,000-, 10,000- and 30,000-line programs (only the binary's hash in `manifest.json` differs), and the graph tests (`cobaltite-cli --test graph`) pass with their expected files unchanged.
- Measured on the build machine (c7a.32xlarge), release build, the programs of [Memory at real size](#memory-at-real-size-2026-12-22) (`parse_speed write-corpus`, 8 programs of 3,000 and of 10,000 lines, 2 of 30,000); `loop_phases` is the example of cobaltite-backend that `tools/ai-loop/measure.py` runs, `analyze` timed with `/usr/bin/time`.
- perf of `analyze` at 30,000 lines after the change: `reaches` 4% of the samples, deflate 16%, the rest mostly JSON and writing the units.

| What | 3,000 lines | 10,000 lines | 30,000 lines |
| --- | --- | --- | --- |
| graph unit of one program (`loop_phases`, median of the edits) | 323 → 190 ms | 8.8 → 2.0 s | 509 → 21 s |
| `analyze` of the project | 2.14 → 2.03 s (8) | 16.96 → 10.24 s (8) | 539 → 43.3 s (2) |
| peak RSS of `analyze` | 894 → 862 MB | 5.46 → 5.29 GB | 10.9 → 10.1 GB |

- The memory of `analyze` is now that of the graph it writes, not of the data flow. Less would need fewer REACHES edges, which changes the output: format 12 does that ([Size and time of format 12](#size-and-time-of-format-12-2026-12-22)).

## Time of the control and summary levels (2026-12-22)

**`analyze --level control` of eight 10,000-line programs takes 3.4 s and 1.8 GB, down from 7.6 s and 4.8 GB: the control and summary levels no longer compute the REACHES edges they do not write.** Before, they built the whole graph and then dropped the REACHES lines; now `cobaltite_graph::unit_with` leaves out the data flow of `reaches` when the level is not `full`.

- Same output: for every level, `graph.ndjson` and the unit files were byte for byte those of the binary before the change, on both corpora; only `manifest.json` differs (the binary's hash and the unit keys made with it).
- Pinned by `control_level_is_full_without_reaches` (`cobaltite-cli --test graph`): every unit file of the control level of each graph fixture is that of the full level without its reaching definitions (the REACHES lines; since format 12 also the `Definitions` vertices and `DEFINES_INTO`).
- The full level is unchanged.
- Measured on the build machine (c7a.32xlarge), release build, `parse_speed write-corpus` with 8 programs of 3,000 and of 10,000 lines, `/usr/bin/time`, mean of two runs (the full level: the range of all four).

| `analyze` | 3,000 lines (8) | 10,000 lines (8) |
| --- | --- | --- |
| `--level full` | 1.92–1.96 s, 872–904 MB, before and after | 9.78–9.97 s, 4.98–5.24 GB, before and after |
| `--level control` | 1.74 → 1.52 s, 784 → 712 MB | 7.57 → 3.40 s, 4.76 → 1.81 GB |
| `--level summary` | 1.64 → 1.40 s, 727 → 683 MB | 7.25 → 3.25 s, 4.75 → 1.83 GB |

## Size and time of format 12 (2026-12-22)

**Format 12 of the graph writes each set of reaching writes once, as a `Definitions` vertex, instead of a `REACHES` edge for every write and read: `analyze` of eight 10,000-line programs takes 4.1 s and 1.8 GB, down from 10.0 s and 5.1 GB, and of two 30,000-line programs 14.0 s and 1.5 GB, down from 42.2 s and 10.2 GB.** The time and memory went into building, holding and compressing the `REACHES` lines, not into computing them; with them gone the full level costs about what the control level does.

- Same information: the `REACHES` triples of format 11 equal those of format 12 joined through the `Definitions` vertices, on NIST NC and on all three sizes; pinned for the graph fixtures by `reaches_through_definitions_equal_format_11` (`cobaltite-cli --test graph`).
- Measured on the build machine (c7a.32xlarge), release builds of c36d31aaa (format 11) and of format 12, `parse_speed write-corpus` and the 95 programs NC of the COBOL 85 suite, `analyze` at the default `-j` with gzip, `/usr/bin/time`, one run (10,000 lines: two). Sizes and the counts of sets: [graph-export.md](../ai/graph-export/speed.md#format-12-shared-sets-of-reaching-definitions).

| `analyze --level full` | NIST NC (95) | 3,000 lines (8) | 10,000 lines (8) | 30,000 lines (2) |
| --- | --- | --- | --- | --- |
| time | 2.25 → 2.08 s | 1.99 → 1.61 s | 10.0–10.2 → 4.1–4.2 s | 42.2 → 14.0 s |
| peak RSS | 841 → 846 MB | 896 → 698 MB | 5.1–5.2 → 1.8 GB | 10.2 → 1.5 GB |
| lines of the graph | 648,275 → 493,233 | 502,857 → 134,122 | 4,730,874 → 457,207 | 9,738,084 → 394,945 |

## Language server: the wait before an analysis (2026-12-23)

**After a change the server now waits as long as the last analysis of the document took, between 50 and 250 ms, instead of always 250 ms.** An edit of a 1,000-line program now takes 0.19–0.20 s to its diagnostics, down from 0.35 s; one of 3,000 lines takes 0.42–0.44 s, down from 0.45–0.46 s. Where an analysis takes 250 ms or more (10,000 lines and up), nothing changes.

- Why the last analysis: the server cannot stop an analysis once begun. One begun before the next change comes delays that change by at most what the analysis takes. A wait as long as the analysis bounds that loss by the wait (the break-even rule of ski rental): a short analysis is worth starting early, a long one is not.
- The bounds: at most 250 ms, the old wait, so that large programs wait as before; at least 50 ms, so that changes which the editor sends together (an edit in several places, an undo) are analyzed once. A document not analyzed yet waits 250 ms, and so does the other work (the calls between programs, the projects read in the background).
- The code: `pause_for` and `Server::pause` in apps/cobaltite-lsp/src/lib.rs. Each document keeps how long its last analysis took, from the parse to the check of its calls. The test `wait_after_a_change_follows_the_last_analysis` pins the rule.
- Typing: eight edits 150 ms apart, about seven keys a second. At 1,000 lines 5 of the 7 edits before the last were analyzed anyway, and the last still had its diagnostics after 240–294 ms, against 348–350 ms before. At 3,000 lines and more none were, as before: the analysis takes longer than the gap.
- Measured with `tools/ai-loop/lsp_latency.py`, which now also has 1,000-line programs and the typing. Release builds of the branch with and without the change, on the build machine while other tasks ran (load average up to 53 of 128 CPUs during the run with the change; 30,000 lines were measured again at 14–29). Reports: [before](../../tools/ai-loop/report/lsp-pause-before.md), [after](../../tools/ai-loop/report/lsp-pause-after.md).

Latency of an edit until its diagnostics (ms, medians of three edits at the start, the middle and the end, lowest to highest place):

| Program | Analysis (`lsp_phases`) | Wait now, about | Before | After |
|---|---|---|---|---|
| 1,000 lines | 87–91 | 87–91 | 345–348 | 189–203 |
| 3,000 lines | 197–208 | 197–208 | 454–460 | 424–440 |
| 10,000 lines | 661–902 | 250 | 941–995 | 987–1,052 |
| 30,000 lines | 2,272–2,616 | 250 | 2,622–2,990 | 2,669–2,907 |

- The 10,000-line edits after the change ran at the highest load; their wait is the same as before.

## Language server: the use analysis (2026-12-23)

**The semantic model of a 30,000-line program now takes 0.83–1.08 s, down from 1.02–1.25 s; that of a 10,000-line program takes 267–308 ms, down from 289–332 ms.** For its remarks about values (used before set, never used, what a called program needs), the use analysis walked the flow once for each item, once for each step that passes an item to a call, and once for each use of a parameter. It now reduces the flow to its strongly connected components once per program and answers 64 such questions in each pass over them. The results are the same.

- The change: `uses::analyze` (cobaltite-semantics). The walk's graph (`following`) is unchanged: after a PERFORM, the start of what it performs; after the end of a procedure, what follows it and what follows each PERFORM that ends there; for data kept to the next call, the entries after each step that returns. `Later` finds the components (Tarjan, without recursion). In their topological order one bit per question is carried along the edges. A step comes after a set if its component can be reached from the set's, or if it shares a component that has a cycle with a step of the set. Three scans of all uses per item or per statement became index lookups.
- The share in the profile: `uses::analyze` takes about 180 ms at 30,000 lines (3.9% of the samples of `lsp_phases`, of 18.1% for the whole model). Its remarks now take about 30 ms of that (0.7%). Before the change, the use analysis took 378 ms.
- Same result: on the 14 programs of the three repositories, each opened and then edited, the builds before and after the change give the same `lsp_phases` output apart from the times: counts, owners and model hashes. In cobaltite-semantics, `uses::tests` keeps the old walk as a reference. On 15 programs (loops, PERFORM THRU, GO TO and GO TO DEPENDING, falling through, ALTER, sections, ENTRY, GOBACK, a nested program, and one with more than 64 steps) it checks every step and several sets of steps against the new code, for data kept and not kept. It also checks that remarks and parameter effects equal those of the old code.
- Measured on the build machine (c7a.32xlarge, 128 CPUs), with another task running light tests at the same time; before and after alternated in each round.

Semantic model (ms, `lsp_phases`, all programs of each repository, opened and edited, three rounds, lowest to highest):

| Program | Before | After |
|---|---|---|
| 3,000 lines (8 programs) | 73–84 | 70–81 |
| 10,000 lines (4) | 289–332 | 267–308 |
| 30,000 lines (2) | 1,016–1,249 | 828–1,083 |

- The model now grows about in step with the lines: ×3.6 from 3,000 to 10,000 lines (×3.3 the lines), ×3.1 from 10,000 to 30,000 (×3).
- Still in the use analysis, not changed: for each item, its uses and those of what shares its storage are found by going through all uses of its record (`sharing`), and its earlier unused items are checked. Neither showed in the profile. `calls::headers` (CICS COMMAREA parameters) takes about 40 ms at 30,000 lines.

## Language server: the semantic model (2026-12-23)

**The semantic model of a 30,000-line program now takes 1.0–1.4 s, down from 1.9–2.2 s, and of a 10,000-line program 0.29–0.38 s, down from 0.40–0.46 s.** For each name in each EXEC SQL statement of Pro\*COBOL, name resolution went through all paragraphs of the program and made the text of the name again for each one. It now looks the name up in a set of the paragraph names, made once for each program. The results are the same.

- The change: `resolve::references` (cobaltite-semantics) asks whether a name in SQL is a paragraph of the program, because a WHENEVER's paragraph is one of the program of each SQL statement in its scope (Pro\*COBOL Programmer's Guide, G 8-15, 8-17). The search was quadratic: 15% of the samples of `lsp_phases` at 30,000 lines. Name resolution took 21–25 ms at 3,000 lines and 1.06–1.14 s at 30,000; now it takes 8, 30 and 98 ms at 3,000, 10,000 and 30,000 lines.
- Same result: `lsp_phases` prints a hash of what the server shows of the model: the definitions, uses and messages of the names, and the index entry without its timings. On the 14 programs of the three repositories, each opened and then edited, the builds before and after the change give the same hashes, messages and owners. The test `whenever_labels_of_pro_cobol` (cobaltite-semantics, `tests/model.rs`) pins both cases.
- An incremental model, made again only for the program that changed, was not built. The measured files have one program each, so it could not shorten an edit. A model also cannot be kept across parses: every parse makes new nodes, and the model holds them in many places.
- Measured on the build machine (c7a.32xlarge, 128 CPUs), otherwise idle. The profile is `perf` on a build with frame pointers (`RUSTFLAGS="-C force-frame-pointers=yes"`; `perf` needs `kernel.perf_event_paranoid` of 1 or less).

Semantic model (ms, `lsp_phases`, the first program of each repository, opened and edited three times, lowest to highest), before and after on the same machine:

| Program | Before | After |
|---|---|---|
| 3,000 lines | 82–88 | 74–79 |
| 10,000 lines | 398–456 | 295–382 |
| 30,000 lines | 1,921–2,242 | 1,043–1,360 |

- Latency of an edit until its diagnostics (`lsp_latency.py`, medians of the three places, 3 rounds): 460–465 ms at 3,000 lines, 945–1,026 ms at 10,000 and 2,639–3,012 ms at 30,000. The run of 2026-12-22 below gave 442–459, 952–1,039 and 3,087–3,314 ms. This run's parse was slower (938–1,003 ms at 30,000 lines against 753–840), so the gain shows as 0.3–0.5 s, less than the 0.6–0.9 s of the model.
- Still superlinear: the use analysis (`uses::analyze`), 16, 78 and 378 ms at 3,000, 10,000 and 30,000 lines. For its remarks about values it walks the flow from each step that passes an item, once for each such step. That needs another algorithm, not a lookup. Changed the same day: see "Language server: the use analysis" above.

## Language server: latency per edit (2026-12-22)

**An edit now takes 0.45 s to its diagnostics at 3,000 lines, 1.0 s at 10,000 and 3.2 s at 30,000. Before, it took 0.69–0.78 s, 3.3–5.2 s and 24–33 s.** The index entry of the file searched the whole tree once for each CALL and EXEC SQL statement, to find the program it is in. It now goes up the parents of the statement instead. What is left is mostly the semantic model and the parse; a red-green tree is not needed.

- The change: `index::program_of` (cobaltite-backend) took each program and searched its tree for the statement, which is quadratic. Now the programs are looked up by their nodes once, and each statement goes up its parents to the first program on the way: the innermost.
- Same result: the unit tests of `index.rs` are the evidence. They compare the walk with the search on every node of three files: one with nested programs (one named by a literal) and statements that a copybook brings, copied with REPLACING into two programs; one with a CALL in DECLARATIVES and programs started by EXEC CICS LINK and XCTL; and one with a class whose methods call programs. A comparison of the old and the new `lsp_phases` on the 14 programs of the three repositories below also gave the same programs for all calls and tables, but the old build was not kept, so it cannot be repeated.
- The index entry: 253–327 ms → 13–14 ms at 3,000 lines, 2.3–7.9 s → 45–66 ms at 10,000, 21.6–31.0 s → 125–156 ms at 30,000 (single edits).

What the server does after `didChange` (apps/cobaltite-lsp):

- `Server::take` keeps the new text and drops the analysis. The server waits until nothing has come from the editor for 250 ms (`PAUSE`), then `catch_up` → `Server::analysis` → `Analysis::new`. Since 2026-12-23 the wait is as long as the last analysis took, 50–250 ms (see "Language server: the wait before an analysis" above).
- The parse reuses what was kept: `CobaltiteBackend::parse_again` keeps a `KeptParse` for each file and parses only what the edit can reach (the path that [ai-loop.md](../ai/ai-loop.md#is-reparsing-the-bottleneck-2026-12-22) measured).
- The semantic model is made again whole, once for each parse (`Worker::model`), in `index_parsed`. `index_parsed` then makes the index entry of the file (`find`: programs, calls, copies, tables, messages, summaries of the calls).
- `Projects::add` checks the calls between the programs, `Analysis::check` takes the names from the cached model and turns all messages into diagnostics, and `publishDiagnostics` follows.
- A request that needs the analysis (`definition`, `documentSymbol`) makes it at once, without the wait.
- The editor sends the whole text with each change (`TextDocumentSyncKind::FULL`). Hover and completion were not offered then: the server answered -32601. They are now, from the same names as `definition`; their latency was not measured.

How it was measured:

- `tools/ai-loop/lsp_latency.py` drives the release `cobaltite-lsp` on standard input and output, as an editor does. Numbers are in [tools/ai-loop/report/lsp-latency.md](../../tools/ai-loop/report/lsp-latency.md).
- Programs: the made-up Pro\*COBOL repositories for Micro Focus of `parse_speed write-corpus` (as in [ai-loop.md](../ai/ai-loop.md#is-reparsing-the-bottleneck-2026-12-22)), with 8 programs of 3,000 lines, 4 of 10,000 and 2 of 30,000. One program is opened; the others are read in the background.
- Edits: at the start (a data item after WORKING-STORAGE SECTION, line 7), the middle and the end (a statement after a sentence), three at each place (`--rounds`, default 3; the run before the change had five). Each is timed from `didChange` to the `publishDiagnostics` of that version.
- The phases: `lsp_phases`, an example of cobaltite-lsp, takes the same versions of the text through the same calls of the backend as the server, each timed. "Other" is what the latency has beyond them and the wait.
- Build machine (128 CPUs), the release build of the branch, before and after the change.

Latency of an edit until its diagnostics (ms, single edits, lowest to highest):

| Program | Latency before | Latency now | Wait | Parse with what was kept | Semantic model | Index entry (`find`) | Names, call check |
|---|---|---|---|---|---|---|---|
| 3,000 lines | 690–780 | 442–459 | 250 | 87–111 | 84–89 | 13–14 | 1 |
| 10,000 lines | 3,315–5,165 | 952–1,039 | 250 | 250–286 | 388–444 | 45–66 | 3–5 |
| 30,000 lines | 24,084–33,190 | 3,087–3,314 | 250 | 753–840 | 1,878–1,995 | 125–156 | 13–18 |

- Where the edit is makes no difference: start, middle and end are within 5% of each other.
- Expected were about 0.46 s, 1.05 s and 3.3 s from the phases it measured; the server now takes 0.45 s, 0.98–1.01 s and 3.23–3.26 s (medians of the places).
- Before the change the edits alternated between two levels, in the server and in `lsp_phases` alike, so not because of load: at 30,000 lines 32–33 s for the first, third and fifth edit at a place, 24–25 s for the second and fourth (the index phase 30.5 s against 21.8 s), and so at the other sizes. The cause was not found. Now the even edits are 3–8% faster at 10,000 and 30,000 lines, and no faster at 3,000.
- Dropping the version before takes 6–9, 26–42 and 92–108 ms. It happens during the wait.

The rest (ms; memory in MB):

| Program | Open to diagnostics | Background read of the project | Edit, then `definition` at once | `documentSymbol` | `definition` | `hover`, `completion` | RSS after open | Peak RSS of the server | Peak RSS of `lsp_phases` |
|---|---|---|---|---|---|---|---|---|---|
| 3,000 lines | 1,284 → 1,027 | 1.4 → 1.1 s | 465–486 → 211–217 | 2.7 | 0.3 | not offered | 94 | 829 | 97 |
| 10,000 lines | 4,449 → 2,074 | 4.8 → 2.2 s | 3,153–3,783 → 748–763 | 1.8 | 0.1 | not offered | 118 | 1,088 | 146 |
| 30,000 lines | 29,129 → 5,824 | 28.6 → 6.5 s | 24,156–25,649 → 2,929–3,015 | 11.2 | 0.1 | not offered | 274 | 1,581 | 380 |

- "Edit, then `definition` at once" skips the wait, so it is 240–300 ms below the latency. Before the change all its runs fell on the lower of the two levels, so its old figures compare with the even edits only.
- Opening a file and the background read gained as much as an edit: each file read for the index goes through `find` too.
- The peak of the server is that of the background read of the other programs; the open program alone needs what `lsp_phases` needs. The change did not alter memory.

What would cut the latency next, in this order:

1. **The semantic model.** It is now the largest part: 19% at 3,000 lines, 41–45% at 10,000 and 61% at 30,000. A quadratic search in it was fixed on 2026-12-23 (see "Language server: the semantic model" above); a model made again only for what changed would not shorten these edits.
2. **A shorter wait.** The 250 ms are the floor of every edit: 55% of the latency at 3,000 lines, 25% at 10,000 and 8% at 30,000. 100 ms would save 150 ms at every size. Done on 2026-12-23 for analyses shorter than 250 ms: see "Language server: the wait before an analysis" above.
3. **Parse reuse: nothing to do.** It is wired up already.
4. **No red-green tree.** It could only shorten the part of the parse after lexing: 59, 150 and 490 ms ([ai-loop.md](../ai/ai-loop.md#is-reparsing-the-bottleneck-2026-12-22)), 13–15% of the latency, less than the model at every size.

Hover and completion would be cheap to add: `definition` answers in 0.1–0.3 ms from the names already found.

## Memory of a scan of a whole repository (2026-12-21)

**A parse of one 3,000-line program peaks at 30.37 MB, down from 38.99 MB (−22%); with 128 threads a scan of 1,000 such programs takes 2.9 GB, down from 4.1 GB.** Each thread holds the trees of its file, so the peak grows with the number of threads; the grammars are shared.

- Program: one program of the corpus of `parse_speed write-corpus`, 3,000 lines, `--dialect MF --preprocess -I copy`, measured with `scan_mem` (an example of cobaltite-parser). Each step was checked with `parse_speed digest` on 4 programs (identical) and the tests.
- The grammars are 11.8 MB. Sharing them took a scan from 10.7 GB.
- Whole scans, before → after: 4.1 GB → 2.9 GB with 128 threads of 1,000 programs, 1.3 GB → 924 MB with 32 and 377 MB → 287 MB with 8 on 256 of them; the output and the time the same.

Where the memory was at the peak before the steps (heaptrack and valgrind massif of `check --jobs 1`; the parse peaked 27.1 MB above the grammars and held 16.7 MB after it):

- tree nodes: 75,854, each 80 B + 16 B of `Rc` = 7.3 MB, 43,245 of them leaves; the lists of children 0.7 MB;
- tokens: 42,506, each in three allocations (56 B `Token` + 16 B `Rc`, 48 B `Range` + 16 B `Rc`, the text `Rc<str>`), 7.1 MB;
- the stream kept until the parse commits (`pending`): 89,216 items of 24 B, a `VecDeque` of capacity 131,072, 3.1 MB;
- what the parser remembers (`outcomes`, `no_pairs`, `limits`, `no_limits`, up to 10,000 entries each, and the words of `get_keyword`): 4.4 MB;
- the source read into `Items` (twice, by `with_names` and `with_statements`) and the rest: about 2 MB.

| Step | Peak | Above the grammars | Test |
| --- | --- | --- | --- |
| 1. `Data` is 16 bytes, not 24: the custom data of `Data::Custom` is behind a thin `Rc` (`CustomDataRef`), as it is rare. A `Tree` is 72 bytes, not 80 | 38.99 → 36.50 MB | 27.13 → 24.65 MB | `data_is_small`, `tree_is_small` |
| 2. The parser's finds are kept up to 1,000 at a time, not 10,000 (`MOST_FINDINGS`): the tables took 4.4 MB of the peak on a long file, 0.4 MB now. The parse is no slower (0.408 s → 0.398 s, which `scan_mem` now prints) | 36.50 → 32.69 MB | 24.65 → 20.83 MB | |
| 3. The children of a node are in a `Cell<Vec<..>>`, not a `RefCell` (taken out while they are looked at, `Tree::with_children`), so a `Tree` is 64 bytes, not 72 | 32.69 → 32.08 MB | 20.83 → 20.22 MB | |
| 4. `Parse::with_names_and_statements` reads the source once for the names and the defined statements; before, each reading was kept as an `Items` of its own | 32.08 → 31.39 MB | 20.22 → 19.54 MB | |
| 5. A token keeps its one range in itself (`Ranges::One`), not in an `Rc<[Range]>` of its own; more ranges (a line continued, a replacement) stay in an `Rc`. 42,506 fewer allocations; a token is 96 bytes with its `Rc`, not 136 | 31.39 → 30.37 MB | 19.54 → 18.51 MB | `token_is_small` |

- After step 5, `Token::range_id`, the same on copies of a token, is what `Words` of the grammars goes by, where it used the pointer of the `Rc<[Range]>`.
- What is left of the 18.51 MB over the grammars: the trees 6.1 MB (75,854 nodes of 80 B with their `Rc`), the tokens 5.8 MB (42,506 of 96 B with their `Rc`, and the text 1.0 MB), the `pending` stream 2.1 MB, the children lists 0.8 MB, and the rest 3.7 MB.

## Speed of the grammar matching (2026-12-21)

**Two rounds took the instructions of a 10,000-line parse from 36.0 G to 32.0 G (−11%) and the time of `parse_speed time` by 6% to 13%.** The matching (0.33 s a file) has no single hot spot, so each round took several small costs out.

- A flat profile of `batch` on 20 programs: Parse::rewind 5.5%, base_skip 4.6%, holding_push and holding_pop 5.6%, matches 3.5%, peek 3.3%, ChoiceTable::next 2.5%, malloc and free about 3%.
- callgrind on `parse_speed time` of 10,000 lines, before the rounds: 36 G instructions for its ten parses; 27.9 M allocations, 16% of the instructions in malloc and free; Parse::matches 3.4%, accepts 1.9%, holding_push 1.6%, holding_pop 1.3%, push_frame 1.3%, rewind 1.2%, bookmark 1.0%, peek 0.9%, look_ahead 0.9%, is_keyword_in_scope 1.1% with SipHash, Data::drop 1.6%, Items::unshift 1.3%.

The shortest of five runs of `parse_speed time` for the programs it generates (Micro Focus, fixed format):

| Lines | Before | After round 1 | After round 2 |
| --- | --- | --- | --- |
| 1,000 | 0.048 s | 0.046 s | 0.045 s |
| 8,000 | 0.392 s | 0.373 s | 0.364 s |
| 15,000 | 0.792 s | 0.703 s | 0.694 s |
| 30,000 | 1.605 s | 1.435 s | 1.394 s |

After round 1, 1,000 programs of the corpus took 6.8 s with `check --jobs 128`.

### Round 1: 36.0 G → 33.0 G instructions (−8.4%), 27.9 M → 27.1 M allocations

- The keywords in a scope (`is_keyword_in_scope`) and the sets of `Names` were `HashSet`s with SipHash: `FastSet` now (3.6 M lookups of a word in the 10,000-line parse); the `visiting` sets of the grammar checks too.
- `can_match_empty_inputs` was computed again at each of its 9,500 calls, 3.3 M recursive calls while the scopes were read: it is kept per node in `StartsCache`.
- `comparable_eq` compares ASCII with `eq_ignore_ascii_case`; `comparable_cow` is used by `skip_other`, so a literal in capitals takes no `String`; `Dispatched` tables and `keyword_memo` are `FastMap`.
- `holding_push` cloned the token for the balancers even when there were none; `Token::has_tag` checks the island alone; `balance_number` compares the numbers without building the iterators.
- Tried and dropped: `Delayed` as two markers in place and more in an `Rc` (not a list of `Rc` nodes) was slower (0.055 s against 0.048 s), as each bookmark copies it.
- Left there: an allocation for each start marker which waits (326,000 for 10,000 lines), one for each frame of `accepts` (`Rc<Frame>`, 236,000, since `Around` holds the stack), and the tokens made for each parse.

### Round 2: 33.0 G → 32.0 G instructions (−3.0%)

- `Needed::simplify`: the `Needed` of the `directive` rule, which `directive_parser` asks of every line of the source, was a tree of 119 texts, 32 `contains` for a line which is no directive. Nested `All` and `Any` are joined, what is written twice is written once (the `CBL` and `PROCESS` of an `Any` stood three times), and a text which all the alternatives of an `Any` need is asked first (the `$` of the eight `$` directives was asked eight times). 20 `contains` now (test `needed_simplifies`). `Needed::is_in` took 0.9 G instructions, 0.5 G now.
- `directive_parser` does not copy a line in capitals for `to_uppercase`.
- `last_program_words` (for `procedureWithoutHeader`) made an `Rc<str>` of every word of `pending` and then kept the last four: it reads only the end now (0.53 G → 0.03 G).
- Tried and dropped: `is_keyword_in_scope` shared the set of a Scoped parser and its Future body (they are the same), but the body of a Scoped rule is not a Future, so it only added a match per call: 33.2 G, slower.

## Time of the unit tests (2026-12-21)

**All 163 test binaries of the workspace run in 48 s of wall time, down from 138 s, and 3,843 s of CPU, down from 12,674 s.** The tests and their cases are the same. The time is set by the CPU: 128 cores can do 12,674 s in 99 s at best, so every second of CPU saved shows in the wall time.

- Measured with `RUST_TEST_THREADS=8` on the build machine, shared with other work; 330 s at the start in the merge run of the coordinator.
- 56 s after the merge of `main` (with the NIST and SQL changes of `nist.rs` and `sql.rs`), 48 s after the second round.

| Step | CPU of the test binaries | Wall time |
| --- | --- | --- |
| Start (162 binaries) | 12,674 s | 138 s |
| The Java runtime compiled once for each test binary, not for each program | 8,408 s | 122 s |
| The grammars of `CobolParser::new` built once for the process | 6,239 s | 101 s |
| `javac` and `java` with `-XX:TieredStopAtLevel=1 -XX:+UseSerialGC` | 4,854 s | 88 s |
| Tests that ran one program for each case one after another now on up to 16 threads | 4,890 s | 81 s |
| `main` merged: the NIST suite and the SQL compiler of `nist.rs` and `sql.rs` | 4,068 s | 56 s |
| The compiler of the JDK in a JVM of each test thread, not a `javac` process for each program | 3,843 s | 48 s |

What each step changed:

- The Java tests compiled the 30,000 lines of the Java runtime with `javac` again for every test, 15 s of CPU each. The JVM flags are for short runs: the JIT compiles less, from 15.6 s to 2.8 s for one `javac`.
- `CobolParser::new` built its grammars again for every test case, about 0.4 s of CPU each.
- The tests on several threads took the cases of the last column from 49–98 s of wall time to 2–16 s: `rules.rs`, `semantics.rs`, `unit_test.rs`, `dialects.rs`, `backend/tests/changes.rs`, and earlier `compile.rs`, `format.rs`, `diagrams.rs`. They share `tests/parallel/mod.rs` (`COBALTITE_TEST_JOBS` or 16 threads).
- The Java tests of `cobaltite-java` started a `javac` for each program, which took 0.3 s or more to start and about 1 s of CPU with the runtime on its classpath: the 155 compilations were most of the 183 s of CPU of `objects`. A small `Compiler` in a JVM of each test thread compiles with `ToolProvider.getSystemJavaCompiler()` and the same options: `objects` takes 64 s (31 s of it in the compiler JVMs) and the Java tests 498 s against 739 s. The 4,068 s and 3,843 s above count the JVMs which the tests leave running (the compiler of `sql.rs` and those of `common/mod.rs`).
- The two tests of `crates/cobaltite-parser/tests/changes.rs` and `gnucobol_words.rs` changed and tried their cases one after another; they run on up to 16 threads now. The tests of the formatter built the parser's grammars for each test; they use `CobolParser::new`, whose grammars are built once.
- `nist` in the debug build, alone with `COBALTITE_GOLDEN=full` on 8 threads of the harness: 60.3 s → 9.7 s. `water_of_the_recovery` parsed every program of the suite on one thread (59.9 s, finding nothing); it parses them on several threads now (4.7 s). The programs of each dialect run on up to 32 threads (before 16, or 128 at first).
- The Java part of `sql.rs` (109 tests, 626 programs run in Java), with `RUST_TEST_THREADS=8`: 57.7 s → 15.7 s of wall time, 735 s → 110 s of CPU. `javac` took 0.3 s or more to start for each program: a compiler stays in a JVM of its own (8 at most, the compiler of the JDK in it, 20 ms for a program), and programs with the same Java sources are compiled once (498 of 626).
- `backend/tests/backend.rs`: `whole_cobol85_suite` parsed the 500 files of the suite one after another, 47.8 s of wall time with `COBALTITE_GOLDEN=full`, which was the wall time of the whole batch. It parses them on up to 16 threads now, each with a backend of its own (a backend parses on a worker thread of its own): 4.1 s alone, 19 tests.

What is left:

- The CPU is mostly parsing and running COBOL: `nist` (1,063 s, in `nist.rs`), `compile` (520 s, in `compile.rs`), `format` (301 s: the full suite formatted for each case and each format parsed again to compare its tree), `diagrams` (227 s: the grammar specs), `sql` (158 s, in `sql.rs`), `unit_test` (158 s), `rules` (98 s), `dialects` (71 s). `backend` is 54 s of CPU on one thread.
- Each `cobaltite` command which the CLI tests start links the built-in grammars and reads the rule files of its dialect: the `run` of a five-line program takes 0.23 billion instructions in a debug build, 0.33 billion with the rules of Micro Focus, whose directives are read too. The texts of the built-in grammars are parsed when Cobaltite is built, and the rules of the other dialects are not read; tests: `embedded_grammars_are_not_parsed` (crates/cobaltite-grammars/tests/start.rs), `only_the_dialect_which_is_asked_for_is_read` (crates/cobaltite-rules/tests/start.rs). A test cannot share the rest between processes.
- `RUST_TEST_THREADS=16` instead of 8 gave 87 s: no gain.

## Time of the release tests (2026-12-21)

**The three release stages of the merge test take 2 to 24 s each alone, down from 23 to 146 s.** They run at the same time as the unit tests, all with `COBALTITE_GOLDEN=full`: golden, NIST Java (`COBALTITE_NIST_JAVA=1`) and NIST compiled (`COBALTITE_NIST_COMPILE=1`). In the batch of 56c8809fd (155) they took NIST Java 85 s, NIST compiled 58 s and golden 9 s, with the whole batch at 85 s.

| Stage | At first | Now | What |
| --- | --- | --- | --- |
| golden | 22.6 s | 1.9 s | files checked on up to 16 threads |
| NIST compiled | 78 s | 20.9 s | runtime as a shared library, `--optimize 0`; CPU 2,060 s → 900 s |
| NIST Java | 146 s | 23.6 s | runtime compiled once for each dialect; 32 threads; compiler staying in a JVM; `java` with `-XX:TieredStopAtLevel=1 -XX:+UseSerialGC`; CPU 16,900 s → 1,900 s |

- golden: one parser checked the files one after another; now one for each thread (`tests/parallel`).
- NIST compiled: each program linked the 169 MB static archive with clang `-O2` (0.5 s to link, and 2 s for a large program against 0.8 s with `-O0`). `cobaltite compile --optimize <level>` passes it to clang (-O2 by default), `--native-lib` may be a shared library, and the tests make `libcobaltite_native.so` once and link against it with `--optimize 0`.
- NIST Java: each program compiled the 622 KB `Cobol.java` again (146 s → 51 s with the runtime compiled once); 16 threads per dialect → 32 (41 s); and each program started `javac`, which takes 0.3 s or more to start: a compiler stays in a JVM of its own, 8 for each dialect, and compiles a program in 20 ms (23.6 s). The debug `nist` binary after the same changes measured 85 s → 9.7 s alone (above).
- The merge script run on the worktree of these changes (163 debug test binaries, built in the run: 54 s, golden, NIST Java, NIST compiled; without Oracle): total 110 s, test 110 s, golden 3 s, NIST Java 40 s, NIST compiled 79 s; all 2,219 tests of the 163 binaries passed.
- The slowest binary left by wall time is `backend` (48 s on one thread), then the Java part of `sql.rs` (37 s) and `compile` (33 s).
