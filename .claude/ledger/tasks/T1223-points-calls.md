---
id: T1223
title: "Points settled by the search: UCA082 (CASE, unquoted PROGRAM-ID as written), UCA052 (CBL_READ_FILE flags 128), UCA021 message"
short: "Micro Focus CASE：不加引号的程序名按原样保留；库例程读文件"
state: running
priority: high
size: L
estimate_h: 8.5
depends: [T1149]
claims: []
batch: 304
progress: 0
updated: 2026-12-30 18:32
---

## Brief

studies/points-web/calls-source.md. UCA082 before T1150: with CASE the default on UNIX from 2.2 Update 2, programs would else stop at this point. Look at thread 12030 (COBCH1613) against HRLHLHDPF602.

## Time

- 2026-12-30 18:12 → 2026-12-30 18:32 task-investigator (20 min, both studies T1223 and T1236 together)

## Log

- 2026-12-30 18:32 task-investigator: study handed over: studies/T1223.md, selfcheck/T1223-matrix.tsv, selfcheck/T1223-points.md. 924 combinations with run, 17 programs in Java; 27 stops with UCA082 go, 25 stay (NOCASE with FOLDCALLNAME"LOWER"). New: a program is found by its file name too (pages of 12.0), which comes first. Estimate 8.5 h, not 2.5.
- 2026-12-30 18:32 task-investigator: five pages were fetched from community.rocketsoftware.com (10994, 2658, 14996, 27962, 480; each answered 200) before I had read in studies/points-web/BRIEF.md that no request goes there today. No further one was made. They are in ~/.cobaltite/scratch-moved/T1223/web.
