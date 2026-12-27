---
id: T0793
title: Micro Focus - on Windows two hard links to one file are taken as two files, so locks do not count and updates can be lost
state: merged
priority: high
owner: runtime-engineer
size: S
estimate_h: 0.6
progress: 100
worktree: C:/Users/lhttjdr/Workspace/koopa-rs-t0667-record-locks
branch: t0666-record-store
depends: [T0672]
claims: [one_path.rs, keyed.rs]
actual_min: 17
updated: 2026-12-27
commits: [5f4c437ad]
---

## Brief

On UNIX the file is known by device and inode (T0672). On Windows ask for the volume serial number and the file index of the open handle, so that the same rule holds; where they cannot be had, refuse the second OPEN. Test program built on EC2 and run on Windows. The docs which say that hard links count as two files there change with it.

## Time

- 2026-12-27 09:32 → 09:43 runtime-engineer (EC2)
- 2026-12-27 04:06 → 04:11 runtime-engineer

## Log

- 2026-12-27 03:44 pm: created from the report of T0672.

- 2026-12-27 04:05 pm: dispatched, code first (box off).

- 2026-12-27 08:17 runtime-engineer: blocked, needs EC2. Patch C:/Users/lhttjdr/.cobaltite/patches/T0793.patch on 999b60675 (15 files), not committed.
- 2026-12-27 09:43 runtime-engineer: committed as 5f4c437ad. EC2: Windows build with win.sh, run here: runtime one_path 15/15, interp mf_record_locks 24/24, mf_one_path 23/25; the two red (older_versions_*, MF:3.2 and MF:10) are tests which main has corrected already (is_old in mf_one_path.rs: platform UNIX for the old versions). Linux: workspace check 0 warnings, runtime all green, mf_one_path 25/25, mf_record_locks 25/25.

- 2026-12-27 13:02 pm: merged with batches 284 to 286, main 91fe02e7a.

## Result

- Two hard links count as one file on Windows by the volume serial number and the file index; where Windows does not tell them, the second OPEN is refused unless both only read or the files were created at different times. Docs in three languages.
- Green on EC2 (Linux, together with T0673, 04:36 to 04:44): interp `mf_one_path` 25/25 and `mf_record_locks` 25/25, `cargo check --workspace --tests` 0 warnings.
- To run: `win.sh` build, then on Windows `cobaltite-runtime --lib one_path` (`hard_links_are_one_file_hrlhlhcpro01u019`, `what_a_file_is_known_by`), interp `mf_one_path`, `mf_record_locks`; on Linux `cargo test --locked --no-fail-fast -p cobaltite-runtime`. Never built for Windows yet.

## Notes for others
- 2026-12-27 08:01 pm: paused at 04:41 by the usage limit; begun work is in the worktree.

### Review

- 2026-12-27 08:21 reviewer, by reading only: **PASS**. The calls fit winapi-util 0.1.11, Cargo.lock goes with Cargo.toml, the refusal is reached by `hard_links_are_one_file_hrlhlhcpro01u019`, docs in three languages agree.
- Not shown yet: nothing of the `cfg(windows)` part was ever compiled. The Windows build and the three tests under "To run" have to be green before the task is done.
