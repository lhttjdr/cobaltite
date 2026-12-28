---
id: T0956
title: Start of cobaltite - each run or check costs about 1 s of CPU before the program begins
short: Start time of cobaltite
state: ready-to-merge
priority: high
size: M
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t0956-start
branch: t0956-start
depends: []
claims: [crates/cobaltite-grammars (lib.rs, build.rs, Cargo.toml, tests/start.rs), crates/cobaltite-kg, Cargo.toml (profiles), design/grammar-files.md, design/cases/grammar-files.tsv, README*.md and AGENTS.md (grammars), docs/execution/performance.md]
progress: 100
batch: 293
commits: [abf9efb04, de4ce50a9, 779b41ede, 4702c4ade]
actual_min: 62
updated: 2026-12-29 05:57
---

## Brief

A five-line program costs about 1 s of CPU for `run` and for `check` on loaded pool machines, at every opt-level (T0931, Log). `cobaltite` itself took 9 to 59 % of the CPU of the test machines, so this slows every test and every step of the AI loop.

1. Prove the cause first, on a quiet moment or with instruction counts (wall time of a loaded machine proves nothing). Suspected, not proven: the 681 KB of grammar text is parsed and linked again at each start (`build_grammars_from`). Look at the other parts of the start too (rule files, tables).
2. Correct the largest part. Decided by the PM after the measurement (Log): the rule definitions of the embedded .kg files are prepared at build time by the present loader; the start reads and links them. No cache file in the user's home without asking the PM: it can go stale. The grammars given by the user (`GrammarSources`) must still work, with the same errors.
3. Same results: golden full, NIST sample, semantics, interp.

Done: cause with numbers before and after in the Log; a test which holds the work of a start down by a count (not by time); docs only if something a user sees changes; precheck; `Affected:` line.

## Log
- 2026-12-29 04:54 ec2-runner: cause proven by instruction counts (user mode, opt-level 1, main 204800f3b, five-line program; two runs of each differ by less than 0.01 %). No source changed. Program, commands and output: ~/.cobaltite/patches/batch293/t0956/ (`start.rs` goes into crates/cobaltite-grammars/examples of a throwaway copy).

| part of `cobaltite run` | million instructions | share |
| --- | --- | --- |
| all (`check`: 3710) | 3711 | 100 % |
| building the grammars, once | 3246 | 87 % |
| - tokens of the .kg texts (267,401) | 692 | 19 % |
| - parsing them into trees | 1737 | 47 % |
| - trees into rule definitions | 523 | 14 % |
| - defining the rules in the builder | 23 | 1 % |
| - linking (`finish`) and the check of dialect names | 270 | 7 % |
| rule files of all dialects (`lint --help` does only this and prints) | 328 | 9 % |
| the rest, the program itself in it | about 137 | 4 % |

- A call tree (build with frame pointers) agrees: `build_grammars_from` 84 %, `parse_grammar` 77 %, `cobaltite_rules::file::load` 9 %.
- Not measured: how the text of each grammar shares in it (by size: Cobol 65 %, SQL 28 %, the other three 7 %), and whether a run without SQL can do without SQL.kg.

- 2026-12-29 04:56 grammar-engineer: started. Plan: `cobaltite-kg::stored` writes and reads rule definitions (own compact format, no dependency), build.rs of cobaltite-grammars writes them, the start reads those whose name and text are the embedded ones; a count of parsed texts for the tests.
- 2026-12-29 05:06 grammar-engineer: code, tests and design/grammar-files.md written, not committed; the build step takes 0.5 s (3.4 billion instructions, five threads), stored forms 171 KB. Moved from i-08c0835d41f384824 to i-0cd464944c086fd77 on the PM's word; own run there stopped, folders cleaned.
- 2026-12-29 05:14 grammar-engineer: instructions before and after (same program, commands and settings; i-0cd464944c086fd77, two runs each differ by less than 0.001 %):

| part | before (million) | after (million) |
| --- | --- | --- |
| `cobaltite run`, five lines | 3711 | 682 |
| `cobaltite check` | 3710 | 682 |
| building the grammars, once | 3246 | 300 |
| - definitions read or parsed, and defined (step 5) | 2976 | 33 |
| - linking and the check of dialect names | 270 | 267 |
| rule files of all dialects (`lint --help`) | 328 | 330 |

