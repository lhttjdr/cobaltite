---
id: T0919
title: Micro Focus - OPEN of an indexed file whose keys differ gives 00 instead of 39
short: MF 索引文件键不一致时应报 39
state: merged
priority: high
owner: runtime-engineer
worktree: 
branch: 
depends: [T0894, T0859, T0875]
claims: []
size: M
estimate_h: 5
progress: 100
---

## Brief
Defects of the audit T0894, by number in its task file ("## Defects": pages, causes, likely neighbours); rows in design/cases/files.tsv, programs in apps/cobaltite-cli/tests/file_cases.txt. Defect 1, first of all: the file has to hold its keys (place, length, number, DUPLICATES), and files written before have to be read. KEYCHECK and NOKEYCHECK (URR055, URR054), SORT USING, files between runs. A change of the file format: design first, to the PM before the code.
Every corrected row changes from `defect` to `ok` in the three ways, with neighbour rows; design/files.md and the docs that claim or limit it change too.

## Cases

Compared with T0695 on 2026-12-29, by reading; T0695 is not compiled yet. Rows are in design/cases, programs in `file_cases` of file_cases.rs unless named.

| Point of the brief | Settled by |
| --- | --- |
| files-040 key at another place | FILES-040, IXF-020, IXF-024 |
| files-041 longer key | FILES-041, IXF-021 (shorter too) |
| files-042 one alternate key more | FILES-042, IXF-022 |
| Fewer keys | IXF-023, IXF-037 |
| DUPLICATES on one side | FILES-286, IXF-025, IXF-045; page: Key Definition Block, fhexfh 7.2.4 of Server Express 2.0 |
| The file holds its keys | IXF-001 to 010, design/indexed-file-format.md |
| Older files are read | IXF-063 to 067, IXF-069; a file without key information: 00, or 39 where its records contradict the keys |
| KEYCHECK by edition | IXF-055, 056, 058, 118 |
| NOKEYCHECK by edition | FILES-284, 285, IXF-038 to 051, 057, 116 to 120, 122, 123, 132, 133 |
| URR055, URR054 | IXF-048, 064, 122; IXF-060 to 062 |
| SORT and MERGE USING | IXF-033, IXF-122 |
| Files between runs | IXF-083 to 086 (two_runs.rs) |
| design/files.md, compatibility tables, guide | in t0695.patch, en, zh, ja |

Nothing of the brief is left. Without a test, named so in the table: IXF-052 (EXTERNAL file, KEYCHECK in one program and NOKEYCHECK in another), IXF-054 (KEYCHECK=OFF in extfh.cfg), IXF-134 (a lock which the system refuses).

## Time

## Log
- 2026-12-29 12:48 PM: closed, in main with 478e91b04. Left: none: settled by T0695, as the PM noted.

## Result

## Added by the PM

"Review 1" of T0894, points 6 to 8: editions of KEYCHECK and NOKEYCHECK, DUPLICATES on one side has no page, and what OPEN does with a file that holds no key information.

PM 2026-12-29: settled by T0695 point by point; closed when T0695 is merged.
