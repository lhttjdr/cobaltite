---
id: T0947
title: Micro Focus files - OPEN I-O of a read-only file, of a missing folder, a part record at the end, REWRITE of a line by a shorter one; GnuCOBOL READ INTO with decimals
short: MF 文件状态遗留
state: running
priority: high
size: M
estimate_h: 4
owner: runtime-engineer
depends: [T0920, T0921]
claims: []
progress: 0
---

## Brief

Rows of design/cases/files.tsv which are `defect` and in no other task: files-301 and 302 (OPEN I-O of an indexed or relative file which may only be read gives 00: 37 or 9/021), files-282 and 283 (OPEN I-O and EXTEND in a missing folder: 9/009), files-065 (a part record at the end: 9/018), files-287 (REWRITE of a line by a shorter one), files-312 (GnuCOBOL: READ INTO and RETURN INTO take the record as characters). files-285 (NOKEYCHECK) is with T0919, files-264 with T0922. Each row becomes `ok` in the three ways, with neighbour rows.

## Time

- 2026-12-29 10:04 → (open) runtime-engineer

## Log

- 2026-12-29 10:04 runtime-engineer: started; read brief, Research and the decided rows

- 2026-12-29 10:04 runtime-engineer: codes taken: UFI055 (OPEN INPUT in a missing folder), UFI056 (OPEN INPUT of an indexed file which may only be read), UFI057 (what is left of a line after REWRITE by a shorter one). Rows new-1 and new-2 become FILES-490 and FILES-491

- 2026-12-29 10:34 runtime-engineer: UFI009 in place of UFI057 for the rest of the line, as docs/unspecified-inventory.tsv has UFI009 for exactly this point already; UFI057 is free again. Rows FILES-490 to FILES-507

- 2026-12-29 10:34 runtime-engineer: code, points, cases and docs written in the worktree, not committed: nothing has been compiled or tested (no runs until the PM says so). GnuCOBOL READ INTO measured again with cobc 3.2 (default, ibm, mf): the characters of every record, also COMP-3 and COMP-5

## Cases

Gone through cases.md, common part and files/numbers. Each row is a case with its page in run, compiled and Java.

| Case | Row |
| --- | --- |
| I-O and EXTEND of a read-only file, each organization | FILES-296, 299 to 302, 496, 497; INPUT 490, 492, 506 |
| missing folder: made (sequential, line sequential, relative, indexed), not made, OPTIONAL, NOT OPTIONAL | 039, 282, 283, 498 to 500; 281, 493, 504; 495 |
| part record: READ, next READ, REWRITE after it, SORT USING | 065, 491, 501, 502 |
| shorter REWRITE: default, accepted, same and longer | 287, 494; unit test mf-rewrite of cobaltite-runtime |
| SORT and MERGE USING in a missing folder | 503, 507 |
| other dialects unchanged | unit tests a_part_record, a_folder_which_is_not_there |
| GnuCOBOL READ and RETURN INTO | 312, 505 |
| each remedy of the guide runs | 495, 506, file_statuses_as_the_guide_tells |
| does not apply | NOANS85 9/037: refused before the run |

## Result

## Notes for others

## Research (manual-researcher, 2026-12-29, 09:32 to 10:02 for T1000, T1001, T0929, T0947 and T0945 together)

- Evidence `#mf-status-readonly-folder`: 5121af182, t0997-mf-research. Rows: ~/.cobaltite/patches/batch294/t0947-files-rows.tsv (not in files.tsv, as its states are tied to file_cases.txt; new-1, new-2 need ids).
- Read-only file, OPEN I-O and EXTEND: 37 (NOANS85: 9/037), FILES-296, 299 to 302. This is a reading of three pages, not one sentence: class "follows".
- Missing folder: 9/009 (039, 282, 283). Part record: 9/018, the next READ 46 (065). Shorter REWRITE: 00 (287).
- Points: OPEN INPUT in a missing folder (281), OPEN INPUT of an indexed file with a read-only index, what is left of the old line.
