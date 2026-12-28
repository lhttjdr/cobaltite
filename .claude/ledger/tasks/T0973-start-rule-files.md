---
id: T0973
title: Start of cobaltite - rule files of all dialects and linking are most of what is left
short: 启动：规则文件与链接
state: ready-to-merge
priority: high
size: S
estimate_h: 3
owner: grammar-engineer
worktree: ../koopa-rs-t0973-start-rules
branch: t0973-start-rules
depends: [T0956]
claims: [crates/cobaltite-rules (lib.rs Rules::of, file.rs, layers.rs, directive_files.rs, tests/start.rs), crates/cobaltite-core/src/grammar.rs, design/grammar-files.md, design/cases/grammar-files.tsv, docs/execution/performance.md, docs/ai/ai-loop.md]
progress: 100
commits: [2e314ec22]
actual_min: 22
updated: 2026-12-29 06:19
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
- 2026-12-29 06:19 grammar-engineer: million instructions before (4702c4ade) and after, same machine:

| command | before | after |
| --- | --- | --- |
| `lint --help` | 338 | 24 |
| `run` (default dialect) | 694 | 233 |
| `run --rules GC` | 737 | 247 |
| `run --rules MF` | 1108 | 327 |
| `check --rules MF` | 1108 | 326 |

- directives/MF.toml: 333 → 86 by the lines found once. The rest is the TOML parser and reading the entries; nothing in it stands out, so no more was done.
- Output before and after compared: 5270 commands, none differs in standard output, error output or exit code. Help texts; wrong rule names; five rule files of a user with an error (extending MF, RM and HITACHI) and a right one; `rules`, `rules --json`, `run` and `check --json` for 13 dialects and levels; `rules --why` for each key, and for MF each directive. Scripts: ~/.cobaltite/patches/batch293/t0973/.
- Golden full 510, 459, 1 and 1 files, 0 differ; with semantics, interp, parser, grammars, kg, core, rules, project, lint and the NIST sample: 2993 passed, 0 failed, 7 ignored. Precheck of 2e314ec22 against 4702c4ade ok.

## Time
- in the session of T0956, 2026-12-29 05:17 (measurement only)
- 2026-12-29 05:57 → 2026-12-29 06:19 grammar-engineer (22 min)

## Result

- 2e314ec22 on t0973-start-rules, on top of T0956 (4702c4ade). Design: design/grammar-files.md, cases KGFILE-013 to 017.
- The start of `run` is 3711 → 233 million instructions with T0956.

## Notes for others

## Review 1 (PASS)

T0973 review
Done: a start of `cobaltite` is about a third of what it was after T0956, with the same output. Million instructions, before → after:
- `run` 694 → 233 (3711 before T0956), `run --rules GC` 737 → 247, `run --rules MF` 1108 → 327, `lint --help` 338 → 24
Changes, in your order:
1. `Rules::of` reads only the dialect asked for.
2. `can_match_empty_inputs` is worked out once per node, also while the grammars are built.
3. The lines of a rule file are found once, not for each value.
4. `directives/MF.toml` had the same fault, so it fell from 333 to 86. The rest is spread over parsing and reading the entries, so I stopped there.
Commits: 2e314ec22 in t0973-start-rules (worktree /home/demo/Workspaces/koopa-rs-t0973-start-rules, on top of 4702c4ade)
Same output: 5270 commands run with the old and the new binary, 0 differ in stdout, stderr or exit code. They cover help texts, an unknown lint rule and rule file, `rules`, `run` and `check --json` for 13 dialects and levels, and `rules --why` for every key and MF directive. They also cover five user rule files with an error, some extending dialects the run does not load.
Tests: golden full → 510 + 459 + 1 + 1 files, 0 differ. Golden, semantics, interp, parser, grammars, kg, core, rules, project, lint and NIST sample → 2993 passed, 0 failed, 7 ignored. Not run: NIST Java and compiled, and the CLI tests other than golden and NIST. New count tests hold changes 1 to 3 down.
Precheck of 2e314ec22 against 4702c4ade: ok (commit, text, check, clippy, rules, tests all ok; 40 + 66 + 142 passed, 0 failed).
Docs: design/grammar-files.md, cases KGFILE-013 to 017, performance.md and ai-loop.md (en, zh, ja)
Affected: none, programs and messages are the same. Developers only: an error in a built-in rule file of a dialect the run does not load no longer stops that run; `built_in_rules_are_valid` reads every file and finds it.
Time: 22 minutes this session, progress 100%
Open: nothing. What is left of a start is mostly linking (115 of 337 samples in an MF run).
Needs: review
Details: /home/demo/Workspaces/koopa-rs/.claude/ledger/tasks/T0973-start-rule-files.md; scripts and output in /home/demo/.cobaltite/patches/batch293/t0973/. My folders on i-02ce7c4a7bf3fb690 are removed.
