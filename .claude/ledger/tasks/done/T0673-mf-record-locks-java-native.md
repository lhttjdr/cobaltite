---
id: T0673
title: Micro Focus - record locks in Java and compiled programs (split piece 4)
state: merged
priority: high
owner: runtime-engineer
size: M
estimate_h: 1.4
progress: 100
actual_min: 54
updated: 2026-12-27
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0667-record-locks
branch: t0666-record-store
commits: [3dc581cfc]
depends: [T0672]
---

## Brief

Piece 4 of section 7: the same as T0672 in Java and native, kept equal by cross-check tests.

Evidence, tables of tests and page IDs: tasks/T0666-mf-shared-record-store-locks.md, Result. Points no page settles are registered with a code and tested where they occur. Docs in three languages.

## Time

- 2026-12-27 09:43 → 10:03 runtime-engineer (EC2)
- 2026-12-27 08:22 → 08:29 runtime-engineer (together with T0803, counted there but for 2 min, an estimate)

- 2026-12-27 08:03 → 08:05 runtime-engineer

- 2026-12-27 04:11 → 04:41 (usage limit) runtime-engineer

## Log

- 2026-12-26 12:38 pm: created from the split of T0666.
- 2026-12-27 08:01 pm: paused at 04:41 by the usage limit; begun work is in the worktree.

- 2026-12-27 08:17 runtime-engineer: blocked, needs EC2. Patch C:/Users/lhttjdr/.cobaltite/patches/T0673.patch on 999b60675 + T0793.patch (32 files), not committed.
- 2026-12-27 08:29 runtime-engineer: review answered: java.md (en, zh, ja) tells what UNLOCK, COMMIT and ROLLBACK free, and names locksRecords and reading. Patch rebuilt (T0673.patch on 999b60675 + T0793.patch). Blocked, needs EC2.
- 2026-12-27 10:03 runtime-engineer: committed as 3dc581cfc. EC2: workspace check 0 warnings; java, runtime, ir, interp, native, rules and cli two_runs, compile: all green but `dialect_questions`, which is red on the base 999b60675 (fixed on main, 9ca07e7c5).

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

- Java and compiled programs lock records as `run` does (LOCK MODE, LOCKING of MS, WRITELOCK, COMMIT, ROLLBACK, UNLOCK, 9/068, UFI033 to UFI037). The programs of interp `mf_record_locks/cases.rs` run in Java too.
- Green on EC2 (04:36 to 04:44): check of the workspace 0 warnings; java `mf_record_locks` 25/25, `micro_focus` 103/103; interp `mf_record_locks` 25/25, `mf_one_path` 25/25; cli `compile locks_for` 1/1. After that only line numbers in docs/unspecified-inventory.tsv changed.
- To run: `cargo test --locked --no-fail-fast -p cobaltite-java -p cobaltite-runtime -p cobaltite-ir -p cobaltite-interp -p cobaltite-native -p cobaltite-rules`; `-p cobaltite-cli --test two_runs --test compile` (native options needed, grep Skipped). `dialect_questions` fails on the base 999b60675 already; main has the fix, 9ca07e7c5.

### Review

- 2026-12-27 08:21 reviewer, by reading only: **RETURNED**, for one sentence in the docs. The code is in order: the Java rules were compared with record_locks.rs, one_path.rs and keyed.rs, no difference found; every point UFI033 to UFI037 is reached at the default and at `unguaranteed` in Java and compiled.
- To fix: docs/translation/java.md:1092, docs/zh/translation/java.md:430 and docs/ja/translation/java.md:430 say that `UNLOCK` only sets the `FILE STATUS`. It frees the locks for records of Micro Focus now (`CobolFile.unlock`, `freeRecords(true)`). The page should also name the locks (`locksRecords`, `reading`).
- Doubt, no condition: hard links, a changed indexed file, relative beside indexed and the old versions are reached in `run` and Java, not in a compiled program. It calls the same `OnePath::is_locked`, whose refusal the sequential and SORT cases reach.

- 2026-12-27 08:31 reviewer, second look: **PASS**. java.md (en, zh, ja) now says that UNLOCK, COMMIT and ROLLBACK free the locks of Micro Focus, names `locksRecords` and `reading`, and keeps "only the FILE STATUS" for GnuCOBOL.
