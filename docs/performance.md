# Speed and memory: what was measured and changed

The measurements of speed and memory behind each optimisation.

Related: [corpus](corpus.md) · [graph-export](graph-export.md) · [all docs](README.md)

This records the measurements behind the changes made for speed and memory, so that a later change can be compared with them. Each step was its own commit, measured before and after, and checked to give the same trees and output. The speed of a scan of a whole repository is in [compatibility.md](compatibility.md#source-formats-and-embedded-languages), that of the graph export in [graph-export.md](graph-export.md#compression-and-speed).

All measurements were made on the build machine (128 CPUs, 64 cores with two threads each). The C6 memory was measured on a release build (heaptrack); the unit tests are debug test binaries.

## Memory of a program with many COPY statements (2026-12-21)

**The peak heap of a parse with many copies went from 717.3 MB to 537.4 MB (−25%), about 0.93 KB a word, down from 1.1 KB.** The case came from use on programs from practice ([corpus.md](corpus.md#programs-from-practice-2026-12-19)): 200 copies of a 150-line copybook, 578,000 words after COPY, took 625 MB.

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
- The time of 3 to 17 s, over 120 s for 443 KB, came from `EXEC` statements without `END-EXEC`; it is linear now ([compatibility.md](compatibility.md#source-formats-and-embedded-languages)).

## Memory at real size (2026-12-22)

**A parse of a program of real size fits: `check` of one program peaks at 92 MB for 3,000 lines, 100 MB for 10,000 and 206 MB for 30,000, of which 68 MB are the grammars.** So the question of C6 is answered and nothing more is needed for the parser; 200 copies of one copybook (537 MB, above) are an extreme. What does not fit is the graph of `analyze` on large programs.

- Programs: made-up Pro\*COBOL repositories for Micro Focus from `parse_speed write-corpus` (`EXEC SQL`, cursors, CALLs, shared copybooks copied with `REPLACING`), release build, peak RSS by `/usr/bin/time`, with `tools/ai-loop/measure.py` ([ai-loop.md](ai-loop.md#is-reparsing-the-bottleneck-2026-12-22)).
- Without `--project` the same check peaks at 79, 85 and 191 MB: with it, `check` and `lint` build the grammars a second time (open in [todo.md](todo.md#language-server)).

| What | 3,000 lines | 10,000 lines | 30,000 lines |
| --- | --- | --- | --- |
| `check --project` of one program | 92 MB | 100 MB | 206 MB |
| `check` of one program by options | 79 MB | 85 MB | 191 MB |
| `check --project` of all programs, one thread each | 4.5 GB (64) | 685 MB (8) | 444 MB (2) |
| `analyze` of the project | 1.5 GB (64) | 5.3 GB (8) | 12.3 GB (2) |
| `analyze --base`, one program changed | 238 MB | 738 MB | 5.1 GB |
| a process with the files open and changed (`loop_phases`) | 306 MB (16 files) | 942 MB (4) | 2.6 GB (1); peak 5.1 GB |

- Each thread of `check --project` builds grammars of its own, about 68 MB each: hence 4.5 GB for 64 programs.
- The last row is an upper bound for what is kept of open files: the process also made their graphs, and freed memory is not always given back to the system.
- heaptrack was not used: the peak RSS answers whether it fits.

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

- The memory of `analyze` is now that of the graph it writes, not of the data flow. Less would need fewer REACHES edges, which changes the output.

## Language server: latency per edit (2026-12-22)

**The language server already parses again only what an edit reaches, but an edit still takes 0.75 s to its diagnostics at 3,000 lines, 3.8 s at 10,000 and 32 s at 30,000. Most of it is one quadratic search in the index entry of the file, not the parse.** `index::program_of` (cobaltite-backend) looks for the program of each CALL and EXEC SQL statement by searching the whole tree. Searching up the parents instead cut that phase from 287 ms to 13 ms, 2.8 s to 51 ms and 30.7 s to 163 ms, with the same result. A red-green tree is not needed.

What the server does after `didChange` (apps/cobaltite-lsp):

- `Server::take` keeps the new text and drops the analysis. The server waits until nothing has come from the editor for 250 ms (`PAUSE`), then `catch_up` → `Server::analysis` → `Analysis::new`.
- The parse reuses what was kept: `CobaltiteBackend::parse_again` keeps a `KeptParse` for each file and parses only what the edit can reach (the path that [ai-loop.md](ai-loop.md#is-reparsing-the-bottleneck-2026-12-22) measured).
- The semantic model is made again whole, once for each parse (`Worker::model`), in `index_parsed`. `index_parsed` then makes the index entry of the file (`find`: programs, calls, copies, tables, messages, summaries of the calls).
- `Projects::add` checks the calls between the programs, `Analysis::check` takes the names from the cached model and turns all messages into diagnostics, and `publishDiagnostics` follows.
- A request that needs the analysis (`definition`, `documentSymbol`) makes it at once, without the wait.
- The editor sends the whole text with each change (`TextDocumentSyncKind::FULL`). Hover and completion are not offered: the server answers -32601.

How it was measured:

- `tools/ai-loop/lsp_latency.py` drives the release `cobaltite-lsp` on standard input and output, as an editor does. Numbers are in [tools/ai-loop/report/lsp-latency.md](../tools/ai-loop/report/lsp-latency.md).
- Programs: the made-up Pro\*COBOL repositories for Micro Focus of `parse_speed write-corpus` (as in [ai-loop.md](ai-loop.md#is-reparsing-the-bottleneck-2026-12-22)), with 8 programs of 3,000 lines, 4 of 10,000 and 2 of 30,000. One program is opened; the others are read in the background.
- Edits: five each at the start (a data item after WORKING-STORAGE SECTION, line 7), the middle and the end (a statement after a sentence). Each is timed from `didChange` to the `publishDiagnostics` of that version.
- The phases: `lsp_phases`, an example of cobaltite-lsp, takes the same versions of the text through the same calls of the backend as the server, each timed. "Other" is what the latency has beyond them and the wait.
- Build machine (128 CPUs). A merge test ran at the same time, so single runs vary: the index phase at 10,000 lines took between 2.7 and 5.5 s.

Latency of an edit until its diagnostics (ms, medians of the three places):

| Program | Latency | Wait | Parse with what was kept | Semantic model | Index entry (`find`) | Names, call check | Other |
|---|---|---|---|---|---|---|---|
| 3,000 lines | 731–750 | 250 | 95–98 | 87–89 | 288–307 | 1 | 1–25 |
| 10,000 lines | 3,718–3,888 | 250 | 272–303 | 422–493 | 2,721–5,475 | 3–5 | within the noise |
| 30,000 lines | 32,078–32,551 | 250 | 794–811 | 2,016–2,048 | 29,975–30,516 | 16–18 | within the noise |

- Where the edit is makes no difference: start, middle and end are within 5% of each other.
- At 10,000 and 30,000 lines the phases add up to more than the latency ("other" is negative), because the index phase varies by seconds between runs.
- Dropping the version before takes 10, 30–51 and 105–123 ms. It happens during the wait.
- After the diagnostics the server is idle within 2 ms.

The rest (ms; memory in MB):

| Program | Open to diagnostics | Background read of the project | Edit, then `definition` at once | `documentSymbol` | `definition` | `hover`, `completion` | RSS after open | Peak RSS of the server | Peak RSS of `lsp_phases` |
|---|---|---|---|---|---|---|---|---|---|
| 3,000 lines | 1,284 | 1.4 s | 465–486 | 2.7 | 0.3 | not offered | 93 | 830 | 96 |
| 10,000 lines | 4,449 | 4.8 s | 3,153–3,783 | 4.0 | 0.1 | not offered | 118 | 1,089 | 153 |
| 30,000 lines | 29,129 | 28.6 s | 24,156–25,649 | 10.7 | 0.2 | not offered | 274 | 1,580 | 370 |

- The peak of the server is that of the background read of the other programs; the open program alone needs what `lsp_phases` needs.
- The background read is slow for the same reason: each file read for the index goes through `find` too.

Where the index phase goes (perf of `lsp_phases` at 10,000 lines):

- 53% of the samples are in `Tree::children`, which copies the children of a node, and 11% in `index::program_of::has`.
- `program_of` is called for each CALL and each EXEC SQL statement (96 and 485 at 10,000 lines). For each it searches the whole tree, below every program, for the statement. That is quadratic: ×10 for ×3.3 lines, then ×11 for ×3.
- Experiment, not committed: `has` going up the parents of the statement (`Tree::parent`) instead of down the whole tree.

| Program | Index entry now | Up the parents | Programs of the calls and tables |
|---|---|---|---|
| 3,000 lines | 286 ms | 13 ms | the same (28 calls, 145 tables) |
| 10,000 lines | 2,784 ms | 51 ms | the same (96, 485) |
| 30,000 lines | 30,662 ms | 163 ms | the same (291, 1,455) |

- Each of these programs has one program in it. Nested programs, and statements in copybooks whose nodes are shared between copies, still need tests before the change is made.

What would cut the latency most, in this order:

1. **`program_of` up the parents** (or one walk that gives each node its program). The latency would go from 0.75 s to about 0.46 s at 3,000 lines, from 3.8 s to about 1.05 s at 10,000 and from 32 s to about 3.3 s at 30,000: −38%, −73%, −90%. Opening a file and the background read gain as much. These figures are the measured phases with the new index time.
2. **The semantic model made again only for what changed.** After 1 it is the largest part at 10,000 and 30,000 lines: 450 ms of 1.05 s (43%) and 2.0 s of 3.3 s (62%); 88 ms (19%) at 3,000.
3. **A shorter wait.** The 250 ms are the floor of every edit: after 1, 54% of the latency at 3,000 lines, 24% at 10,000 and 8% at 30,000. 100 ms would save 150 ms at every size.
4. **Parse reuse: nothing to do.** It is wired up already.
5. **No red-green tree.** It could only shorten the part of the parse after lexing: 59, 150 and 490 ms ([ai-loop.md](ai-loop.md#is-reparsing-the-bottleneck-2026-12-22)). After 1 that is 13–15% of the latency, less than the model at every size.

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
- The `cobaltite` commands which the CLI tests start build the embedded grammars in each process, about 0.3 s of CPU in a debug build: this is the last repeated setup, and a test cannot share it between processes.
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
