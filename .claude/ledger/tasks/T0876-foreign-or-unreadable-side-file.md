---
id: T0876
title: Keyed files - a foreign or unreadable side file is deleted or taken as none
short: 外来或读不了的记录文件
state: running
priority: high
owner: runtime-engineer
worktree:
branch:
depends: [T0859, T0670]
claims:
size: S
estimate_h: 1.5
actual_min: 0
progress: 0
updated: 2026-12-29
---

## Brief

Found while the design was written (T0873, `design/cases/files-between-runs.tsv`):

1. A foreign file `<name>.cobaltite-records` beside a keyed file is deleted without a word by OPEN I-O (`setup_ledger` in crates/cobaltite-runtime/src/keyed.rs, `setupLedger` in KeyedFile.java). The sequential path leaves it and warns.
2. A side file which cannot be read (chmod 000) counts as none: OPEN I-O gives 00 and old records can be read (`side_state`, `is_of_later_version`, `setup_ledger`; Java the same).

Both in run, compiled programs and Java, on relative and indexed files, each OPEN mode, the file shared or not. The behaviour of the sequential path is the pattern: leave the file, say it, no silent old record. The rows of the table lose their state "defect".

## Added (review of T0670)

3. The files of OpenTP1 (`Files::new`, `has_file` in crates/cobaltite-description/src/opentp1/data.rs) never look at `<name>.cobaltite-records`, though execution.md says every OPEN of every dialect does. MF runs share an indexed file which is also the TAM table and are killed before CLOSE; the OpenTP1 run reads the old records and updates them; afterwards MF refuses the file.
