---
id: T0853
title: Rules as data - `since` in the rule files; lists of DIALECT, ACU, RM, NORM and MS as data
state: running
worktree: ../koopa-rs-t0853-rules-since
branch: t0853-rules-since
priority: high
owner: runtime-engineer
size: M
estimate_h: 2.0
actual_min: 0
progress: 10
depends: [T0690]
---

## Brief

Steps 3 and 4 of tasks/done/T0688-rules-as-data-design.md, section 6, left open by T0689: `since` in rules/*.toml with `with_syntax` and STORAGE_CHECKED; the lists as data. Decisions and tests wanted for `since."level N"`: tasks/done/T0689-rules-as-data-dialect-lists.md, reviews of 2026-12-26. The reader of T0690 step 1 (`Since`, `later` in directive_files.rs) can be used. After T0690, as both change options.rs. No behaviour changes: proved by options::dump.

## Time

- 2026-12-29 00:01 → (open) runtime-engineer

## Log

- 2026-12-27 18:40 pm: created; found missing by the author of T0690.
- 2026-12-29 00:08 runtime-engineer: baseline: the dump also covers what the grammars read of each DIALECT; written from the old code, 26 rows added, all others identical; hashes.tsv sha256 8dce5d8a. progress 10 (baseline of baseline, step 3, step 4, docs).

## Result
