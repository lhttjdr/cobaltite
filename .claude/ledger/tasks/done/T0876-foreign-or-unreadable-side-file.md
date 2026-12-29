---
id: T0876
title: Keyed files - a foreign or unreadable side file is deleted or taken as none
short: 外来或读不了的记录文件
batch: 295
state: merged
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0876-keyed-side-file
branch: t0876-keyed-side-file
depends: [T0859, T0670]
claims:
size: S
estimate_h: 1.5
actual_min: 0
progress: 100
commits: [d8d8c5a37]
updated: 2026-12-29
---

## Brief

Found while the design was written (T0873, `design/cases/files-between-runs.tsv`):

1. A foreign file `<name>.cobaltite-records` beside a keyed file is deleted without a word by OPEN I-O (`setup_ledger` in crates/cobaltite-runtime/src/keyed.rs, `setupLedger` in KeyedFile.java). The sequential path leaves it and warns.
2. A side file which cannot be read (chmod 000) counts as none: OPEN I-O gives 00 and old records can be read (`side_state`, `is_of_later_version`, `setup_ledger`; Java the same).

Both in run, compiled programs and Java, on relative and indexed files, each OPEN mode, the file shared or not. The behaviour of the sequential path is the pattern: leave the file, say it, no silent old record. The rows of the table lose their state "defect".

## Added (review of T0670)

3. The files of OpenTP1 (`Files::new`, `has_file` in crates/cobaltite-description/src/opentp1/data.rs) never look at `<name>.cobaltite-records`, though execution.md says every OPEN of every dialect does. MF runs share an indexed file which is also the TAM table and are killed before CLOSE; the OpenTP1 run reads the old records and updates them; afterwards MF refuses the file.

## Cases

| Case | Expected | Row |
| --- | --- | --- |
| Something else with the name `<name>.cobaltite-records`, relative or indexed, each OPEN mode, shared or not | It stays; a warning names it; the OPEN goes on | FBR-032 |
| The side file cannot be read, every dialect, organization and mode, OUTPUT too | Refused, exit code 3, both files as before | FBR-033 |
| DAM file or TAM table with changes beside it, of a later version, or not readable | The first call which uses it is refused | OTP-104 |
| The same with something else of that name, or with no changes | Runs | OTP-104 |

## Log

- 2026-12-29 10:19 runtime-engineer: committed d8d8c5a37 on 6392beb6e. two_runs 90, opentp1 105, three_ways 11 (1 ignored), file_cases 4, Java micro_focus 144, runtime 215, description 89 passed; rules green after the edition of OTP-104 was added.
- 2026-12-29 10:28 runtime-engineer: precheck not run yet: stopped on order, batch 295.
- 2026-12-29 10:57 runtime-engineer: precheck of 9cad2b306 (with T0952 on top) against 6392beb6e ok; d8d8c5a37 alone has none.

## Result

- `run`, compiled programs and Java leave a foreign file and say so, and refuse an OPEN whose side file cannot be read. OpenTP1 looks at it with the lock of the file.
- Guide in three languages; design/files-between-runs.md.

## Notes for others

- Joined files tree (join-files-294): one conflict, `KeyedFile.java` in `open`: keep both, `warnOfRmCobol()` and then `if (!isMissing) warnForeign(path)`.
- 2026-12-29 15:58 pm: merged with batch 295 (c4fe90c5e), full test and rerun of what was red are green, pushed.
