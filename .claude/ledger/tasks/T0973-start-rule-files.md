---
id: T0973
title: Start of cobaltite - rule files of all dialects and linking are most of what is left
short: 启动：规则文件与链接
state: running
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t0973-start-rules
branch: t0973-start-rules
depends: [T0956]
claims: [crates/cobaltite-rules (lib.rs Rules::of, file.rs, layers.rs, directive_files.rs, tests/start.rs), crates/cobaltite-core/src/grammar.rs, design/grammar-files.md, design/cases/grammar-files.tsv, docs/execution/performance.md, docs/ai/ai-loop.md]
progress: 15
batch: 294
---

## Brief

After T0956 a start takes 682 million instructions: 330 rule files, 267 linking. Measure first whether loading only the dialects a run needs is the smaller change; report to the PM before writing. Same results, count tests as in T0956.

## Log
- 2026-12-29 05:57 grammar-engineer: measured, no product code written (on 14dd43b7e, debug build at opt-level 1, five-line program, i-08c0835d41f384824; scripts and output: ~/.cobaltite/patches/batch293/t0956/r.*, fp.*). Million instructions:

| command | now | each dialect loaded only when asked for |
| --- | --- | --- |
| `run` (default dialect) | 694 | 408 |
| `run --rules GC` | 737 | 452 |
| `run --rules MF` | 1108 | 886 |
| `lint --help` | 338 | 52 |

- Yes, it is the smaller change: `Rules::of` (crates/cobaltite-rules/src/lib.rs) fills one `OnceLock` with all nine dialects; one `OnceLock` for each is two lines.
- Call tree, three more places (samples of 1 million; they overlap with the row above where said):
  - `run --rules MF` parses directives/MF.toml: 333, asked for by `cobsql::of_source` for a program without SQL too. How they divide is not measured, except the TOML parser and `directive` (58).
  - `layers::Said::new`: about 250 of the 328 for all rule files. For each value it counts the lines from the start of the text (`file::line_at`) and splits the whole text into lines again. Overlaps with loading fewer dialects.
  - `GrammarsBuilder::finish`: about 240, of which `can_match_empty_inputs` 185: its results are kept only after the grammars are built, so the optimizer computes them again at each call.
- Proposal, in this order, each with a count test: one `OnceLock` for each dialect; `can_match_empty_inputs` kept while the grammars are built; the lines of a rule file split once, not for each value; then the directives file, after its 333 are divided. No stored form for the rule files.
- 2026-12-29 05:59 grammar-engineer: correction of the call tree above: the 245 of `line_at` are the lines of the directives in directives/MF.toml (counted from the start of 121 KB for each), those of `Said::new` are the splitting of each rule file. Written, not run: `Rules::of` with one place for each dialect; `can_match_empty_inputs` kept while the grammars are built; `file::Lines`, found once for each file, for `Said` and the directives. A comparison of the output of the binary before and after is under way on i-02ce7c4a7bf3fb690.

## Time
- in the session of T0956, 2026-12-29 05:17 (measurement only)
- 2026-12-29 05:57 → (open) grammar-engineer

## Result

## Notes for others
