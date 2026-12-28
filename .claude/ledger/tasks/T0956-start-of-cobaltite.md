---
id: T0956
title: Start of cobaltite - each run or check costs about 1 s of CPU before the program begins
short: Start time of cobaltite
state: running
priority: high
size: M
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t0956-start
branch: t0956-start
depends: []
claims: [crates/cobaltite-grammars (lib.rs, build.rs, Cargo.toml, tests/start.rs), crates/cobaltite-kg, Cargo.toml (profiles), design/grammar-files.md, design/cases/grammar-files.tsv, README*.md and AGENTS.md (grammars), docs/execution/performance.md]
progress: 60
batch: 293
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

## Time
- 2026-12-29 04:50 → 04:54 ec2-runner, 4 min (cause only)
- 2026-12-29 04:56 → (open) grammar-engineer

## Result

## Notes for others