- 2026-12-29 05:14 grammar-engineer: golden full (release) 510, 459, 1 and 1 files, 0 differ; core, kg, cobol, grammars, parser, semantics, interp and the NIST sample (9 programs for each of 3 dialects, not Java): with golden 2554 passed, 0 failed, 7 ignored; backend 59 passed. Cross build: `cargo check --target x86_64-pc-windows-gnu -p cobaltite-grammars` ends well. Precheck ok.
- 2026-12-29 05:18 grammar-engineer: returned for docs and two cases; batch292 merged (de4ce50a9), the six points changed, not committed; tests wait for i-08c0835d41f384824 after 05:35.
- 2026-12-29 05:57 grammar-engineer: the six points in 779b41ede; batch292 merged at its tip de77d60b7 (4702c4ade). The case ids are KGFILE- now: GRF- is taken by graph-and-dataflow.tsv of batch292. kg and grammars tests all pass; precheck of 4702c4ade against de77d60b7 ok. Golden, semantics, interp and NIST ran on the code of abf9efb04, not again on the merged tree.

## Time
- 2026-12-29 04:50 → 04:54 ec2-runner, 4 min (cause only)
- 2026-12-29 04:56 → 2026-12-29 05:14 grammar-engineer (18 min)
- 2026-12-29 05:17 → 2026-12-29 05:57 grammar-engineer (40 min, about 14 of them waiting for the machine until 05:35; the measurement for T0973 in it)

## Result

- abf9efb04 on t0956-start. Design: design/grammar-files.md, cases KGFILE-001 to KGFILE-012.
- No new dependency, Cargo.lock unchanged. The build step takes 0.5 s; with the profile entries in Cargo.toml, cobaltite-core and cobaltite-kg are built once for it and the program (in a build without --target).
- An error in an embedded .kg file (syntax, unknown tag) now fails the build with file, line and rule; an unknown rule is still found when the grammars are linked.

## Rule files the same way? (328 million instructions)

Partly. `file::add` walks a TOML document with the place of each value (`Said`, for `rules --why` and errors), lays it over what it extends, and chooses values by release. What can be stored is the parsed document with its places, not the finished `Rules`: a file of a user extends built-in ones. `toml_edit::Document` cannot be built from stored parts with places, so `add`, `by_release`, `evidence` and `layers` would first have to read a small tree of our own. Not measured: how the 328 million divide into parsing and laying over, and how many of the files a run needs. To measure first: loading only the dialects a run asks for may be the smaller change.

## Notes for others

## Review 1 (RETURN)

T0956 review of abf9efb04: **RETURN**, for docs and two missing cases. I found no defect in the code.

**To correct**
1. `docs/ai/ai-loop.md:452` and `:463` (zh `:360`, `:371`; ja `:397`, `:408`) still say each process spends 0.31 s building the grammars. `:463` even lists that as the next thing to do, and this commit does it. Expected: what holds now, with item 3 removed, in all three languages.
2. `docs/start/pipeline.svg:108` says "COBOL, SQL and CICS, read at run time". The en, zh and ja architecture pages all show this picture, and it contradicts the new README and AGENTS.md. Expected: built-in ones prepared at build time.
3. `docs/dialects/compatibility/sources.md:198` (zh and ja `:109`) says "The grammars are built once (0.4 s, ...)". That time is from before this change: measure it again or drop it.
4. Missing case: a user's extension that **replaces** a built-in rule (`def` with its name, `semantic-rules.md:469`), laid over a stored definition. `start.rs:56` only adds a new rule; `stages.rs` and `own_grammar.rs` only use `extend def`. Expected: a GRF row, and a test that the user's body holds.
5. `design/grammar-files.md`, Steps 1, says an error in an embedded file fails the build with file, line and rule. No row or test holds this. Expected: a test of the message (the build step prints the `LoadError`), or a row marked `no-test`.

**Minor, your choice**
- `cobaltite-kg/src/lib.rs:63-76`: `PARSED` also grows in released programs, by one name per parsed user file, and only tests empty it. In the language server or desktop application it is never cleared. A plain counter would avoid that.

**Checked by reading, nothing wrong**
- Stale or different form: `kg` is watched as a folder, and a change of loader or core rebuilds the build step. A name missing from `build.rs` fails to compile. CR LF: text and stored form come from the same file. The format does not depend on the platform; the `kg` files lie inside the crate.
- User files: name and text both decide, so any changed text is parsed with the old errors. Rule lines are stored. The CLI and the backend both go through `build_grammars_from`.
- No `unsafe`. Damaged bytes panic, but they are embedded, not user input.
- Profiles: levels 1 and 3 equal the present dev level and the release default, so released programs should not change in speed or size. `CARGO_PROFILE_*_OPT_LEVEL` no longer reaches these seven crates.
- The count tests do count: the old way calls `parse_grammar` on the same thread and would fail; the user-file tests show the counter works. A direct `parse_tokens` call would not be counted.
- README en, zh, ja and AGENTS.md agree. No new licence question seen; the source files here carry no headers.

**Not checked:** nothing was built or run; test and instruction counts are the author's. Not confirmed: "built once for both" and a real Windows run. `ledger/cases.md` does not exist; I used `.claude/skills/task-work/cases.md`, but its output was cut off inside "Tools and tests". I did not read the linker or the GUI and language server code.
