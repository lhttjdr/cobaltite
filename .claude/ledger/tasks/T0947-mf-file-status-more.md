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

## Result

## Notes for others

## Research (manual-researcher, 2026-12-29, 09:32 to 10:02 for T1000, T1001, T0929, T0947 and T0945 together)

- Evidence `#mf-status-readonly-folder`: 5121af182, t0997-mf-research. Rows: ~/.cobaltite/patches/batch294/t0947-files-rows.tsv (not in files.tsv, as its states are tied to file_cases.txt; new-1, new-2 need ids).
- Read-only file, OPEN I-O and EXTEND: 37 (NOANS85: 9/037), FILES-296, 299 to 302. This is a reading of three pages, not one sentence: class "follows".
- Missing folder: 9/009 (039, 282, 283). Part record: 9/018, the next READ 46 (065). Shorter REWRITE: 00 (287).
- Points: OPEN INPUT in a missing folder (281), OPEN INPUT of an indexed file with a read-only index, what is left of the old line.
