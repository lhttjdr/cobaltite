---
id: T0919
title: Micro Focus - OPEN of an indexed file whose keys differ gives 00 instead of 39
short: MF 索引文件键不一致时应报 39
state: planned
priority: high
owner: runtime-engineer
worktree: 
branch: 
depends: [T0894, T0859, T0875]
claims: []
size: M
estimate_h: 5
progress: 0
---

## Brief
Defects of the audit T0894, by number in its task file ("## Defects": pages, causes, likely neighbours); rows in design/cases/files.tsv, programs in apps/cobaltite-cli/tests/file_cases.txt. Defect 1, first of all: the file has to hold its keys (place, length, number, DUPLICATES), and files written before have to be read. KEYCHECK and NOKEYCHECK (URR055, URR054), SORT USING, files between runs. A change of the file format: design first, to the PM before the code.
Every corrected row changes from `defect` to `ok` in the three ways, with neighbour rows; design/files.md and the docs that claim or limit it change too.

## Cases

## Time

## Log

## Result

## Added by the PM

"Review 1" of T0894, points 6 to 8: editions of KEYCHECK and NOKEYCHECK, DUPLICATES on one side has no page, and what OPEN does with a file that holds no key information.
