---
id: T0921
title: Micro Focus - USE ON INPUT/OUTPUT/I-O/EXTEND, WRITE ADVANCING of line sequential files, status of OPEN OUTPUT of a folder, compiled RELATIVE KEY without VALUE
short: MF 文件声明部分与写入
state: running
priority: high
owner: runtime-engineer
worktree: ../koopa-rs-t0921-mf-file-declaratives
branch: t0921-mf-file-declaratives
depends: [T0894, T0920]
claims: []
size: M
estimate_h: 6
progress: 5
started: 2026-12-29 04:17
updated: 2026-12-29 04:17
---

## Brief
Defects of the audit T0894, by number in its task file ("## Defects": pages, causes, likely neighbours); rows in design/cases/files.tsv, programs in apps/cobaltite-cli/tests/file_cases.txt. Defects 5, 6, 8 and 9.
Every corrected row changes from `defect` to `ok` in the three ways, with neighbour rows; design/files.md and the docs that claim or limit it change too.

## Cases

## Time

- 2026-12-29 04:17 → 2026-12-29 04:20 runtime-engineer (paused for T0920)
- 2026-12-29 04:35 → (open) runtime-engineer

## Log

- 2026-12-29 04:20 runtime-engineer: read only, no code yet. USE for a mode: X3.23-1985 VII-51 GR 5 b to e settles it (URR014 value "no"). WRITE ADVANCING of line sequential: BEFORE n (n >= 1) is settled by HRLHLHPDFC0E (record, then n line ends); the bytes of AFTER, PAGE and 0 are not told in reference/ (search script scratchpad/t0921/find.py). Next: the L2 run-time switch page (docs.rocketsoftware.com, "files written using a WRITE ... AFTER ADVANCING statement"), not yet read. Searched: docs.rocketsoftware.com (en, ja), Yahoo! JAPAN: nothing on the bytes; Bing and DuckDuckGo gave no readable results.

## Result

## Added by the PM

From "Review 1" of T0894: points 18 (REWRITE of a line sequential record by a shorter one is stopped, HRLHLHPDFB05 format 1 and U908 call it successful: a valid program), 19 (by a longer one), 12 (065: a part record at the end of the file is 9/018, not 04), 9 (037: editions; OPEN INPUT, I-O, EXTEND in a folder which is not there).
