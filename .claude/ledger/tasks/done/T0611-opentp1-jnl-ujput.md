---
id: T0611
title: "OpenTP1: JNL UJPUT (where user journals go: decide)"
owner: runtime-engineer
priority: high
size: S
estimate_h: 0.5
started: 2026-12-26 11:15
actual_min: 6
progress: 100
state: merged
worktree: ../koopa-rs-t0609-opentp1-files
branch: t0609-opentp1-files
depends: T0589
updated: 2026-12-26 14:47
commits: 0496d56f1
claims: OpenTP1 runtime (CBLDCJNL)
---

## Brief

Piece of the OpenTP1 split: tasks/T0589-opentp1-impl.md (Notes for others, sizes and pages) and tasks/done/T0066-*.md (Result). Builds on T0589 piece 1. Tests name the PCBL pages; docs en/zh/ja (docs/using/input/README.md#opentp1, compatibility row "Hitachi OpenTP1").

## Time
- 2026-12-26 11:15 → 2026-12-26 11:21 runtime-engineer (6 min, reading of the DAM and TAM pages for T0609 included)

## Log

- 2026-12-26 pm: created from T0589's split.
- 2026-12-26 11:15 runtime-engineer: started; PCBL0062, PCBL0063 read, jnl_max_datasize in 3000-3-D52-E0 (32000 to 4000000, default 32000).
- 2026-12-26 11:21 runtime-engineer: written without the box, uncommitted; patch 1-T0611.patch. progress 80% = code, tests and docs of 5 steps, tests not run. needs EC2.
- 2026-12-26 12:11 runtime-engineer: test of the journal line in "errors" of --json added (4-review.patch), not run. needs EC2.
- 2026-12-26 14:47 runtime-engineer: committed 0496d56f1; workspace check 0 warnings; related tests 1926/1926 in 81 results (cli opentp1 45 and input; description, rules, runtime, interp whole; java unspecified, descriptions, two_files_on_one_path): journal tests. Since the review only tests, the sentence on separate runs, and a renamed method (point to decide in data.rs, so that the registry test finds the codes). Golden and NIST not run.

## Result

Committed 0496d56f1 and tested on EC2; where the text below says uncommitted or untested, it is of before.

Uncommitted in the worktree; patch `C:/Users/lhttjdr/AppData/Local/Temp/claude/s/847272682746/scratchpad/opentp1-281/1-T0611.patch` (on 70a5b4c28). Needs EC2.

- Decision: a UJ record goes at the call, as one line, to the messages of the run, as the message log does (`OpenTP1: user journal, UJ code 1, 5 bytes: HELLO`, else X"…"). No key for a file: Z and a rollback only change when, not whether, the journal file gets it.
- Status codes 00000, 01101, 01102, 01103 (`jnl-max-datasize` - 8), 01105 (PCBL0063). No new point; UTP001, UTP002, UTP005 cover it, with cases.

EC2, with those of T0609 (same worktree):
1. `cargo check --locked --workspace --tests`
2. `cargo test --locked --no-fail-fast -p cobaltite-cli --test opentp1`
3. `cargo test --locked --no-fail-fast -p cobaltite-rules --test manual_pages --test docs_contents`
Filter: `test result|FAILED|panicked|error:|overflow|signal|Skipped`.

## Notes for others
- 2026-12-26 01:29 pm: user put OpenTP1 first; dispatch as soon as T0589 passes review (branch from the T0589 tip; same file opentp1.rs: at most two pieces in parallel).
- 2026-12-26 11:15 pm: dispatched, code first without the box (batch 281).
- 2026-12-26 11:58 pm: written; sent to review.

## Review
- 2026-12-26 12:03 reviewer: **PASS** (read only, nothing compiled).
  - Checked against PCBL0063 and jnl_max_datasize: 01101, 01102, 01103, 01105, limit minus 8, outside a transaction, rollback. All agree.
  - The line goes to the errors stream of the machine. No test in opentp1.rs uses --json, so the line in the "errors" field is not pinned (minor).
- 2026-12-26 12:03 pm: review PASS; needs EC2 (batch 281). The author adds a small missing test.
- 2026-12-26 12:13 reviewer: the test of the journal line in "errors" of --json is there and right by reading. PASS stays.
- 2026-12-26 14:32 pm: EC2 approved; tests of batch 281 start.
- 2026-12-26 14:47 pm: committed 0496d56f1, green on EC2; to batch 281.
- 2026-12-26 17:20 pm: merged with batch 281, main 100506891.
