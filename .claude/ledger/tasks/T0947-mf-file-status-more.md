---
id: T0947
title: Micro Focus files - OPEN I-O of a read-only file, of a missing folder, a part record at the end, REWRITE of a line by a shorter one; GnuCOBOL READ INTO with decimals
short: MF 文件状态遗留
state: planned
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

## Log

## Result

## Notes for others
